//! Many apps on one page, each with its own mount and unmount.
//!
//! winit allows one live event loop per wasm module. All apps of a module
//! share that loop here. It starts with the first app and ends with the last
//! one, and winit then allows a new loop.
use crate::{wake_control_flow, Host, HostError, UserEvent};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    sync::Arc,
    time::Duration,
};
use surface_app::Application;
use web_sys::HtmlCanvasElement;
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop, EventLoopClosed, EventLoopProxy},
    platform::web::{EventLoopExtWebSys, WindowExtWebSys},
    window::{Window, WindowId},
};

type AppId = u64;

enum LoopEvent {
    App(AppId, UserEvent),
    /// An app was added or removed outside the event loop.
    Changed,
}

/// Sends events to one app. Events for an app that is gone are dropped.
#[derive(Clone)]
pub(crate) struct AppProxy {
    id: AppId,
    proxy: EventLoopProxy<LoopEvent>,
}

impl AppProxy {
    pub(crate) fn send_event(&self, event: UserEvent) -> Result<(), EventLoopClosed<UserEvent>> {
        self.proxy
            .send_event(LoopEvent::App(self.id, event))
            .map_err(|EventLoopClosed(event)| match event {
                LoopEvent::App(_, event) => EventLoopClosed(event),
                LoopEvent::Changed => unreachable!("only app events are sent here"),
            })
    }
}

impl AppProxy {
    /// False after `unmount`, also while the app's code still runs.
    pub(crate) fn is_mounted(&self) -> bool {
        is_mounted(self.id)
    }
}

fn is_mounted(id: AppId) -> bool {
    with_page(|page| page.apps.get(&id).is_some_and(|slot| !slot.unmounting)).unwrap_or(false)
}

/// `Host<A>` without its app type.
trait WebHost: ApplicationHandler<UserEvent> {
    fn finished(&self) -> bool;
    fn window(&self) -> Option<Arc<Window>>;
    /// App code is on the stack, for example below a DOM input listener.
    fn busy(&self) -> bool;
    /// How long the loop may sleep before this app's held wake is due.
    fn wake_sleep(&self) -> Option<Duration>;
}

impl<A: Application> WebHost for Host<A> {
    fn finished(&self) -> bool {
        self.finished
    }
    fn window(&self) -> Option<Arc<Window>> {
        self.window.clone()
    }
    fn busy(&self) -> bool {
        self.runtime.try_borrow_mut().is_err()
    }
    fn wake_sleep(&self) -> Option<Duration> {
        self.wake_sleep
    }
}

struct Slot {
    /// `None` while the event loop runs this app.
    host: Option<Box<dyn WebHost>>,
    window: Option<WindowId>,
    canvas: Option<HtmlCanvasElement>,
    unmounting: bool,
}

struct Page {
    proxy: EventLoopProxy<LoopEvent>,
    apps: BTreeMap<AppId, Slot>,
    /// Mounts whose `build` callback still runs. They keep the loop alive.
    building: usize,
    /// Windows of unmounted apps. winit removes a canvas's listeners only
    /// when the loop ends, and only for windows that are still alive.
    retired: Vec<Arc<Window>>,
}

thread_local! {
    static PAGE: RefCell<Option<Page>> = const { RefCell::new(None) };
    static NEXT_ID: Cell<AppId> = const { Cell::new(1) };
}

/// Never run app code in `read`: it can mount or unmount, which needs `PAGE`.
fn with_page<R>(read: impl FnOnce(&mut Page) -> R) -> Option<R> {
    PAGE.with(|page| page.borrow_mut().as_mut().map(read))
}

fn notify_changed() {
    with_page(|page| {
        let _ = page.proxy.send_event(LoopEvent::Changed);
    });
}

fn retire(host: Box<dyn WebHost>) {
    let window = host.window();
    if let Some(window) = &window {
        // The canvas can stay in the page while other apps keep the loop
        // alive. Give it its normal browser behavior back.
        window.set_prevent_default(false);
    }
    drop(host);
    if let Some(window) = window {
        with_page(|page| page.retired.push(window));
    }
}

struct Manager {
    retired: Vec<Arc<Window>>,
}

impl Manager {
    fn ids() -> Vec<AppId> {
        with_page(|page| page.apps.keys().copied().collect()).unwrap_or_default()
    }

    /// Run `action` on one app. The app leaves its slot meanwhile, so it can
    /// mount or unmount apps, itself included.
    fn with(id: AppId, action: impl FnOnce(&mut dyn WebHost)) {
        let host = with_page(|page| {
            page.apps
                .get_mut(&id)
                .filter(|slot| !slot.unmounting)
                .and_then(|slot| slot.host.take())
        })
        .flatten();
        let Some(mut host) = host else {
            return;
        };
        action(host.as_mut());
        let window = host.window().map(|window| window.id());
        let finished = host.finished();
        let ended = with_page(|page| {
            let slot = page
                .apps
                .get_mut(&id)
                .expect("a running app keeps its slot");
            if finished || slot.unmounting {
                page.apps.remove(&id);
                Some(host)
            } else {
                slot.window = window;
                slot.host = Some(host);
                None
            }
        })
        .flatten();
        if let Some(host) = ended {
            retire(host);
        }
    }

    /// Drop apps whose unmount had to wait for app code to return.
    fn sweep() {
        for id in Self::ids() {
            let host = with_page(|page| {
                page.apps.get(&id).filter(|slot| slot.unmounting)?;
                page.apps.remove(&id)?.host
            })
            .flatten();
            if let Some(host) = host {
                retire(host);
            }
        }
    }

    fn open_windows(event_loop: &ActiveEventLoop) {
        // First release a canvas that a new app takes over.
        Self::sweep();
        for id in Self::ids() {
            Self::with(id, |host| {
                if host.window().is_none() {
                    host.resumed(event_loop);
                }
            });
        }
    }
}

impl ApplicationHandler<LoopEvent> for Manager {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        Self::open_windows(event_loop);
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: LoopEvent) {
        match event {
            LoopEvent::App(id, event) => {
                Self::with(id, |host| host.user_event(event_loop, event));
            }
            LoopEvent::Changed => Self::open_windows(event_loop),
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, window: WindowId, event: WindowEvent) {
        let id = with_page(|page| {
            page.apps
                .iter()
                .find(|(_, slot)| slot.window == Some(window))
                .map(|(id, _)| *id)
        })
        .flatten();
        if let Some(id) = id {
            Self::with(id, |host| host.window_event(event_loop, window, event));
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        // The loop is shared, so it sleeps for the app that is due first.
        let mut sleep: Option<Duration> = None;
        for id in Self::ids() {
            Self::with(id, |host| {
                if host.window().is_some() {
                    host.about_to_wait(event_loop);
                    sleep = sleep.into_iter().chain(host.wake_sleep()).min();
                }
            });
        }
        event_loop.set_control_flow(wake_control_flow(sleep));
        Self::sweep();
        if with_page(|page| page.apps.is_empty() && page.building == 0) == Some(true) {
            event_loop.exit();
        }
    }

    fn exiting(&mut self, _: &ActiveEventLoop) {
        // No app code runs between the exit and this call. A later mount
        // finds no page and starts a new loop. The windows must outlive this
        // callback: winit then removes their canvas listeners.
        if let Some(page) = PAGE.with(|page| page.borrow_mut().take()) {
            self.retired = page.retired;
        }
    }
}

/// Keeps the loop alive while a caller builds its app.
struct Building;

impl Building {
    fn start() -> Result<(Self, AppProxy), HostError> {
        if PAGE.with(|page| page.borrow().is_none()) {
            let event_loop = EventLoop::<LoopEvent>::with_user_event()
                .build()
                .map_err(|error| HostError(error.to_string()))?;
            let page = Page {
                proxy: event_loop.create_proxy(),
                apps: BTreeMap::new(),
                building: 1,
                retired: Vec::new(),
            };
            PAGE.with(|slot| *slot.borrow_mut() = Some(page));
            event_loop.spawn_app(Manager {
                retired: Vec::new(),
            });
        } else {
            with_page(|page| page.building += 1);
        }
        let id = NEXT_ID.with(|next| next.replace(next.get() + 1));
        let proxy = with_page(|page| page.proxy.clone()).expect("a build keeps the page alive");
        Ok((Self, AppProxy { id, proxy }))
    }
}

impl Drop for Building {
    fn drop(&mut self) {
        with_page(|page| page.building -= 1);
        notify_changed();
    }
}

/// Add an app to the page's event loop. Its window opens right after the
/// current browser callback.
pub(crate) fn start<A: Application>(
    canvas: Option<HtmlCanvasElement>,
    build: impl FnOnce(AppProxy) -> Result<Host<A>, HostError>,
) -> Result<MountedApp, HostError> {
    let (_building, proxy) = Building::start()?;
    let id = proxy.id;
    let host = build(proxy)?;
    let in_use = with_page(|page| {
        canvas.is_some()
            && page
                .apps
                .values()
                .any(|slot| !slot.unmounting && slot.canvas == canvas)
    });
    if in_use == Some(true) {
        return Err(HostError::new("the canvas already shows a Surface app"));
    }
    let slot = Slot {
        host: Some(Box::new(host)),
        window: None,
        canvas,
        unmounting: false,
    };
    with_page(|page| page.apps.insert(id, slot));
    Ok(MountedApp { id })
}

/// A running app on the page, from [`mount`](crate::mount).
///
/// Dropping this handle does not stop the app. Call [`unmount`](Self::unmount).
#[must_use = "keep the handle to unmount the app later"]
#[derive(Debug)]
pub struct MountedApp {
    id: AppId,
}

impl MountedApp {
    /// Stop the app and remove everything it added to the page: listeners,
    /// observers, the text input and the accessibility tree. This drops the
    /// app state and the GPU device. The canvas element stays in the page.
    ///
    /// A second call does nothing. A call from inside the app's own `update`
    /// takes effect when that code has returned.
    pub fn unmount(&self) {
        let host = with_page(|page| {
            let slot = page.apps.get_mut(&self.id)?;
            if slot.host.as_ref().is_none_or(|host| host.busy()) {
                slot.unmounting = true;
                return None;
            }
            page.apps.remove(&self.id)?.host
        })
        .flatten();
        if let Some(host) = host {
            retire(host);
        }
        notify_changed();
    }

    /// False after `unmount`, after the app closed itself and after a failure,
    /// for example when the browser has no WebGPU adapter.
    pub fn is_mounted(&self) -> bool {
        is_mounted(self.id)
    }
}

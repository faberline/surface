//! The application contract and the events exchanged with the runtime.
use crate::{
    Appearance, DisplayContrast, EditKey, FrameInput, FramePress, HostPreferences, ImeEvent,
    InputAnimationUpdate, LayoutReport, Queue, Shortcut, View,
};
use surface::{ComputedDom, DomError, LayoutError, MicroDom};

/// The app's answer to a close request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseDecision {
    Allow,
    Cancel,
}
/// Time and the last valid geometry available before drawing a frame.
pub struct AnimationFrame<'a> {
    pub now_ms: Option<f64>,
    pub reduced_motion: bool,
    pub dom: &'a MicroDom,
    pub layout: Option<&'a ComputedDom>,
}

/// What an application needs after advancing its animation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AnimationUpdate {
    pub rebuild: bool,
    pub request_next: bool,
}

/// The application state and its declarative view. Update state in message
/// handlers or host hooks. The runtime can call `view` repeatedly, including
/// after a resize or wake with no message.
pub trait Application: 'static {
    type Message: Clone + 'static;
    fn title(&self) -> &str {
        "Surface"
    }
    fn update(&mut self, message: Self::Message);
    /// Give the application its own UI-thread queue before its first view.
    /// Store a copy to enqueue work such as scroll requests from a frame hook.
    fn attach_queue(&mut self, _queue: Queue<Self::Message>) {}
    /// Called on the event loop after a `WakeHandle::wake` from any thread.
    /// Poll workers, channels and shared state here. The default does
    /// nothing. Many wakes can coalesce into one call, so drain everything
    /// that is ready. The runtime rebuilds the view after this returns.
    fn wake(&mut self) {}
    /// Return true to let the window host hold a wake until the next frame
    /// and run it just before that frame is drawn. Wakes that arrive in
    /// between share that one run. Use this for frequent updates, such as
    /// streamed text: input that arrives before the frame still uses the
    /// layout that is on screen. While the window cannot draw, for example
    /// when it is hidden or minimized, the host limits the runs to about 60
    /// per second: the first wake after a quiet time runs at once, and later
    /// ones share the next run, so the last wake always runs. A browser may
    /// delay that run in a hidden tab. Direct calls to [`crate::Runtime::wake`] are
    /// not held. The default is false.
    fn wake_on_redraw(&self) -> bool {
        false
    }
    /// Return true to run the pending wake now even though
    /// [`Self::wake_on_redraw`] is true, for example for a shutdown signal.
    /// The host reads this on the event loop when a wake notification
    /// arrives, before it calls [`Self::wake`]. The default is false.
    fn wake_is_urgent(&self) -> bool {
        false
    }
    /// Called once when the user asks to close the window. Return
    /// `CloseDecision::Cancel` to keep the window, for example while a dialog
    /// is open or after a failed save. The default allows the close.
    fn close_requested(&mut self) -> CloseDecision {
        CloseDecision::Allow
    }

    /// Text scale applied during layout. A nonfinite or nonpositive value uses 1.
    fn text_scale(&self) -> f32 {
        1.
    }
    /// Report a change of the logical viewport before layout.
    /// Return true when the application's view must be rebuilt.
    fn viewport_changed(&mut self, _width: f32, _height: f32) -> bool {
        false
    }
    /// Report the columns and rows that fit a character-grid node, after
    /// layout. The call is made for a node that has a
    /// [`surface::CellGrid`], a stable ID and a nonzero size, on its first
    /// frame and whenever the fit or the cell size changes. A terminal uses
    /// it to resize its screen. Return true when the application's view must
    /// be rebuilt; the rebuild happens before the next frame, which the
    /// runtime requests. The default does nothing.
    fn cell_grid_fit_changed(&mut self, _id: &str, _fit: surface::CellGridFit) -> bool {
        false
    }
    /// Observe post-layout node bounds, scroll container geometry, and editor
    /// caret rectangles after layout, scroll control, and text editing geometry
    /// settle.
    ///
    /// Return `true` when the application's view must be rebuilt; the runtime
    /// schedules the rebuild before the next frame and requests that frame,
    /// matching [`Self::cell_grid_fit_changed`]. The default does nothing and
    /// requests no extra frames.
    fn layout_changed(&mut self, _layout: LayoutReport<'_>) -> bool {
        false
    }
    /// Report a keyboard focus transition from `previous` to `current`.
    ///
    /// Called whenever [`crate::Runtime::focused`] changes, including when a primary
    /// pointer press on a button moves focus before its `on_press` activation
    /// runs on release. The default does nothing.
    fn focus_changed(&mut self, _previous: Option<&str>, _current: Option<&str>) {}
    /// Report the stable ID that has keyboard focus, immediately before each
    /// [`Self::viewport_changed`] call. An adaptive layout can use it to keep
    /// the pane that owns focus when it collapses to fewer panes. The
    /// default does nothing.
    fn viewport_focus(&mut self, _focused: Option<&str>) {}
    /// Report a host display-contrast preference. Store the presentation
    /// preference and return true if the view must be rebuilt. Keep stable
    /// control IDs and authored editor values across appearance changes to
    /// retain focus, drafts and composition.
    ///
    /// If the new view fails validation, the runtime calls this hook again
    /// with the last accepted preference. This hook should only change
    /// appearance state. `Normal` is the initial preference.
    fn display_contrast_changed(&mut self, _contrast: DisplayContrast) -> bool {
        false
    }
    /// Receive the window's light or dark appearance. The host reports it
    /// once when it first knows the value and again on each change. A host
    /// that cannot determine the appearance never calls this hook.
    ///
    /// Return true only when the current view must be rebuilt. The default
    /// ignores the appearance. The runtime does not call the hook again for
    /// a value it already reported. It does not drain the application message queue.
    fn appearance_changed(&mut self, _appearance: Appearance) -> bool {
        false
    }
    /// Receive the user's text size, pointer kind and reading direction. The
    /// host reports them once when it first knows them and again on each
    /// change. Return true only when the current view must be rebuilt. To
    /// follow the text size, also return it from [`Self::text_scale`].
    fn host_preferences_changed(&mut self, _preferences: HostPreferences) -> bool {
        false
    }
    /// Advance frame-driven application motion.
    fn animation_frame(&mut self, _frame: AnimationFrame<'_>) -> AnimationUpdate {
        AnimationUpdate::default()
    }
    /// Ask the host for a frame when a pointer moves over passive content.
    /// Override this together with [`Self::animation_frame_with_input`] when
    /// the current view uses pointer or touch position to draw.
    fn observes_frame_input(&self) -> bool {
        false
    }
    /// Observe a finite primary pointer or touch down outside modal scopes.
    ///
    /// The frame contains the most recently computed DOM and layout. The
    /// position uses logical viewport coordinates. Return `true` when the
    /// application changed its view and needs a rebuild on the next render.
    /// Normal hit testing, focus, and the matching release continue. The runtime
    /// calls this only with current layout, outside active modal scopes, and
    /// after composition allows the press.
    fn nonmodal_primary_press(
        &mut self,
        _frame: AnimationFrame<'_>,
        _position: (f32, f32),
    ) -> bool {
        false
    }

    /// Advance motion with the latest input, including positions over
    /// non-focusable content. By default this calls [`Self::animation_frame`].
    fn animation_frame_with_input(
        &mut self,
        frame: AnimationFrame<'_>,
        _input: FrameInput<'_>,
    ) -> InputAnimationUpdate {
        InputAnimationUpdate {
            animation: self.animation_frame(frame),
            suppress_touch_activation: false,
        }
    }
    /// Observe the stable ID of the accepted primary mouse or touch press.
    /// It is present while the press is pending and clears after release,
    /// cancellation, or loss of the target. Events completed before the
    /// frame leave no pending press. The default calls
    /// [`Self::animation_frame_with_input`].
    fn animation_frame_with_press(
        &mut self,
        frame: AnimationFrame<'_>,
        input: FrameInput<'_>,
        _pressed: Option<&str>,
    ) -> InputAnimationUpdate {
        self.animation_frame_with_input(frame, input)
    }
    /// Also observe the accepted down position, last press outcome, and live
    /// hovered target while [`Self::observes_frame_input`] returns true.
    /// Hover uses the current layout and active input scope.
    /// A release or cancellation is reported once, including a complete tap
    /// between two frames. If several presses arrive before a frame, only the
    /// latest is retained. The default keeps the existing pressed-ID callback.
    fn animation_frame_with_press_detail(
        &mut self,
        frame: AnimationFrame<'_>,
        input: FrameInput<'_>,
        pressed: Option<&str>,
        _press: Option<FramePress<'_>>,
        _hovered: Option<&str>,
    ) -> InputAnimationUpdate {
        self.animation_frame_with_press(frame, input, pressed)
    }
    /// Handle Escape for transient application UI outside modal scopes.
    /// Return true when the runtime should rebuild the view.
    fn cancel_transient(&mut self) -> bool {
        false
    }
    fn view(&self) -> View<Self::Message>;
    /// Global keyboard shortcuts, read each time a key arrives. A shortcut
    /// sends its message whichever node has focus. The runtime does not
    /// apply modal scope: return the table that fits the current state.
    /// The default has none. See `Shortcut` and `Runtime::shortcut`.
    fn shortcuts(&self) -> Vec<Shortcut<Self::Message>> {
        Vec::new()
    }
    /// A short text for a message in a devtools trace. The default returns
    /// `None`. The runtime calls it only while a trace recorder is attached
    /// (feature `devtools`).
    fn describe(&self, message: &Self::Message) -> Option<String> {
        let _ = message;
        None
    }
}
#[derive(Clone, Debug)]
pub enum Event {
    PointerDown {
        x: f32,
        y: f32,
    },
    /// A secondary press at a window point. See `View::on_context_menu`.
    SecondaryDown {
        x: f32,
        y: f32,
    },
    PointerUp {
        x: f32,
        y: f32,
    },
    FocusNext {
        reverse: bool,
    },
    Activate,
    Text(String),
    Backspace,
    PointerMove {
        x: f32,
        y: f32,
    },
    PointerLeave,
    Edit {
        key: EditKey,
        extend: bool,
        by_word: bool,
    },
    Ime(ImeEvent),
    ImeFor {
        id: String,
        event: ImeEvent,
    },
    InputValue {
        value: String,
        anchor: usize,
        cursor: usize,
    },
    Select {
        anchor: usize,
        cursor: usize,
    },
    Blur,
    Cancel,
    Scroll {
        x: f32,
        y: f32,
        delta_x: f32,
        delta_y: f32,
    },
    SetValue {
        id: String,
        value: f64,
    },
}
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error(transparent)]
    Dom(#[from] DomError),
    #[error(transparent)]
    Layout(#[from] LayoutError),
    #[error("interactive nodes need a stable ID: {0}")]
    MissingId(String),
    #[error("no enabled control with ID {0}")]
    MissingControl(String),
    #[error("writable text input needs an on_input handler: {0}")]
    MissingInputHandler(String),
    #[error("slider needs a finite range and on_value handler: {0}")]
    InvalidRange(String),
}

//! macOS Finder open events and drag-and-drop locations for the winit host.

use crate::HostError;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, Bool, ClassBuilder, NSObject, ProtocolObject, Sel};
use objc2::{define_class, msg_send, sel, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSApplication, NSApplicationWillFinishLaunchingNotification, NSDraggingInfo, NSView,
    NSWindowDelegate,
};
use objc2_foundation::{
    NSAppleEventDescriptor, NSAppleEventManager, NSArray, NSNotification, NSNotificationCenter,
    NSString,
};
use std::cell::{Cell, RefCell};
use std::ffi::{CStr, OsStr};
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;
use std::rc::Rc;
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

const CORE_EVENT: u32 = u32::from_be_bytes(*b"aevt");
const OPEN_DOCUMENTS: u32 = u32::from_be_bytes(*b"odoc");
const DIRECT_OBJECT: u32 = u32::from_be_bytes(*b"----");
const DROP_DELEGATE_CLASS: &CStr = c"SurfaceFileDropWindowDelegate";

type OpenHandler = Box<dyn Fn(Vec<PathBuf>)>;
type DropHandler = Box<dyn Fn(Vec<PathBuf>, (f32, f32))>;

struct OpenDocumentsState {
    deliver: OpenHandler,
    registered: Cell<bool>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "SurfaceOpenDocumentsHandler"]
    #[thread_kind = MainThreadOnly]
    #[ivars = OpenDocumentsState]
    struct OpenDocumentsHandler;

    impl OpenDocumentsHandler {
        #[unsafe(method(surfaceApplicationWillFinishLaunching:))]
        fn will_finish_launching(&self, _notification: &NSNotification) {
            self.register();
        }

        #[unsafe(method(surfaceHandleOpenDocuments:withReplyEvent:))]
        fn handle_open_documents(
            &self,
            event: &NSAppleEventDescriptor,
            _reply: Option<&NSAppleEventDescriptor>,
        ) {
            // SAFETY: The direct-object keyword identifies this event's file list.
            let files: Option<Retained<NSAppleEventDescriptor>> =
                unsafe { msg_send![event, paramDescriptorForKeyword: DIRECT_OBJECT] };
            if let Some(files) = files {
                let paths = document_paths(&files);
                if !paths.is_empty() {
                    (self.ivars().deliver)(paths);
                }
            }
        }
    }
);

impl OpenDocumentsHandler {
    fn register(&self) {
        if self.ivars().registered.replace(true) {
            return;
        }
        let manager = NSAppleEventManager::sharedAppleEventManager();
        // SAFETY: This selector names the two-descriptor method declared above.
        unsafe {
            let _: () = msg_send![
                &*manager,
                setEventHandler: self,
                andSelector: sel!(surfaceHandleOpenDocuments:withReplyEvent:),
                forEventClass: CORE_EVENT,
                andEventID: OPEN_DOCUMENTS
            ];
        }
    }
}

fn document_paths(files: &NSAppleEventDescriptor) -> Vec<PathBuf> {
    (1..=files.numberOfItems())
        .filter_map(|index| files.descriptorAtIndex(index))
        .filter_map(|file| file.fileURLValue())
        .filter(|url| url.isFileURL())
        .map(|url| {
            // SAFETY: A file URL supplies a NUL-terminated representation valid
            // while the URL and its surrounding autorelease pool are alive.
            let bytes = unsafe { CStr::from_ptr(url.fileSystemRepresentation().as_ptr()) };
            PathBuf::from(OsStr::from_bytes(bytes.to_bytes()))
        })
        .collect()
}

pub(crate) struct MacFileOpen {
    center: Retained<NSNotificationCenter>,
    open_handler: Retained<OpenDocumentsHandler>,
    drop_hook: Option<DropHook>,
}

impl MacFileOpen {
    pub(crate) fn install(on_open: impl Fn(Vec<PathBuf>) + 'static) -> Result<Self, HostError> {
        let mtm = MainThreadMarker::new()
            .ok_or_else(|| HostError::new("macOS file open requires the main thread"))?;
        let handler = OpenDocumentsHandler::alloc(mtm).set_ivars(OpenDocumentsState {
            deliver: Box::new(on_open),
            registered: Cell::new(false),
        });
        // SAFETY: The allocation has the initialized callback required by the class.
        let handler: Retained<OpenDocumentsHandler> = unsafe { msg_send![super(handler), init] };
        let center = NSNotificationCenter::defaultCenter();
        // SAFETY: The observer method accepts the notification posted by AppKit
        // at the point where it allows replacing the default Apple event handler.
        unsafe {
            center.addObserver_selector_name_object(
                &handler,
                sel!(surfaceApplicationWillFinishLaunching:),
                Some(NSApplicationWillFinishLaunchingNotification),
                None,
            );
        }
        if NSApplication::sharedApplication(mtm).isRunning() {
            handler.register();
        }
        Ok(Self {
            center,
            open_handler: handler,
            drop_hook: None,
        })
    }

    pub(crate) fn watch_drops(
        &mut self,
        window: &Window,
        on_drop: impl Fn(Vec<PathBuf>, (f32, f32)) + 'static,
    ) -> Result<(), HostError> {
        self.unwatch_drops();
        self.drop_hook = Some(DropHook::attach(window, Box::new(on_drop))?);
        Ok(())
    }

    pub(crate) fn unwatch_drops(&mut self) {
        self.drop_hook = None;
    }
}

impl Drop for MacFileOpen {
    fn drop(&mut self) {
        self.unwatch_drops();
        // SAFETY: Remove our observer and Apple event callback before releasing
        // their retained handler.
        unsafe {
            self.center.removeObserver(&self.open_handler);
            if self.open_handler.ivars().registered.get() {
                let manager = NSAppleEventManager::sharedAppleEventManager();
                let _: () = msg_send![
                    &*manager,
                    removeEventHandlerForEventClass: CORE_EVENT,
                    andEventID: OPEN_DOCUMENTS
                ];
            }
        }
    }
}

struct DropTarget {
    view: Retained<NSView>,
    deliver: DropHandler,
}

thread_local! {
    static DROP_TARGET: RefCell<Option<(usize, Rc<DropTarget>)>> = const { RefCell::new(None) };
}

struct DropHook {
    delegate: Retained<ProtocolObject<dyn NSWindowDelegate>>,
    original: &'static AnyClass,
    installed: &'static AnyClass,
}

impl DropHook {
    fn attach(window: &Window, deliver: DropHandler) -> Result<Self, HostError> {
        let handle = window
            .window_handle()
            .map_err(|error| HostError::new(error.to_string()))?;
        let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
            return Err(HostError::new("file drop needs an AppKit window"));
        };
        // SAFETY: The live AppKit window handle contains its NSView pointer.
        let view = unsafe { Retained::retain(handle.ns_view.as_ptr().cast::<NSView>()) }
            .ok_or_else(|| HostError::new("file drop needs an AppKit view"))?;
        let delegate = view
            .window()
            .and_then(|window| window.delegate())
            .ok_or_else(|| HostError::new("file drop needs a window delegate"))?;
        let object: &AnyObject = (*delegate).as_ref();
        let original = object.class();
        let installed = drop_class(original)?;
        let key = object as *const AnyObject as usize;
        DROP_TARGET.with(|slot| {
            let mut slot = slot.borrow_mut();
            if slot.is_some() {
                return Err(HostError::new("file drop is already installed"));
            }
            *slot = Some((key, Rc::new(DropTarget { view, deliver })));
            Ok(())
        })?;
        // SAFETY: The subclass has no instance variables and adds only the native
        // drag method. Restore the original class before releasing the delegate.
        let previous = unsafe { AnyObject::set_class(object, installed) };
        debug_assert!(std::ptr::eq(previous, original));
        Ok(Self {
            delegate,
            original,
            installed,
        })
    }
}

impl Drop for DropHook {
    fn drop(&mut self) {
        let object: &AnyObject = (*self.delegate).as_ref();
        if std::ptr::eq(object.class(), self.installed) {
            // SAFETY: Restore the original class of this same retained object
            // while the hook and its callback are still alive.
            unsafe {
                objc2::ffi::object_setClass(std::ptr::from_ref(object).cast_mut(), self.original)
            };
        }
        DROP_TARGET.with(|slot| {
            slot.borrow_mut().take();
        });
    }
}

fn drop_class(original: &'static AnyClass) -> Result<&'static AnyClass, HostError> {
    let method = sel!(performDragOperation:);
    if let Some(class) = AnyClass::get(DROP_DELEGATE_CLASS) {
        if class
            .superclass()
            .is_some_and(|parent| std::ptr::eq(parent, original))
        {
            return Ok(class);
        }
        return Err(HostError::new("file drop delegate class already exists"));
    }
    if original.instance_method(method).is_none() {
        return Err(HostError::new("window delegate has no file-drop method"));
    }
    let mut class = ClassBuilder::new(DROP_DELEGATE_CLASS, original)
        .ok_or_else(|| HostError::new("could not create the file-drop delegate class"))?;
    // SAFETY: The function uses the signature of NSDraggingDestination's
    // performDragOperation: method. It adds no instance state to the class.
    unsafe { class.add_method(method, perform_drop as extern "C-unwind" fn(_, _, _) -> _) };
    Ok(class.register())
}

extern "C-unwind" fn perform_drop(
    object: &AnyObject,
    _cmd: Sel,
    sender: &ProtocolObject<dyn NSDraggingInfo>,
) -> Bool {
    let key = object as *const AnyObject as usize;
    let target = DROP_TARGET.with(|slot| {
        let slot = slot.borrow();
        slot.as_ref()
            .filter(|(id, _)| *id == key)
            .map(|(_, target)| Rc::clone(target))
    });
    if let Some(target) = target {
        let paths = drop_paths(sender);
        if !paths.is_empty() {
            let point = target
                .view
                .convertPoint_fromView(sender.draggingLocation(), None);
            let bounds = target.view.bounds();
            let x = point.x - bounds.origin.x;
            let y = point.y - bounds.origin.y;
            let y = if target.view.isFlipped() {
                y
            } else {
                bounds.size.height - y
            };
            (target.deliver)(paths, (x as f32, y as f32));
            return Bool::YES;
        }
    }
    let Some(original) = AnyClass::get(DROP_DELEGATE_CLASS).and_then(AnyClass::superclass) else {
        return Bool::NO;
    };
    // SAFETY: The class was registered only when this method existed on its
    // original delegate superclass. Pass other drag types to that method.
    unsafe { msg_send![super(object, original), performDragOperation: sender] }
}

fn drop_paths(sender: &ProtocolObject<dyn NSDraggingInfo>) -> Vec<PathBuf> {
    // SAFETY: AppKit owns this static string used for winit's drag registration.
    #[allow(deprecated)]
    let filenames = unsafe { objc2_app_kit::NSFilenamesPboardType };
    let Some(files) = sender
        .draggingPasteboard()
        .propertyListForType(filenames)
        .and_then(|files| files.downcast::<NSArray>().ok())
    else {
        return Vec::new();
    };
    (0..files.count())
        .map(|index| files.objectAtIndex(index))
        .filter_map(|file| file.downcast::<NSString>().ok())
        .map(|file| {
            // SAFETY: AppKit owns a NUL-terminated representation of the string
            // through the surrounding autorelease pool.
            let bytes = unsafe { CStr::from_ptr(file.fileSystemRepresentation().as_ptr()) };
            PathBuf::from(OsStr::from_bytes(bytes.to_bytes()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use objc2::rc::autoreleasepool;
    use objc2_foundation::NSURL;

    #[test]
    fn finder_document_list_delivers_file_paths_in_order() {
        autoreleasepool(|_| {
            let files = NSAppleEventDescriptor::listDescriptor();
            let expected = [
                "/Surface File Test/first.png",
                "/Surface File Test/檔案.mov",
            ];
            for path in expected {
                let url = NSURL::fileURLWithPath(&NSString::from_str(path));
                files.insertDescriptor_atIndex(
                    &NSAppleEventDescriptor::descriptorWithFileURL(&url),
                    0,
                );
            }
            files.insertDescriptor_atIndex(&NSAppleEventDescriptor::descriptorWithInt32(3), 0);
            assert_eq!(document_paths(&files), expected.map(PathBuf::from));
        });
    }
}

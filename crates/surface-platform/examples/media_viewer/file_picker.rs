use std::ffi::{CStr, OsStr};
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

use block2::RcBlock;
use objc2::{rc::Weak, MainThreadMarker};
use objc2_app_kit::{NSApplication, NSModalResponseOK, NSOpenPanel};
use objc2_foundation::{NSArray, NSString};
use surface_app::Queue;
use surface_platform::WakeHandle;

use crate::macos::Message;

pub(crate) fn choose_movie(queue: Queue<Message>, wake: WakeHandle) {
    let Some(main_thread) = MainThreadMarker::new() else {
        return;
    };
    let application = NSApplication::sharedApplication(main_thread);
    let Some(window) = application.mainWindow() else {
        return;
    };
    if window.attachedSheet().is_some() {
        return;
    }

    let panel = NSOpenPanel::openPanel(main_thread);
    panel.setCanChooseFiles(true);
    panel.setCanChooseDirectories(false);
    panel.setAllowsMultipleSelection(false);
    let movie_types = NSArray::from_retained_slice(&["mp4", "mov", "m4v"].map(NSString::from_str));
    // Keep the filter in AppKit without adding a Uniform Type Identifiers dependency.
    #[allow(deprecated)]
    panel.setAllowedFileTypes(Some(&movie_types));

    // AppKit owns the sheet during completion. The weak reference avoids a
    // cycle between the panel and its completion block.
    let selection = Weak::new(&*panel);
    let complete = RcBlock::new(move |response| {
        if response != NSModalResponseOK {
            return;
        }
        let Some(url) = selection.load().and_then(|panel| panel.URL()) else {
            return;
        };
        if !url.isFileURL() {
            return;
        }
        // SAFETY: The file URL is live while PathBuf copies the bytes of its
        // NUL-terminated filesystem representation.
        let bytes = unsafe { CStr::from_ptr(url.fileSystemRepresentation().as_ptr()) };
        queue.post(Message::Select(PathBuf::from(OsStr::from_bytes(
            bytes.to_bytes(),
        ))));
        wake.wake();
    });
    panel.beginSheetModalForWindow_completionHandler(&window, &complete);
}

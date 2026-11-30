//! Translate shortcut keys with the last ASCII-capable macOS keyboard layout.

use objc2::MainThreadMarker;
use std::ffi::{c_ulong, c_void};
use std::ptr::NonNull;
use surface_app::{Key, Modifiers};
use winit::keyboard::PhysicalKey;
use winit::platform::scancode::PhysicalKeyExtScancode;

// The Carbon modifier byte contains cmdKey and shiftKey shifted right by 8.
const COMMAND: u32 = 1 << 0;
const SHIFT: u32 = 1 << 1;
const KEY_ACTION_DISPLAY: u16 = 3;
const NO_DEAD_KEYS: u32 = 1;
const MAX_KEY_UNITS: c_ulong = 16;

/// Use the layout Apple supplies to input methods without a layout override.
/// `TextInputSources.h` specifies the last used ASCII-capable keyboard layout,
/// with the system default as a fallback. The app keeps the current input source.
pub(crate) fn shortcut_character(physical_key: PhysicalKey, modifiers: Modifiers) -> Option<Key> {
    let _main_thread = MainThreadMarker::new()?;
    let code = u16::try_from(physical_key.to_scancode()?).ok()?;
    // SAFETY: Text Input Sources runs on the main thread. The Copy function
    // returns a retained Core Foundation object which InputSource releases.
    let source = InputSource(NonNull::new(unsafe {
        TISCopyCurrentASCIICapableKeyboardLayoutInputSource()
    })?);
    // SAFETY: For this property, Apple returns borrowed CFData with native
    // Unicode layout data. Keep the retained input source alive through translation.
    let layout = unsafe {
        let data = TISGetInputSourceProperty(source.0.as_ptr(), UNICODE_KEY_LAYOUT_DATA);
        if data.is_null() {
            return None;
        }
        CFDataGetBytePtr(data)
    };
    if layout.is_null() {
        return None;
    }

    let mut output = [0; MAX_KEY_UNITS as usize];
    let mut length = 0;
    let mut dead_key_state = 0;
    // Dvorak–QWERTY uses a different layout for Command chords. Ignore
    // Control during translation because it can produce control characters.
    let command = if modifiers.meta { COMMAND } else { 0 };
    let shift = if modifiers.shift { SHIFT } else { 0 };
    // SAFETY: The layout is live, and both output pointers are valid. The
    // buffer has exactly MAX_KEY_UNITS UTF-16 units. A fresh state prevents
    // one shortcut translation from affecting the next.
    let status = unsafe {
        UCKeyTranslate(
            layout.cast(),
            code,
            KEY_ACTION_DISPLAY,
            command | shift,
            u32::from(LMGetKbdType()),
            NO_DEAD_KEYS,
            &mut dead_key_state,
            MAX_KEY_UNITS,
            &mut length,
            output.as_mut_ptr(),
        )
    };
    if status != 0 {
        return None;
    }
    let units = output.get(..usize::try_from(length).ok()?)?;
    let character = String::from_utf16(units).ok()?;
    (!character.is_empty() && !character.chars().any(char::is_control))
        .then_some(Key::Character(character))
}

struct InputSource(NonNull<c_void>);

impl Drop for InputSource {
    fn drop(&mut self) {
        // SAFETY: This releases the reference returned by the Copy function.
        unsafe { CFRelease(self.0.as_ptr()) };
    }
}

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn TISCopyCurrentASCIICapableKeyboardLayoutInputSource() -> *mut c_void;
    fn TISGetInputSourceProperty(source: *mut c_void, key: *const c_void) -> *mut c_void;
    #[link_name = "kTISPropertyUnicodeKeyLayoutData"]
    static UNICODE_KEY_LAYOUT_DATA: *const c_void;
    fn LMGetKbdType() -> u8;
    fn UCKeyTranslate(
        layout: *const c_void,
        code: u16,
        action: u16,
        modifiers: u32,
        keyboard_type: u32,
        options: u32,
        dead_key_state: *mut u32,
        capacity: c_ulong,
        length: *mut c_ulong,
        output: *mut u16,
    ) -> i32;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFDataGetBytePtr(data: *const c_void) -> *const u8;
    fn CFRelease(object: *const c_void);
}

//! 500 ms keyboard typeahead prefix matcher for Material 3 menus and selects.

use std::{cell::RefCell, rc::Rc};

use surface_app::{FocusNavigation, Key, KeyPress};

/// Default inactivity timeout (ms) before resetting the typeahead buffer.
pub const TYPEAHEAD_TIMEOUT_MS: u64 = surface_material_tokens::components::menu::TYPEAHEAD_TIMEOUT_MS;

/// Lightweight descriptor of one menu or select item eligible for typeahead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuTypeaheadItem<'a> {
    pub id: &'a str,
    pub label: &'a str,
    pub disabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct OwnedTypeaheadItem {
    pub(crate) id: String,
    pub(crate) label: String,
    pub(crate) disabled: bool,
}

/// Stateful 500 ms prefix matcher for menu and exposed select lists.
///
/// Typing printable characters appends to a lowercased buffer and jumps focus
/// to the next enabled item whose visible label starts with the buffer.
/// Repeating the same single character cycles forward through enabled items
/// starting with that character. After [`Self::timeout_ms`] (default `500 ms`)
/// without keystrokes, the buffer resets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuTypeahead {
    buffer: String,
    last_input_ms: Option<u64>,
    timeout_ms: u64,
}

impl Default for MenuTypeahead {
    fn default() -> Self {
        Self::new()
    }
}

impl MenuTypeahead {
    /// Create a fresh matcher with the Material 3 default 500 ms timeout.
    pub fn new() -> Self {
        Self {
            buffer: String::new(),
            last_input_ms: None,
            timeout_ms: TYPEAHEAD_TIMEOUT_MS,
        }
    }

    /// Override the inactivity timeout in milliseconds.
    pub fn with_timeout_ms(mut self, timeout_ms: u64) -> Self {
        self.timeout_ms = timeout_ms;
        self
    }

    /// Current inactivity timeout in milliseconds.
    pub fn timeout_ms(&self) -> u64 {
        self.timeout_ms
    }

    /// Currently accumulated lowercase search prefix.
    pub fn buffer(&self) -> &str {
        &self.buffer
    }

    /// Whether a non-empty buffer is still active at `now_ms`.
    pub fn is_active(&self, now_ms: u64) -> bool {
        !self.buffer.is_empty()
            && self
                .last_input_ms
                .is_some_and(|last| now_ms.saturating_sub(last) <= self.timeout_ms)
    }

    /// Clear any accumulated prefix and timestamp.
    pub fn reset(&mut self) {
        self.buffer.clear();
        self.last_input_ms = None;
    }

    /// Append `ch` at `now_ms` and return the ID of the next matching enabled item.
    pub fn push_char<'a>(
        &mut self,
        ch: char,
        now_ms: u64,
        items: &[MenuTypeaheadItem<'a>],
        current_id: Option<&str>,
    ) -> Option<&'a str> {
        if self
            .last_input_ms
            .is_some_and(|last| now_ms.saturating_sub(last) > self.timeout_ms)
        {
            self.buffer.clear();
        }
        for lower in ch.to_lowercase() {
            self.buffer.push(lower);
        }
        self.last_input_ms = Some(now_ms);
        self.find_match(items, current_id)
    }

    /// Process a [`KeyPress`] at `now_ms`, returning the target enabled item ID
    /// for printable characters, active-buffer spaces, `Home`, or `End`.
    pub fn handle_key<'a>(
        &mut self,
        press: &KeyPress,
        now_ms: u64,
        items: &[MenuTypeaheadItem<'a>],
        current_id: Option<&str>,
    ) -> Option<&'a str> {
        if press.modifiers.control || press.modifiers.alt || press.modifiers.meta {
            return None;
        }
        match &press.key {
            Key::Home if !press.modifiers.shift => {
                self.reset();
                items.iter().find(|item| !item.disabled).map(|item| item.id)
            }
            Key::End if !press.modifiers.shift => {
                self.reset();
                items
                    .iter()
                    .rev()
                    .find(|item| !item.disabled)
                    .map(|item| item.id)
            }
            Key::Space => {
                if self.is_active(now_ms) {
                    self.push_char(' ', now_ms, items, current_id)
                } else {
                    None
                }
            }
            Key::Character(text) => {
                let mut matched = None;
                for ch in text.chars() {
                    if !ch.is_control() {
                        matched = self.push_char(ch, now_ms, items, current_id);
                    }
                }
                matched
            }
            _ => None,
        }
    }

    fn find_match<'a>(
        &self,
        items: &[MenuTypeaheadItem<'a>],
        current_id: Option<&str>,
    ) -> Option<&'a str> {
        if self.buffer.is_empty() || items.is_empty() {
            return None;
        }
        let current_index = current_id.and_then(|id| items.iter().position(|item| item.id == id));
        let char_count = self.buffer.chars().count();

        if char_count > 1 {
            // Multi-character prefix: check starting from current_index so typing
            // "sa" stays on "Save" instead of skipping past it.
            let start = current_index.unwrap_or(0);
            if let Some(id) = match_prefix_cyclic(items, &self.buffer, start) {
                return Some(id);
            }
            // Repeated same character (e.g., "ss"): cycle forward by single char.
            let mut chars = self.buffer.chars();
            if let Some(first) = chars.next() {
                if chars.all(|c| c == first) {
                    let single = first.to_string();
                    let next = current_index.map_or(0, |idx| (idx + 1) % items.len());
                    return match_prefix_cyclic(items, &single, next);
                }
            }
            None
        } else {
            // Single character: advance cyclically after the currently focused item.
            let start = current_index.map_or(0, |idx| (idx + 1) % items.len());
            match_prefix_cyclic(items, &self.buffer, start)
        }
    }
}

fn match_prefix_cyclic<'a>(
    items: &[MenuTypeaheadItem<'a>],
    prefix: &str,
    start: usize,
) -> Option<&'a str> {
    let len = items.len();
    for offset in 0..len {
        let item = items[(start + offset) % len];
        if item.disabled {
            continue;
        }
        if item.label.trim_start().to_lowercase().starts_with(prefix) {
            return Some(item.id);
        }
    }
    None
}

/// Shared clock-backed typeahead handler suitable for attaching to menu items
/// inside a single rendered menu or select popup.
pub(crate) fn make_item_typeahead_handler<M: 'static>(
    state: Rc<RefCell<(MenuTypeahead, Option<std::time::Instant>)>>,
    items: Rc<Vec<OwnedTypeaheadItem>>,
    item_id: String,
    on_focus: Rc<dyn Fn(&str) -> M>,
) -> impl Fn(&KeyPress) -> Option<FocusNavigation<M>> + 'static {
    move |press: &KeyPress| {
        let mut guard = state.borrow_mut();
        let origin = *guard.1.get_or_insert_with(std::time::Instant::now);
        let now_ms = origin.elapsed().as_millis() as u64;
        let borrowed: Vec<MenuTypeaheadItem<'_>> = items
            .iter()
            .map(|item| MenuTypeaheadItem {
                id: &item.id,
                label: &item.label,
                disabled: item.disabled,
            })
            .collect();
        let target = guard
            .0
            .handle_key(press, now_ms, &borrowed, Some(&item_id))?;
        let message = on_focus(target);
        Some(FocusNavigation {
            target: target.to_owned(),
            message,
        })
    }
}

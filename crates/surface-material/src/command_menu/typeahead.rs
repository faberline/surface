//! 500 ms keyboard typeahead prefix matcher for Material 3 menus and selects.

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use surface_app::{FocusNavigation, Key, KeyPress};

/// Typeahead state that outlives one view build.
///
/// Keep one in the application model (or in a reactive controller) and pass
/// it to a `*_with_typeahead_state` builder, so the 500 ms buffer survives
/// the rebuild that each typeahead focus message causes. Builders without a
/// state argument keep an equivalent state per menu ID.
pub type SharedMenuTypeahead = Rc<RefCell<MenuTypeahead>>;

/// Default inactivity timeout (ms) before resetting the typeahead buffer.
pub const TYPEAHEAD_TIMEOUT_MS: u64 =
    surface_material_tokens::components::menu::TYPEAHEAD_TIMEOUT_MS;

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
    last_scope_epoch: Option<u64>,
}

impl Default for MenuTypeahead {
    fn default() -> Self {
        Self::new()
    }
}

impl MenuTypeahead {
    /// A fresh matcher behind a shared handle, for the `*_with_typeahead_state`
    /// builders.
    pub fn shared() -> SharedMenuTypeahead {
        Rc::new(RefCell::new(Self::new()))
    }

    /// Create a fresh matcher with the Material 3 default 500 ms timeout.
    pub fn new() -> Self {
        Self {
            buffer: String::new(),
            last_input_ms: None,
            timeout_ms: TYPEAHEAD_TIMEOUT_MS,
            last_scope_epoch: None,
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
        self.last_scope_epoch = None;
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

thread_local! {
    static MENU_STATES: RefCell<HashMap<String, SharedMenuTypeahead>> =
        RefCell::new(HashMap::new());
}

/// Bound on the per-ID registry. A typeahead buffer is only useful for
/// 500 ms, so dropping every entry when an app has rendered this many
/// distinct menus loses at most one in-flight buffer.
const MAX_REGISTERED_MENUS: usize = 256;

/// The persistent state for `menu_id`, or `explicit` when the caller owns it.
pub(crate) fn state_for(
    menu_id: &str,
    explicit: Option<&SharedMenuTypeahead>,
) -> SharedMenuTypeahead {
    if let Some(state) = explicit {
        return Rc::clone(state);
    }
    MENU_STATES.with(|states| {
        let mut states = states.borrow_mut();
        if let Some(state) = states.get(menu_id) {
            return Rc::clone(state);
        }
        if states.len() >= MAX_REGISTERED_MENUS {
            states.clear();
        }
        let state = MenuTypeahead::shared();
        states.insert(menu_id.to_owned(), Rc::clone(&state));
        state
    })
}

/// Milliseconds for the key press being handled.
///
/// The runtime publishes the host clock (`Runtime::set_time`) while it
/// dispatches a key. Without it, native targets use a process-wide monotonic
/// clock. `std::time::Instant::now` panics on `wasm32-unknown-unknown`, so
/// wasm without a host clock has no time at all.
fn key_time_ms() -> Option<u64> {
    if let Some(now) = surface_app::input_time_ms().filter(|now| now.is_finite() && *now >= 0.) {
        return Some(now as u64);
    }
    native_clock_ms()
}

#[cfg(not(target_arch = "wasm32"))]
fn native_clock_ms() -> Option<u64> {
    use std::{sync::OnceLock, time::Instant};
    static ORIGIN: OnceLock<Instant> = OnceLock::new();
    let origin = *ORIGIN.get_or_init(Instant::now);
    Some(u64::try_from(origin.elapsed().as_millis()).unwrap_or(u64::MAX))
}

#[cfg(target_arch = "wasm32")]
fn native_clock_ms() -> Option<u64> {
    None
}

/// Run one key press through `state` with the current key time.
///
/// Without any clock the buffer cannot time out, so a prefix that matches
/// nothing starts over from the new character instead of getting stuck.
pub(crate) fn resolve_key<'a>(
    state: &SharedMenuTypeahead,
    press: &KeyPress,
    items: &[MenuTypeaheadItem<'a>],
    current_id: Option<&str>,
) -> Option<&'a str> {
    let mut matcher = state.borrow_mut();
    if let Some(epoch) = surface_app::input_scope_epoch() {
        if matcher
            .last_scope_epoch
            .is_some_and(|previous| previous != epoch)
        {
            matcher.reset();
        }
        matcher.last_scope_epoch = Some(epoch);
    }
    match key_time_ms() {
        Some(now_ms) => matcher.handle_key(press, now_ms, items, current_id),
        None => {
            let now_ms = matcher.last_input_ms.unwrap_or(0);
            let target = matcher.handle_key(press, now_ms, items, current_id);
            if target.is_none()
                && matches!(press.key, Key::Character(_))
                && matcher.buffer.chars().count() > 1
            {
                matcher.buffer.clear();
                return matcher.handle_key(press, now_ms, items, current_id);
            }
            target
        }
    }
}

fn borrow_items(items: &[OwnedTypeaheadItem]) -> Vec<MenuTypeaheadItem<'_>> {
    items
        .iter()
        .map(|item| MenuTypeaheadItem {
            id: &item.id,
            label: &item.label,
            disabled: item.disabled,
        })
        .collect()
}

/// Typeahead handler for one item of a rendered menu or select popup. The
/// buffer lives in `state`, which outlives the view build.
pub(crate) fn make_item_typeahead_handler<M: 'static>(
    state: SharedMenuTypeahead,
    items: Rc<Vec<OwnedTypeaheadItem>>,
    item_id: String,
    on_focus: Rc<dyn Fn(&str) -> M>,
) -> impl Fn(&KeyPress) -> Option<FocusNavigation<M>> + 'static {
    move |press: &KeyPress| {
        let borrowed = borrow_items(&items);
        let target = resolve_key(&state, press, &borrowed, Some(&item_id))?;
        let message = on_focus(target);
        Some(FocusNavigation {
            target: target.to_owned(),
            message,
        })
    }
}

/// Focus-only typeahead handler, for menus whose items carry no message type
/// that can be cloned (`Theme::menu_at`).
pub(crate) fn make_item_focus_handler(
    state: SharedMenuTypeahead,
    items: Rc<Vec<OwnedTypeaheadItem>>,
    item_id: String,
) -> impl Fn(&KeyPress) -> Option<String> + 'static {
    move |press: &KeyPress| {
        let borrowed = borrow_items(&items);
        resolve_key(&state, press, &borrowed, Some(&item_id)).map(str::to_owned)
    }
}

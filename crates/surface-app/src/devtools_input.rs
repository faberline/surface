//! Conversion and validation between `surface_devtools_protocol::InputEvent`
//! and `surface_app::Event` (issue #157, O12).
use crate::{EditKey, Event, ImeEvent};
use std::cell::Cell;
use surface_devtools_protocol::{
    EditKey as ProtoEditKey, ImeEvent as ProtoImeEvent, InputEvent, INPUT_MAX_SCROLL_DELTA,
    INPUT_MAX_TEXT_BYTES,
};
use unicode_segmentation::UnicodeSegmentation;

thread_local! {
    static DISPATCH_MESSAGES: Cell<usize> = const { Cell::new(0) };
}

pub(crate) fn reset_message_count() {
    DISPATCH_MESSAGES.with(|c| c.set(0));
}

pub(crate) fn record_message() {
    DISPATCH_MESSAGES.with(|c| c.set(c.get().saturating_add(1)));
}

pub(crate) fn message_count() -> usize {
    DISPATCH_MESSAGES.with(Cell::get)
}

fn check_finite_point(label: &str, x: f32, y: f32) -> Result<(), String> {
    if !x.is_finite() || !y.is_finite() {
        return Err(format!("{label}: coordinates must be finite"));
    }
    Ok(())
}

fn check_text_len(label: &str, text: &str) -> Result<(), String> {
    if text.len() > INPUT_MAX_TEXT_BYTES {
        return Err(format!(
            "{label}: text exceeds {INPUT_MAX_TEXT_BYTES} byte limit"
        ));
    }
    Ok(())
}

fn is_grapheme_boundary(text: &str, offset: usize) -> bool {
    if offset > text.len() || !text.is_char_boundary(offset) {
        return false;
    }
    if offset == 0 || offset == text.len() {
        return true;
    }
    text.grapheme_indices(true).any(|(idx, _)| idx == offset)
}

fn convert_edit_key(key: ProtoEditKey) -> EditKey {
    match key {
        ProtoEditKey::Left => EditKey::Left,
        ProtoEditKey::Right => EditKey::Right,
        ProtoEditKey::Home => EditKey::Home,
        ProtoEditKey::End => EditKey::End,
        ProtoEditKey::PageUp => EditKey::PageUp,
        ProtoEditKey::PageDown => EditKey::PageDown,
        ProtoEditKey::Up => EditKey::Up,
        ProtoEditKey::Down => EditKey::Down,
        ProtoEditKey::Backspace => EditKey::Backspace,
        ProtoEditKey::Delete => EditKey::Delete,
        ProtoEditKey::SelectAll => EditKey::SelectAll,
        ProtoEditKey::Undo => EditKey::Undo,
        ProtoEditKey::Redo => EditKey::Redo,
    }
}

fn from_app_edit_key(key: EditKey) -> ProtoEditKey {
    match key {
        EditKey::Left => ProtoEditKey::Left,
        EditKey::Right => ProtoEditKey::Right,
        EditKey::Home => ProtoEditKey::Home,
        EditKey::End => ProtoEditKey::End,
        EditKey::PageUp => ProtoEditKey::PageUp,
        EditKey::PageDown => ProtoEditKey::PageDown,
        EditKey::Up => ProtoEditKey::Up,
        EditKey::Down => ProtoEditKey::Down,
        EditKey::Backspace => ProtoEditKey::Backspace,
        EditKey::Delete => ProtoEditKey::Delete,
        EditKey::SelectAll => ProtoEditKey::SelectAll,
        EditKey::Undo => ProtoEditKey::Undo,
        EditKey::Redo => ProtoEditKey::Redo,
    }
}

fn validate_and_convert_ime(event: &ProtoImeEvent) -> Result<ImeEvent, String> {
    match event {
        ProtoImeEvent::Begin => Ok(ImeEvent::Begin),
        ProtoImeEvent::Preedit { text, selection } => {
            check_text_len("ime.preedit", text)?;
            if let Some((a, b)) = *selection {
                if !is_grapheme_boundary(text, a) || !is_grapheme_boundary(text, b) {
                    return Err("ime.preedit: selection must lie on grapheme boundaries".into());
                }
            }
            Ok(ImeEvent::Preedit {
                text: text.clone(),
                selection: *selection,
            })
        }
        ProtoImeEvent::Commit { text } => {
            check_text_len("ime.commit", text)?;
            Ok(ImeEvent::Commit(text.clone()))
        }
        ProtoImeEvent::Cancel => Ok(ImeEvent::Cancel),
    }
}

fn from_app_ime(event: &ImeEvent) -> ProtoImeEvent {
    match event {
        ImeEvent::Begin => ProtoImeEvent::Begin,
        ImeEvent::Preedit { text, selection } => ProtoImeEvent::Preedit {
            text: text.clone(),
            selection: *selection,
        },
        ImeEvent::Commit(text) => ProtoImeEvent::Commit { text: text.clone() },
        ImeEvent::Cancel => ProtoImeEvent::Cancel,
    }
}

/// Validate one protocol `InputEvent` and convert it to `surface_app::Event`.
pub fn validate_and_convert(event: &InputEvent) -> Result<Event, String> {
    match event {
        InputEvent::PointerDown { x, y } => {
            check_finite_point("pointer_down", *x, *y)?;
            Ok(Event::PointerDown { x: *x, y: *y })
        }
        InputEvent::SecondaryDown { x, y } => {
            check_finite_point("secondary_down", *x, *y)?;
            Ok(Event::SecondaryDown { x: *x, y: *y })
        }
        InputEvent::PointerUp { x, y } => {
            check_finite_point("pointer_up", *x, *y)?;
            Ok(Event::PointerUp { x: *x, y: *y })
        }
        InputEvent::PointerMove { x, y } => {
            check_finite_point("pointer_move", *x, *y)?;
            Ok(Event::PointerMove { x: *x, y: *y })
        }
        InputEvent::PointerLeave => Ok(Event::PointerLeave),
        InputEvent::FocusNext { reverse } => Ok(Event::FocusNext { reverse: *reverse }),
        InputEvent::Activate => Ok(Event::Activate),
        InputEvent::Text { text } => {
            check_text_len("text", text)?;
            Ok(Event::Text(text.clone()))
        }
        InputEvent::Backspace => Ok(Event::Backspace),
        InputEvent::Edit {
            key,
            extend,
            by_word,
        } => Ok(Event::Edit {
            key: convert_edit_key(*key),
            extend: *extend,
            by_word: *by_word,
        }),
        InputEvent::Ime { event } => Ok(Event::Ime(validate_and_convert_ime(event)?)),
        InputEvent::ImeFor { id, event } => Ok(Event::ImeFor {
            id: id.clone(),
            event: validate_and_convert_ime(event)?,
        }),
        InputEvent::InputValue {
            value,
            anchor,
            cursor,
        } => {
            check_text_len("input_value", value)?;
            if !is_grapheme_boundary(value, *anchor) || !is_grapheme_boundary(value, *cursor) {
                return Err(
                    "input_value: anchor and cursor must lie on grapheme boundaries".into(),
                );
            }
            Ok(Event::InputValue {
                value: value.clone(),
                anchor: *anchor,
                cursor: *cursor,
            })
        }
        InputEvent::Select { anchor, cursor } => Ok(Event::Select {
            anchor: *anchor,
            cursor: *cursor,
        }),
        InputEvent::Blur => Ok(Event::Blur),
        InputEvent::Cancel => Ok(Event::Cancel),
        InputEvent::Scroll {
            x,
            y,
            delta_x,
            delta_y,
        } => {
            check_finite_point("scroll", *x, *y)?;
            if !delta_x.is_finite()
                || !delta_y.is_finite()
                || delta_x.abs() > INPUT_MAX_SCROLL_DELTA
                || delta_y.abs() > INPUT_MAX_SCROLL_DELTA
            {
                return Err(format!(
                    "scroll: deltas must be finite and within ±{INPUT_MAX_SCROLL_DELTA}"
                ));
            }
            Ok(Event::Scroll {
                x: *x,
                y: *y,
                delta_x: *delta_x,
                delta_y: *delta_y,
            })
        }
        InputEvent::SetValue { id, value } => {
            if !value.is_finite() {
                return Err("set_value: value must be finite".into());
            }
            Ok(Event::SetValue {
                id: id.clone(),
                value: *value,
            })
        }
    }
}

/// Exhaustive mirror conversion from `surface_app::Event` to `InputEvent`.
/// Adding a variant to `Event` without updating this match fails to compile.
pub fn from_app_event(event: &Event) -> InputEvent {
    match event {
        Event::PointerDown { x, y } => InputEvent::PointerDown { x: *x, y: *y },
        Event::SecondaryDown { x, y } => InputEvent::SecondaryDown { x: *x, y: *y },
        Event::PointerUp { x, y } => InputEvent::PointerUp { x: *x, y: *y },
        Event::PointerMove { x, y } => InputEvent::PointerMove { x: *x, y: *y },
        Event::PointerLeave => InputEvent::PointerLeave,
        Event::FocusNext { reverse } => InputEvent::FocusNext { reverse: *reverse },
        Event::Activate => InputEvent::Activate,
        Event::Text(text) => InputEvent::Text { text: text.clone() },
        Event::Backspace => InputEvent::Backspace,
        Event::Edit {
            key,
            extend,
            by_word,
        } => InputEvent::Edit {
            key: from_app_edit_key(*key),
            extend: *extend,
            by_word: *by_word,
        },
        Event::Ime(event) => InputEvent::Ime {
            event: from_app_ime(event),
        },
        Event::ImeFor { id, event } => InputEvent::ImeFor {
            id: id.clone(),
            event: from_app_ime(event),
        },
        Event::InputValue {
            value,
            anchor,
            cursor,
        } => InputEvent::InputValue {
            value: value.clone(),
            anchor: *anchor,
            cursor: *cursor,
        },
        Event::Select { anchor, cursor } => InputEvent::Select {
            anchor: *anchor,
            cursor: *cursor,
        },
        Event::Blur => InputEvent::Blur,
        Event::Cancel => InputEvent::Cancel,
        Event::Scroll {
            x,
            y,
            delta_x,
            delta_y,
        } => InputEvent::Scroll {
            x: *x,
            y: *y,
            delta_x: *delta_x,
            delta_y: *delta_y,
        },
        Event::SetValue { id, value } => InputEvent::SetValue {
            id: id.clone(),
            value: *value,
        },
    }
}

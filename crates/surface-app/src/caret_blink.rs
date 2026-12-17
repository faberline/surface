//! The blink of the text caret. It runs on the clock of `Runtime::set_time`.
use crate::{Application, Runtime, TextSelection};
use std::hash::{DefaultHasher, Hash, Hasher};

/// The half period of macOS and of the major browsers.
const DEFAULT_INTERVAL_MS: f64 = 500.;

pub(crate) struct CaretBlink {
    interval: Option<f64>,
    /// The field, selection and value of the current phase, and its start.
    phase: Option<(u64, f64)>,
    deadline: Option<f64>,
}

impl Default for CaretBlink {
    fn default() -> Self {
        Self {
            interval: Some(DEFAULT_INTERVAL_MS),
            phase: None,
            deadline: None,
        }
    }
}

impl CaretBlink {
    /// Show the caret again, from the start of a phase.
    pub(crate) fn restart(&mut self) {
        self.phase = None;
    }

    pub(crate) fn clear_deadline(&mut self) {
        self.deadline = None;
    }

    /// Whether to paint the caret of the focused field now.
    pub(crate) fn visible(
        &mut self,
        (id, selection, value): (&str, &TextSelection, &str),
        now: Option<f64>,
        reduced_motion: bool,
    ) -> bool {
        let (Some(interval), Some(now), false) = (self.interval, now, reduced_motion) else {
            self.phase = None;
            return true;
        };
        let mut hasher = DefaultHasher::new();
        (id, selection.anchor, selection.cursor, value).hash(&mut hasher);
        let key = hasher.finish();
        let since = match self.phase {
            Some((previous, since)) if previous == key => since,
            _ => now,
        };
        self.phase = Some((key, since));
        let toggles = ((now - since) / interval).floor();
        self.deadline = Some(since + (toggles + 1.) * interval);
        toggles % 2. == 0.
    }
}

impl<A: Application> Runtime<A> {
    /// The half period of the caret blink in milliseconds, from the platform.
    /// `None`, or a value that is not positive, keeps the caret solid.
    pub fn set_caret_blink_interval(&mut self, interval_ms: Option<f64>) {
        self.caret_blink.interval = interval_ms.filter(|ms| ms.is_finite() && *ms > 0.);
        self.caret_blink.deadline = self
            .caret_blink
            .interval
            .zip(self.caret_blink.phase)
            .map(|(interval, (_, since))| since + interval);
    }

    /// When the caret next changes, on the clock of [`Runtime::set_time`].
    /// A host renders again then. `needs_frame` stays false for a blink.
    pub fn caret_blink_deadline_ms(&self) -> Option<f64> {
        self.focused.as_ref()?;
        self.caret_blink.deadline
    }
}

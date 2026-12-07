use std::time::Duration;
use surface::{Align, Insets, Length, Node, Role, Style};
use surface_app::{AnimationFrame, AnimationUpdate, View};
use surface_material::{
    shape::LayoutDirection, SnackbarDuration, SnackbarId, SnackbarMotion, SnackbarOptions,
    SnackbarQueue, Theme,
};

use crate::Message;

const BOTTOM_MARGIN: f32 = 16.;
const START_MARGIN: f32 = 4.;

#[derive(Clone, Copy)]
pub enum SnackbarEvent {
    ShowText,
    ShowUndo,
    ShowLong,
    Direction,
    TextScale,
    Act(SnackbarId),
    Dismiss(SnackbarId),
}

#[derive(Clone, Copy)]
enum Sample {
    Text,
    Undo,
    Long,
}

impl Sample {
    #[cfg(target_arch = "wasm32")]
    fn name(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Undo => "undo",
            Self::Long => "long",
        }
    }

    fn trigger(self) -> &'static str {
        match self {
            Self::Text => "snackbar-show-text",
            Self::Undo => "snackbar-show-undo",
            Self::Long => "snackbar-show-long",
        }
    }

    fn message(self) -> &'static str {
        match self {
            Self::Text => "變更已儲存",
            Self::Undo => "專案已移到封存",
            Self::Long => "已將跨部門協作專案移到另一個工作區。你可以復原這項變更。",
        }
    }

    fn action(self) -> Option<&'static str> {
        match self {
            Self::Text => None,
            Self::Undo => Some("復原"),
            Self::Long => Some("復原工作區移動"),
        }
    }
}

#[derive(Default)]
pub(crate) struct SnackbarDemo {
    queue: SnackbarQueue<Sample>,
    now: Duration,
    motion: SnackbarMotion,
    presented: Option<(SnackbarId, Sample)>,
    panel_height: Option<f32>,
    retiring_from: Option<f32>,
    rtl: bool,
    large_text: bool,
    acted: u32,
    dismissed: u32,
    expired: u32,
    saved_feedback: bool,
}

impl SnackbarDemo {
    fn current(&self) -> Option<(SnackbarId, Sample)> {
        self.queue.current().map(|(id, sample)| (id, *sample))
    }

    fn view_id(id: SnackbarId) -> String {
        format!("gallery-snackbar-{}", id.get())
    }

    fn show(&mut self, sample: Sample) {
        self.queue.push(
            sample,
            SnackbarDuration::Short,
            sample.action().is_some(),
            self.now,
        );
    }

    fn sync_presentation(&mut self) {
        let current = self.current();
        match current {
            Some((id, _)) if self.presented.is_none_or(|(previous, _)| id != previous) => {
                self.presented = current;
                self.motion = SnackbarMotion::default();
                self.panel_height = None;
                self.retiring_from = None;
            }
            None if !self.motion.should_mount(false) => {
                self.presented = None;
                self.retiring_from = None;
            }
            None if self.retiring_from.is_none() => {
                self.retiring_from = Some(self.motion.progress());
            }
            _ => {}
        }
    }

    pub(crate) fn update(&mut self, event: SnackbarEvent) {
        match event {
            SnackbarEvent::ShowText => {
                self.saved_feedback = true;
                self.show(Sample::Text);
            }
            SnackbarEvent::ShowUndo => self.show(Sample::Undo),
            SnackbarEvent::ShowLong => self.show(Sample::Long),
            SnackbarEvent::Direction => self.rtl = !self.rtl,
            SnackbarEvent::TextScale => self.large_text = !self.large_text,
            SnackbarEvent::Act(id) => {
                if self.queue.act(id, self.now).is_some() {
                    self.acted = self.acted.saturating_add(1);
                }
            }
            SnackbarEvent::Dismiss(id) => {
                if self.queue.dismiss(id, self.now).is_some() {
                    self.dismissed = self.dismissed.saturating_add(1);
                }
            }
        }
        self.sync_presentation();
    }

    pub(crate) fn frame(&mut self, frame: &AnimationFrame<'_>) -> AnimationUpdate {
        let time = frame
            .now_ms
            .and_then(|ms| Duration::try_from_secs_f64(ms / 1000.).ok());
        if let Some(now) = time {
            self.now = self.now.max(now);
        }
        let previous = self.current().map(|(id, _)| id);
        if self.queue.expire(self.now).is_some() {
            self.expired = self.expired.saturating_add(1);
        }
        let current = self.current().map(|(id, _)| id);
        self.sync_presentation();
        let mut measurement_changed = false;
        let mut waiting_for_layout = false;
        if let Some(node) = self
            .presented
            .and_then(|(id, _)| frame.dom.by_id(&Self::view_id(id)))
        {
            let height = frame
                .layout
                .and_then(|layout| layout.nodes.get(node.index()))
                .map(|node| node.bounds.height)
                .filter(|height| height.is_finite() && *height > 0.);
            if let Some(height) = height {
                measurement_changed = self.panel_height != Some(height);
                self.panel_height = Some(height);
            } else {
                waiting_for_layout = true;
            }
        }
        let motion = self.motion.advance(frame, current.is_some());
        self.sync_presentation();
        AnimationUpdate {
            rebuild: previous != current || motion.rebuild || measurement_changed,
            request_next: motion.request_next
                || waiting_for_layout
                || (time.is_some() && self.queue.deadline().is_some()),
        }
    }

    pub(crate) fn large_text(&self) -> bool {
        self.large_text
    }

    pub(crate) fn card(&self, theme: &Theme) -> View<Message> {
        let show = |sample: Sample, label, event| {
            theme
                .tonal_button(sample.trigger(), label, Message::Snackbar(event))
                .accessible_activation()
        };
        let toggle = |id, label, event| {
            theme
                .button(id, label, Message::Snackbar(event))
                .accessible_activation()
        };
        let mut children = vec![
            theme.text("snackbar-heading", "短訊息（有操作時，按 Alt+G 移到通知）"),
            theme.row([
                show(Sample::Text, "顯示通知", SnackbarEvent::ShowText),
                show(Sample::Undo, "可復原通知", SnackbarEvent::ShowUndo),
                show(Sample::Long, "顯示長通知", SnackbarEvent::ShowLong),
            ]),
            theme.row([
                toggle(
                    "snackbar-direction",
                    if self.rtl {
                        "由左至右"
                    } else {
                        "由右至左"
                    },
                    SnackbarEvent::Direction,
                ),
                toggle(
                    "snackbar-scale",
                    if self.large_text {
                        "一般文字"
                    } else {
                        "放大文字"
                    },
                    SnackbarEvent::TextScale,
                ),
            ]),
        ];
        if self.saved_feedback {
            children.insert(2, theme.text("snackbar-inline-feedback", "變更已儲存"));
        }
        theme.card("snackbar-card", children)
    }

    pub(crate) fn shortcut_target(&self) -> Option<String> {
        let (id, sample) = self.current()?;
        sample.action()?;
        Some(format!("{}-action", Self::view_id(id)))
    }

    pub(crate) fn focus_reveal_inset(&self) -> f32 {
        self.presented
            .and(self.panel_height)
            .map_or(0., |height| height + BOTTOM_MARGIN)
    }

    pub(crate) fn layer(
        &self,
        theme: &Theme,
        focus_fallback: Option<&str>,
    ) -> Option<View<Message>> {
        let (id, sample) = self.presented?;
        let restore_focus_to = focus_fallback.unwrap_or(sample.trigger());
        let action = sample
            .action()
            .map(|label| (label, Message::Snackbar(SnackbarEvent::Act(id))));
        let dismiss = action
            .as_ref()
            .map(|_| ("關閉通知", Message::Snackbar(SnackbarEvent::Dismiss(id))));
        let snackbar = theme.snackbar_with_escape(
            &Self::view_id(id),
            sample.message(),
            action,
            dismiss,
            SnackbarOptions {
                direction: if self.rtl {
                    LayoutDirection::RightToLeft
                } else {
                    LayoutDirection::LeftToRight
                },
                action_on_new_line: false,
                restore_focus_to: Some(restore_focus_to),
            },
            move || Message::Snackbar(SnackbarEvent::Dismiss(id)),
        );
        let progress = self.motion.progress();
        let (snackbar, bottom) = if let Some(start) = self.retiring_from {
            let hidden = -(self.panel_height.unwrap_or(68.) + 12.);
            let shown = START_MARGIN + (BOTTOM_MARGIN - START_MARGIN) * start;
            let fraction = (progress / start).min(1.);
            (
                snackbar.without_interaction(Some(restore_focus_to)),
                hidden + (shown - hidden) * fraction,
            )
        } else {
            // Keep the live status visible while its small entrance settles.
            (
                snackbar,
                START_MARGIN + (BOTTOM_MARGIN - START_MARGIN) * progress,
            )
        };
        let style = Style::column().align(Align::Center).fixed(Insets {
            left: Length::Px(16.),
            right: Length::Px(16.),
            top: Length::Auto,
            bottom: Length::Px(bottom),
        });
        Some(
            View::new(Node::new(Role::Group, "").id("snackbar-host").styled(style))
                .children([snackbar]),
        )
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn inspect(&self, text_scale: f32) -> serde_json::Value {
        let current = self.current();
        serde_json::json!({
            "id": current.map(|(id, _)| id.get()),
            "view_id": current.map(|(id, _)| Self::view_id(id)),
            "visible": current.map(|(_, sample)| sample.name()),
            "pending": self.queue.pending_len(),
            "acted": self.acted,
            "dismissed": self.dismissed,
            "expired": self.expired,
            "presented_id": self.presented.map(|(id, _)| Self::view_id(id)),
            "motion_progress": self.motion.progress(),
            "rtl": self.rtl,
            "text_scale": text_scale,
        })
    }
}

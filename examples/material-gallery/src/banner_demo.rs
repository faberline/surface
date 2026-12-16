use surface_app::View;
use surface_material::{BannerAction, BannerOptions, BannerSeverity, Density, Theme};

use crate::Message;

#[derive(Clone)]
pub enum BannerDemoEvent {
    SetSeverity(BannerSeverity),
    SetDensity(Density),
    Action(&'static str),
    Dismiss,
    Restore,
}

pub(crate) struct BannerDemo {
    severity: BannerSeverity,
    density: Density,
    dismissed: bool,
    last_action: &'static str,
}

impl Default for BannerDemo {
    fn default() -> Self {
        Self {
            severity: BannerSeverity::Info,
            density: Density::Standard,
            dismissed: false,
            last_action: "none",
        }
    }
}

impl BannerDemo {
    pub(crate) fn update(&mut self, event: BannerDemoEvent) {
        match event {
            BannerDemoEvent::SetSeverity(severity) => {
                self.severity = severity;
                self.dismissed = false;
            }
            BannerDemoEvent::SetDensity(density) => self.density = density,
            BannerDemoEvent::Action(label) => self.last_action = label,
            BannerDemoEvent::Dismiss => self.dismissed = true,
            BannerDemoEvent::Restore => self.dismissed = false,
        }
    }

    pub(crate) fn card(&self, t: &Theme) -> View<Message> {
        let mut children = vec![
            t.heading("banner-demo-heading", "Banner (橫幅通知)"),
            t.row([
                t.tonal_button(
                    "banner-sev-info",
                    "Info",
                    Message::BannerDemo(BannerDemoEvent::SetSeverity(BannerSeverity::Info)),
                ),
                t.tonal_button(
                    "banner-sev-warning",
                    "Warning",
                    Message::BannerDemo(BannerDemoEvent::SetSeverity(BannerSeverity::Warning)),
                ),
                t.tonal_button(
                    "banner-sev-error",
                    "Error",
                    Message::BannerDemo(BannerDemoEvent::SetSeverity(BannerSeverity::Error)),
                ),
                t.tonal_button(
                    "banner-density-std",
                    "0",
                    Message::BannerDemo(BannerDemoEvent::SetDensity(Density::Standard)),
                ),
                t.tonal_button(
                    "banner-density-compact",
                    "-2",
                    Message::BannerDemo(BannerDemoEvent::SetDensity(Density::Compact)),
                ),
                t.tonal_button(
                    "banner-density-dense",
                    "-3",
                    Message::BannerDemo(BannerDemoEvent::SetDensity(Density::Dense)),
                ),
            ]),
        ];

        if self.dismissed {
            children.push(t.button(
                "banner-restore",
                "重新顯示橫幅",
                Message::BannerDemo(BannerDemoEvent::Restore),
            ));
        } else {
            let (title, message) = match self.severity {
                BannerSeverity::Info => (
                    "連線狀態",
                    "所有工作區代理已與本機伺服器同步。",
                ),
                BannerSeverity::Success => ("建置完成", "所有檢查已通過。"),
                BannerSeverity::Warning => (
                    "Auto-Ask 模式",
                    "此分頁正在等待權限確認，請檢查工作區設定。",
                ),
                BannerSeverity::Error => (
                    "連線中斷",
                    "無法連線至後端服務，請重試或檢視記錄。",
                ),
            };
            let options = BannerOptions::new("banner-demo-sample", message)
                .with_title(title)
                .with_severity(self.severity)
                .with_density(self.density)
                .with_dismiss_label("關閉橫幅");
            children.push(t.banner(
                options,
                [
                    BannerAction::new(
                        "banner-action-retry",
                        "重試",
                        Message::BannerDemo(BannerDemoEvent::Action("retry")),
                    ),
                    BannerAction::new(
                        "banner-action-details",
                        "檢視詳情",
                        Message::BannerDemo(BannerDemoEvent::Action("details")),
                    ),
                ],
                Some(Message::BannerDemo(BannerDemoEvent::Dismiss)),
            ));
        }

        children.push(t.text(
            "banner-demo-status",
            format!(
                "Density {} · Last action: {}",
                self.density, self.last_action
            ),
        ));
        t.card("banner-demo-card", children)
    }
}

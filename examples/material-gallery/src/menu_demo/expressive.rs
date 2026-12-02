use surface_app::{DisplayContrast, View};
use surface_material::{
    CommandMenuItem, CommandMenuOptions, Theme, VerticalDetailMenuAppearance,
    VerticalMenuDetailGroup, VerticalMenuDetailItem, VerticalMenuGroupBoundary,
    VerticalMenuSelection, VerticalMenuSubmenu, VerticalMenuSubmenusOptions, VerticalMenuTrailing,
};

use super::choices::{self, LOCKED, NAME, RECENT, SIZE};
use super::{MenuDemo, MenuDemoEvent, SUBMENU, SUBMENU_ROW};
use crate::Message;

impl MenuDemo {
    pub(super) fn expressive_menu(
        &self,
        theme: &Theme,
        options: CommandMenuOptions<'_>,
        contrast: DisplayContrast,
        trigger: View<Message>,
    ) -> View<Message> {
        use choices::MenuChoice::{SortByName, ToggleSize, Unavailable};
        use MenuDemoEvent::{ChangeChoice, Choose, CloseExport, Dismiss, OpenExport};

        let checked: Vec<_> = self.choices.checked().collect();
        let groups = [
            VerticalMenuDetailGroup {
                id: "menu-demo-file-group",
                label: Some("檔案"),
                mode: VerticalMenuSelection::Commands,
                items: vec![
                    row(SUBMENU_ROW, "匯出選項", OpenExport, false),
                    row("menu-demo-inbox", "移到收件匣", Choose("移到收件匣"), false),
                    row("menu-demo-archive", "封存", Choose("封存"), true),
                    VerticalMenuDetailItem {
                        trailing: Some(VerticalMenuTrailing::Badge {
                            accessible_name: "2 項更新",
                            label: Some("2"),
                        }),
                        ..row(
                            "menu-demo-details",
                            "顯示詳細資料",
                            Choose("顯示詳細資料"),
                            false,
                        )
                    },
                ],
            },
            VerticalMenuDetailGroup {
                id: "menu-demo-choice-sort",
                label: Some("排序方式"),
                mode: VerticalMenuSelection::Single {
                    selected_id: Some(self.choices.sort()),
                },
                items: vec![
                    row(RECENT, "最近修改", ChangeChoice(SortByName(false)), false),
                    row(NAME, "名稱", ChangeChoice(SortByName(true)), false),
                ],
            },
            VerticalMenuDetailGroup {
                id: "menu-demo-choice-fields",
                label: Some("在清單中顯示"),
                mode: VerticalMenuSelection::Multiple {
                    checked_ids: &checked,
                },
                items: vec![
                    row(
                        SIZE,
                        "檔案大小與可用空間的詳細資料",
                        ChangeChoice(ToggleSize),
                        false,
                    ),
                    row(LOCKED, "鎖定狀態", ChangeChoice(Unavailable), true),
                ],
            },
        ];
        let child = VerticalMenuSubmenu {
            id: SUBMENU_ROW,
            panel_id: SUBMENU,
            label: "匯出選項",
            preferred_width: 224.,
            groups: vec![VerticalMenuDetailGroup {
                id: "menu-demo-export-format",
                label: None,
                mode: VerticalMenuSelection::Commands,
                items: vec![
                    VerticalMenuDetailItem {
                        description: Some("保留文件版面"),
                        trailing: Some(VerticalMenuTrailing::Label("Cmd+E")),
                        ..row(
                            "menu-demo-export-pdf",
                            "匯出 PDF",
                            Choose("匯出 PDF"),
                            false,
                        )
                    },
                    row("menu-demo-export-csv", "匯出 CSV", Choose("匯出 CSV"), true),
                ],
            }],
            measurement: &self.submenu_measurement,
            motion: Some(&self.submenu_motion),
            on_open: Message::MenuDemo(OpenExport),
            on_close: Message::MenuDemo(CloseExport),
        };
        let boundary = if self.grouped {
            VerticalMenuGroupBoundary::Gap
        } else {
            VerticalMenuGroupBoundary::Divider
        };
        theme.vertical_detail_menu_with_submenus(
            VerticalMenuSubmenusOptions {
                menu: options,
                appearance: VerticalDetailMenuAppearance {
                    choice: choices::appearance(self.vibrant, contrast),
                    contrast,
                    boundary,
                },
                active_submenu: self.active_submenu,
                submenus: vec![child],
                motion: Some(&self.popup_motion),
            },
            trigger,
            groups,
            Message::MenuDemo(Dismiss),
            &self.measurement,
        )
    }
}

fn row(
    id: &'static str,
    label: &'static str,
    event: MenuDemoEvent,
    disabled: bool,
) -> VerticalMenuDetailItem<'static, Message> {
    CommandMenuItem {
        id,
        label,
        leading_icon: None,
        trailing_icon: None,
        disabled,
        on_press: Message::MenuDemo(event),
    }
    .into()
}

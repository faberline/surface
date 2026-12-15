//! Material 3 semantic Light-DOM HTML components, HTML renderer, CSS tokens,
//! and progressive-enhancement Custom Elements for Surface.

pub mod button;
pub mod card;
pub mod checkbox;
pub mod css;
pub mod dialog;
pub mod elements;
pub mod feedback;
pub mod host;
pub mod href;
pub mod icon;
pub mod menu;
pub mod navigation;
pub mod node;
pub mod render;
pub mod selection;
pub mod table;
pub mod tabs;
pub mod text_field;
pub mod validate;

pub use button::{
    baseline_button, button, BaselineButtonOptions, ButtonAction, ButtonAppearance, ButtonIcon,
    ButtonOptions, ButtonShape, ButtonSize, SubmitAction,
};
pub use card::{card, CardAction, CardButtonAction, CardContent, CardKind, CardOptions, CardTag};
pub use checkbox::{checkbox, CheckboxOptions, CheckboxState};
pub use css::{
    generate_combined_css, generate_combined_css_from_parts, generate_tokens_css,
    theme_css_from_seed, CssFile, BASE_CSS, BUTTON_CSS, CARD_CSS, CHECKBOX_CSS, COMBINED_CSS,
    COMBINED_CSS_HASH, CSS_FILES, DIALOG_CSS, FEEDBACK_CSS, MENU_CSS, NAVIGATION_CSS,
    SELECTION_CSS, TABLE_CSS, TABS_CSS, TEXT_FIELD_CSS, TOKENS_CSS, VERSION,
};
pub use dialog::{dialog, DialogOptions};
pub use elements::{ELEMENTS_JS, ELEMENTS_JS_HASH};
pub use feedback::{
    badge, banner, chip, chip_group, snackbar, BadgeKind, BadgeOptions, BannerOptions,
    BannerSeverity, ChipAction, ChipGroupOptions, ChipKind, ChipOptions, ChipRemoveAction,
    SnackbarOptions,
};
pub use host::{Host, Plain};
pub use href::Href;
pub use icon::{icon_element, icon_node, IconSource};
pub use menu::{menu, MenuEntry, MenuItem, MenuItemAction, MenuOptions, MenuPlacement};
pub use navigation::{
    app_scaffold, nav_drawer, nav_rail, top_app_bar, AppScaffoldOptions, NavDestination,
    NavDrawerKind, NavDrawerOptions, NavDrawerSection, NavRailOptions, TopAppBarAppearance,
    TopAppBarOptions,
};
pub use node::{Element, Event, Node, Value};
pub use render::{escape_html, render_node, render_nodes, write_node};
pub use selection::{
    radio, radio_group, select, switch, RadioGroupOptions, RadioOption, RadioOptions,
    RadioOrientation, SelectAppearance, SelectItem, SelectOption, SelectOptions, SwitchOptions,
};
pub use table::{table, TableAlign, TableColumn, TableDensity, TableOptions, TableRow, TableSort};
pub use tabs::{tabs, TabItem, TabsAppearance, TabsOptions};
pub use text_field::{
    text_field, TextFieldAdornments, TextFieldAffix, TextFieldAppearance, TextFieldCounterOptions,
    TextFieldEditability, TextFieldKind, TextFieldLines, TextFieldOptions,
};
pub use validate::{validate_nodes, validate_tree, ValidationError};

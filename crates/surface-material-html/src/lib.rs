//! Material 3 semantic Light-DOM HTML components, HTML renderer, CSS tokens,
//! and progressive-enhancement Custom Elements for Surface.

pub mod atlas;
pub mod button;
pub mod button_group;
pub mod card;
pub mod carousel;
pub mod checkbox;
pub mod css;
pub mod date_picker;
pub mod dialog;
pub mod divider;
pub mod elements;
pub mod fab;
pub mod feedback;
pub mod host;
pub mod href;
pub mod icon;
pub mod icon_button;
pub mod list;
pub mod menu;
pub mod nav_bar;
pub mod navigation;
pub mod node;
pub mod progress;
pub mod render;
pub mod scroll_field;
pub mod search;
pub mod segmented_button;
pub mod selection;
pub mod sheet;
pub mod slider;
pub mod split_button;
pub mod table;
pub mod tabs;
pub mod text_field;
pub mod time_picker;
pub mod toolbar;
pub mod tooltip;
pub mod validate;

pub use surface_material_tokens::{Density, MotionScheme, TargetMode};

pub use atlas::{
    atlas_css, policy_box, spec_grid, suite_bar, PolicyBox, SpecGrid, SpecItem, SuiteBar,
    SuiteBarItem, SuiteBarLangToggle, ATLAS_CSS,
};
pub use button::{
    baseline_button, button, BaselineButtonOptions, ButtonAction, ButtonAppearance, ButtonIcon,
    ButtonOptions, ButtonShape, ButtonSize, SubmitAction,
};
pub use button_group::{
    button_group, ButtonGroupItem, ButtonGroupKind, ButtonGroupOptions, ButtonGroupSelection,
};
pub use card::{card, CardAction, CardButtonAction, CardContent, CardKind, CardOptions, CardTag};
pub use carousel::{carousel, CarouselItem, CarouselLayout, CarouselOptions};
pub use checkbox::{checkbox, CheckboxOptions, CheckboxState};
pub use css::{
    generate_combined_css, generate_combined_css_from_parts, generate_tokens_css,
    theme_css_from_seed, CssFile, BASE_CSS, BUTTON_CSS, BUTTON_GROUP_CSS, CARD_CSS, CAROUSEL_CSS,
    CHECKBOX_CSS, COMBINED_CSS, COMBINED_CSS_HASH, CSS_FILES, DATE_PICKER_CSS, DIALOG_CSS,
    DIVIDER_CSS, FAB_CSS, FEEDBACK_CSS, ICON_BUTTON_CSS, LIST_CSS, MENU_CSS, NAVIGATION_CSS,
    NAV_BAR_CSS, PROGRESS_CSS, SCROLL_FIELD_CSS, SEARCH_CSS, SEGMENTED_BUTTON_CSS, SELECTION_CSS,
    SHEET_CSS, SLIDER_CSS, SPLIT_BUTTON_CSS, TABLE_CSS, TABS_CSS, TEXT_FIELD_CSS, TIME_PICKER_CSS,
    TOKENS_CSS, TOOLBAR_CSS, TOOLTIP_CSS, VERSION,
};
pub use date_picker::{
    date_picker, date_range_picker, days_in_month, docked_date_picker, CalendarDate,
    DatePickerOptions, DateRangePickerOptions, DockedDatePickerOptions,
};
pub use dialog::{dialog, DialogOptions};
pub use divider::{divider, DividerInset, DividerOptions, DividerOrientation, DividerWeight};
pub use elements::{ELEMENTS_JS, ELEMENTS_JS_HASH};
pub use fab::{
    extended_fab, fab, fab_menu, ExtendedFabOptions, FabMenuItem, FabMenuOptions, FabOptions,
    FabPalette, FabSize,
};
pub use feedback::{
    badge, banner, chip, chip_group, snackbar, BadgeKind, BadgeOptions, BannerOptions,
    BannerSeverity, ChipAction, ChipGroupOptions, ChipKind, ChipOptions, ChipRemoveAction,
    SnackbarOptions,
};
pub use host::{Host, Plain};
pub use href::Href;
pub use icon::{icon_element, icon_node, IconSource};
pub use icon_button::{
    icon_button, IconButtonAppearance, IconButtonOptions, IconButtonShape, IconButtonSize,
    IconButtonWidth,
};
pub use list::{list, ListItem, ListItemAction, ListOptions, ListSelection, ListStyle};
pub use menu::{menu, MenuEntry, MenuItem, MenuItemAction, MenuOptions, MenuPlacement};
pub use nav_bar::{nav_bar, NavBarLayout, NavBarOptions};
pub use navigation::{
    app_scaffold, nav_drawer, nav_rail, top_app_bar, AppScaffoldOptions, NavDestination,
    NavDrawerKind, NavDrawerOptions, NavDrawerSection, NavRailOptions, TopAppBarAppearance,
    TopAppBarOptions,
};
pub use node::{Element, Event, Node, Value, DENSITY_ATTR, MOTION_ATTR, TARGET_ATTR};
pub use progress::{
    circular_progress, linear_progress, loading_indicator, progress_indicator,
    LoadingIndicatorKind, LoadingIndicatorOptions, ProgressIndicatorOptions, ProgressKind,
    ProgressShape,
};
pub use render::{escape_html, render_node, render_nodes, write_node};
pub use scroll_field::{
    scroll_field, ScrollChoice, ScrollFieldKind, ScrollFieldOptions, ScrollFieldSize,
};
pub use search::{search, SearchKind, SearchOptions, SearchSuggestion, SearchSuggestionAction};
pub use segmented_button::{
    segmented_button, SegmentAction, SegmentItem, SegmentedButtonOptions, SegmentedSelection,
};
pub use selection::{
    radio, radio_group, select, switch, RadioGroupOptions, RadioOption, RadioOptions,
    RadioOrientation, SelectAppearance, SelectItem, SelectOption, SelectOptions, SwitchOptions,
};
pub use sheet::{
    bottom_sheet, side_sheet, BottomSheetOptions, SheetKind, SideSheetEdge, SideSheetOptions,
};
pub use slider::{slider, SliderOptions, SliderSize};
pub use split_button::{split_button, SplitButtonAppearance, SplitButtonOptions};
pub use table::{table, TableAlign, TableColumn, TableDensity, TableOptions, TableRow, TableSort};
pub use tabs::{tabs, TabItem, TabsAppearance, TabsOptions};
pub use text_field::{
    text_field, TextFieldAdornments, TextFieldAffix, TextFieldAppearance, TextFieldCounterOptions,
    TextFieldEditability, TextFieldKind, TextFieldLines, TextFieldOptions,
};
pub use time_picker::{time_picker, TimeClockFormat, TimePickerMode, TimePickerOptions};
pub use toolbar::{toolbar, ToolbarKind, ToolbarOptions, ToolbarOrientation, ToolbarPalette};
pub use tooltip::{tooltip, TooltipKind, TooltipOptions, TooltipPlacement};
pub use validate::{validate_nodes, validate_tree, ValidationError};

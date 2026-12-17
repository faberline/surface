//! A small Material 3-inspired component set. Values remain renderer-independent.
use surface::{Align, Color, Length, Node, Role, Style};
use surface_app::{CursorStyle, View};
pub mod adaptive;
mod adaptive_navigation_scaffold;
mod app_bar;
mod app_bar_scroll;
mod app_bar_search;
mod badge;
mod badge_motion;
mod banner;
mod baseline_segmented_button;
mod basic_dialog;
mod bottom_sheet;
mod bottom_sheet_anchors;
mod bottom_sheet_motion;
mod button;
mod button_group;
mod button_group_layout;
mod button_group_motion;
mod card;
mod carousel;
mod carousel_layout;
mod carousel_state;
mod checkbox;
mod chip;
mod chip_group;
mod chip_reorder;
mod command_menu;
mod components;
mod data_table;
mod date_picker;
mod date_picker_state;
mod date_range_picker;
mod date_range_picker_state;
mod divider;
mod docked_date_picker;
mod docked_date_picker_state;
mod elevation;
mod extended_fab;
mod extended_fab_motion;
mod fab;
mod fab_menu;
mod fab_menu_layout;
mod fab_menu_motion;
mod fab_motion;
mod flexible_navigation_bar;
mod full_screen_dialog;
mod icon;
mod icon_button;
mod list;
mod loading_indicator;
mod material_symbols;
mod menu_layout;
pub mod motion;
mod navigation_drawer;
mod outlined_text_field;
mod progress_indicator;
mod radio;
mod scroll_choice_catalog;
mod scroll_choice_field_state;
mod scroll_field;
mod scroll_field_state;
mod search_layout;
mod search_motion;
mod search_overlay;
mod select;
pub mod shape;
mod side_sheet;
mod snackbar;
mod snackbar_interaction;
mod snackbar_motion;
mod snackbar_state;
mod split_button;
mod split_button_layout;
mod split_button_motion;
mod standard_navigation_drawer;
mod standard_slider;
mod svg_path;
mod switch;
mod tab_bar;
mod text_field_adornments;
mod text_field_counter;
mod text_field_label_notch;
mod time_dial;
mod time_dial_state;
mod time_input;
mod time_input_state;
mod time_scroll;
mod time_scroll_state;
#[cfg(test)]
mod token_parity;
mod tokens;
mod toolbar;
mod toolbar_motion;
mod toolbar_scroll;
mod tooltip;
mod tooltip_motion;
mod tooltip_state;
pub mod typography;
mod vector_icon;
mod wide_navigation_rail;
pub use adaptive_navigation_scaffold::AdaptiveNavigationScaffoldOptions;
pub use app_bar::{
    AppBarContent, AppBarKind, AppBarOptions, AppBarSearchEntryOptions, AppBarTitleAlignment,
    AppBarVisibility, AppBarVisibilityMeasurement,
};
pub use app_bar_scroll::{
    AppBarScroll, AppBarScrollBehavior, AppBarScrollSettle, AppBarScrollUpdate,
};
pub use app_bar_search::{
    AppBarSearchContent, AppBarSearchMotion, AppBarSearchOptions, AppBarSearchTransition,
};
pub use badge::{BadgeBoundary, BadgeContent, BadgedAnchorOptions};
pub use badge_motion::BadgeMotion;
pub use banner::{BannerAction, BannerOptions, BannerSeverity};
pub use baseline_segmented_button::{
    BaselineClearableSegmentedButtonOptions, BaselineSegmentedButtonOptions, BaselineSegmentedItem,
    BaselineSegmentedSelection, BaselineSegmentedStyle,
};
pub use basic_dialog::{
    BasicDialogConfirmOptions, BasicDialogConfirmStyle, BasicDialogContent, BasicDialogMotion,
    BasicDialogOptions,
};
pub use bottom_sheet::{
    BottomSheetContent, BottomSheetHeights, BottomSheetOptions, BottomSheetPlacement,
    BottomSheetPresentation, BottomSheetState, PlacedBottomSheetOptions,
};
pub use bottom_sheet_anchors::{AnchoredBottomSheetMotion, BottomSheetAnchor, BottomSheetAnchors};
pub use bottom_sheet_motion::BottomSheetMotion;
pub use button::{
    BaselineButtonOptions, ButtonAppearance, ButtonIcon, ButtonOptions, ButtonShape, ButtonSize,
    ButtonTargetDensity,
};
pub use button_group::{
    ButtonGroupAppearance, ButtonGroupItem, ButtonGroupKind, ButtonGroupOptions,
    ButtonGroupOverflow, ButtonGroupSelection, ButtonGroupShape, ButtonGroupSize, ButtonGroupWidth,
};
pub use button_group_motion::ButtonGroupMotion;
pub use card::{CardAction, CardContent, CardInteraction, MaterialCardOptions};
pub use carousel::{
    CarouselControlOptions, CarouselItem, CarouselKind, CarouselNavigationOptions, CarouselOptions,
    CarouselOrientation, CarouselPaginationOptions,
};
pub use carousel_layout::{CarouselLayout, CarouselSlot};
pub use carousel_state::{CarouselInput, CarouselState};
pub use checkbox::{CheckboxMotion, CheckboxOptions, CheckboxPose};
pub use chip::{ChipContent, ChipLeading, ChipOptions, ChipRemove, ChipStyle, ChipTrailing};
pub use chip_group::ChipGridLayout;
pub use chip_reorder::{
    ChipReorderBinding, ChipReorderField, ChipReorderInput, ChipReorderRequest, ChipReorderState,
};
pub use command_menu::{
    CommandMenuEntry, CommandMenuItem, CommandMenuMeasurement, CommandMenuOptions, CommandMenuRow,
    CommandMenuSubmenu, CommandMenuWithSubmenusOptions, MenuAtOptions, MenuPopupMotion,
    MenuTypeahead, MenuTypeaheadItem, SharedMenuTypeahead, VerticalChoiceMenuAppearance,
    VerticalChoiceMenuGroup, VerticalCommandMenuGroup, VerticalDetailMenuAppearance,
    VerticalMenuDetailGroup, VerticalMenuDetailItem, VerticalMenuGroupBoundary,
    VerticalMenuPalette, VerticalMenuSelection, VerticalMenuSubmenu, VerticalMenuSubmenusOptions,
    VerticalMenuTrailing, TYPEAHEAD_TIMEOUT_MS,
};
pub use components::{
    BadgedNavigationBarItem, ButtonKind, CardKind, CheckValue, ChipKind, ChoiceState, DividerKind,
    FabColor, FabSize, IconButtonKind, LoadingKind, NavigationBarIcon, NavigationRailItem,
    SegmentPosition,
};
pub use data_table::{
    DataTableAlign, DataTableColumn, DataTableOptions, DataTableRow, DataTableSort,
};
pub use date_picker::{
    DatePickerLabels, DatePickerLayout, DatePickerOptions, DatePickerSwipe, DatePickerSwipeInput,
};
pub use date_picker_state::{
    CivilDate, DateBounds, DateInputError, DateInputFormat, DateInputOrder, DateInputSeparator,
    DatePickerConstraints, DatePickerEffect, DatePickerEvent, DatePickerLocale, DatePickerMode,
    DatePickerSession, DatePickerStep, StepDirection, Weekday, YearMonth,
};
pub use date_range_picker::{
    DateRangePickerInput, DateRangePickerLabels, DateRangePickerOptions, DateRangePickerSession,
};
pub use date_range_picker_state::{
    CivilDateRange, DateRangeConstraints, DateRangeEffect, DateRangeEndpoint, DateRangeEvent,
    DateRangeMode, DateRangePairError, DateRangePickerState, DateRangePosition,
    DateRangeValidation,
};
pub use divider::{DividerLayout, DividerWeight};
pub use docked_date_picker::{DockedDatePickerLabels, DockedDatePickerOptions};
pub use docked_date_picker_state::{
    place_docked_date_picker, DockedDatePickerEvent, DockedDatePickerMode, DockedDatePickerState,
};
pub use elevation::Elevation;
pub use extended_fab::{
    ExtendedFabAppearance, ExtendedFabContent, ExtendedFabElevation, ExtendedFabOptions,
    ExtendedFabSize,
};
pub use extended_fab_motion::{ExtendedFabMotion, ExtendedFabScroll};
pub use fab::{
    ExpressiveFabAppearance, ExpressiveFabContent, ExpressiveFabElevation, ExpressiveFabOptions,
    ExpressiveFabSize,
};
pub use fab_menu::{
    FabMenuAppearance, FabMenuContent, FabMenuItem, FabMenuOptions, FabMenuPresentation,
};
pub use fab_menu_layout::{
    fab_menu_edge_margin, place_fab_menu_floating, place_fab_menu_trigger, place_fab_menu_web,
    FAB_MENU_LIST_INSET,
};
pub use fab_menu_motion::{FabMenuItemMotion, FabMenuMotion, FabMenuMotionTarget};
pub use fab_motion::{ExpressiveFabMotion, ExpressiveFabRipple};
pub use flexible_navigation_bar::{
    BadgedFlexibleNavigationBarItem, FlexibleNavigationBarOptions, NavigationBarDestination,
    NavigationBarMotion,
};
pub use full_screen_dialog::{
    full_screen_dialog_layout, FullScreenDialogAnchor, FullScreenDialogLayout,
    FullScreenDialogMotion, FullScreenDialogOptions, FullScreenDialogTransition,
};
pub use icon::IconSize;
pub use icon_button::{
    IconButtonOptions, IconButtonShape, IconButtonSize, IconButtonWidth, MaterialIcon,
};
pub use list::{
    ExpandableListOptions, ExpandableListRow, ListExpansionMotion, ListItem, ListLines, ListMedia,
    ListMediaKind, ListMode, ListOptions, ListReorderEntry, ListReorderInput, ListReorderRequest,
    ListReorderState, ListStyle, ListSupplementaryAction, ListTrailing, MediaListItem,
    MediaListMode, MediaListOptions, MultiActionListItem, MultiActionListOptions,
    MultiSelectListOptions, ReorderableListItem, ReorderableListOptions, RichListItem,
};
pub use loading_indicator::{
    LoadingIndicatorColors, LoadingIndicatorMotion, LoadingIndicatorOptions, LoadingIndicatorPose,
};
pub use material_symbols::MaterialSymbol;
pub use menu_layout::{place_menu, place_menu_at_point, MenuAnchor, MenuLayout, MenuPlacement};
pub use navigation_drawer::{
    ModalNavigationDrawerOptions, NavigationDrawerItem, NavigationDrawerSwipe,
};
pub use outlined_text_field::OutlinedTextFieldOptions as TextFieldOptions;
pub use outlined_text_field::{
    KeyedTextFieldTheme, MultilineTextFieldSize, OutlinedTextFieldOptions, TextFieldEditability,
    TextFieldTheme,
};
pub use progress_indicator::{
    ProgressIndicatorColors, ProgressIndicatorOptions, ProgressIndicatorThickness, ProgressShape,
    ProgressState,
};
pub use radio::{RadioGroupLayout, RadioGroupOptions, RadioMotion, RadioOptions, RadioPose};
pub use scroll_choice_catalog::{
    ScrollChoice, ScrollChoiceCatalog, ScrollChoiceCatalogError, ScrollChoiceItem,
    ScrollChoiceMatch, ScrollChoiceMatchKind, ScrollChoiceQueryError,
};
pub use scroll_choice_field_state::{ScrollChoiceEvent, ScrollChoiceState};
pub use scroll_field::{
    scroll_choice_field_layout, scroll_field_layout, scroll_field_modal_layout,
    scroll_field_pair_layout, scroll_field_popup_layout, ScrollChoiceFieldOptions,
    ScrollFieldLayout, ScrollFieldModalLayout, ScrollFieldModalOptions, ScrollFieldOptions,
    ScrollFieldPairLayout, ScrollFieldPairOptions, ScrollFieldPopupLayout, ScrollFieldPopupOptions,
    ScrollFieldSize,
};
pub use scroll_field_state::{
    ScrollFieldDrag, ScrollFieldError, ScrollFieldEvent, ScrollFieldMode, ScrollFieldRange,
    ScrollFieldState, ScrollFieldStep,
};
pub use search_layout::SearchStyle;
pub use search_motion::{SearchOverlayMotion, SearchOverlayMotionTarget};
pub use search_overlay::{SearchOpenerOptions, SearchOverlayContent, SearchOverlayOptions};
pub use select::{SelectAppearance, SelectMeasurement, SelectOption, SelectOptions};
pub use side_sheet::{
    SideSheetContent, SideSheetEdge, SideSheetMotion, SideSheetOptions, SideSheetPresentation,
    SideSheetStyle,
};
pub use snackbar::SnackbarOptions;
pub use snackbar_interaction::{snackbar_is_held, SnackbarSwipe};
pub use snackbar_motion::SnackbarMotion;
pub use snackbar_state::{SnackbarDuration, SnackbarId, SnackbarQueue};
pub use split_button::{
    SplitButtonAppearance, SplitButtonContent, SplitButtonLeading, SplitButtonMenu,
    SplitButtonMenuItem, SplitButtonOptions, SplitButtonSize,
};
pub use split_button_layout::{place_split_button_popup, SplitButtonAnchor};
pub use split_button_motion::SplitButtonMotion;
pub use standard_navigation_drawer::{
    StandardNavigationDrawerMode, StandardNavigationDrawerOptions,
};
pub use standard_slider::VerticalStandardSliderPlacement;
pub use standard_slider::{
    RangeSliderChange, RangeSliderOptions, RangeSliderThumb, SliderInsetIcon, StandardSliderMode,
    StandardSliderOptions, StandardSliderSize,
};
pub use surface_material_tokens::{Density, TargetMode};
pub use switch::{
    SwitchDragEvent, SwitchDragState, SwitchIcons, SwitchMotion, SwitchOptions, SwitchPose,
};
pub use tab_bar::{
    BadgedTabItem, SwipeableTabPanelOptions, TabActivation, TabBarInput, TabBarKind, TabBarLayout,
    TabBarMotion, TabBarOptions, TabItem, TabLabelFitError, TabPageSwipe, TabPageSwipeInput,
    TabPanelEntry,
};
pub use text_field_adornments::{
    TextFieldAdornments, TextFieldAffix, TextFieldAppearance, TextFieldTrailingAction,
};
pub use text_field_counter::TextFieldCounterOptions;
pub use time_dial::{
    time_dial_baseline_layout, time_dial_layout, DialHandMotion, TimeDialLabels, TimeDialLayout,
    TimeDialOptions,
};
pub use time_dial_state::{DialEvent, DialMode, DialPoint, DialPreview, DialState};
pub use time_input::{TimeInputLabels, TimeInputOptions, TimeInputPresentation};
pub use time_input_state::{
    ClockFormat, PeriodPosition, TimeField, TimeInputEffect, TimeInputError, TimeInputEvent,
    TimeInputLocale, TimeInputSession, TimeInputValidation, TimeOfDay, TimePeriod,
};
pub use time_scroll::{time_scroll_layout, TimeScrollLabels, TimeScrollLayout, TimeScrollOptions};
pub use time_scroll_state::{
    TimeScrollColumn, TimeScrollDrag, TimeScrollEvent, TimeScrollMode, TimeScrollState,
    TimeScrollStep,
};
pub use tokens::ColorScheme;
pub use toolbar::{
    ToolbarButtonOptions, ToolbarContent, ToolbarKind, ToolbarOptions, ToolbarPalette,
    ToolbarVisibility,
};
pub use toolbar_motion::{ToolbarSlideEdge, ToolbarVisibilityMeasurement, ToolbarVisibilityMotion};
pub use toolbar_scroll::{ToolbarScroll, ToolbarScrollBehavior};
pub use tooltip::{place_tooltip, TooltipKind, TooltipOptions, TooltipPlacement, TooltipSide};
pub use tooltip_motion::TooltipMotion;
pub use tooltip_state::{TooltipInput, TooltipState, TooltipUpdate};
pub use vector_icon::VectorIcon;
pub use wide_navigation_rail::{
    ModalWideNavigationRailCollapse, ModalWideNavigationRailOptions,
    ModalWideNavigationRailSwipeOptions, WideNavigationRailMode, WideNavigationRailMotion,
    WideNavigationRailMotionFrame, WideNavigationRailMotionKind, WideNavigationRailSwipe,
};

#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub colors: ColorScheme,
    pub is_dark: bool,
    pub primary: Color,
    pub on_primary: Color,
    pub background: Color,
    pub on_background: Color,
    pub container: Color,
    pub on_container: Color,
    pub outline: Color,
    pub disabled: Color,
    pub tonal: Color,
    pub on_tonal: Color,
    pub input_container: Color,
    /// Two-tier Material 3 density scale (`Standard = 0`, `Comfortable = -1`,
    /// `Compact = -2`, `Dense = -3`). Defaults to [`Density::Standard`].
    pub density: Density,
    /// Controls interactive hit-target sizing across fine desktop pointers and
    /// coarse touch pointers. Defaults to [`TargetMode::Auto`].
    pub target_mode: TargetMode,
    /// Motion physics scheme used for interactive springs. Defaults to
    /// [`motion::MotionScheme::Expressive`].
    pub motion_scheme: motion::MotionScheme,
    /// Whether the host's primary pointer is coarse (touch), for
    /// [`TargetMode::Auto`]. `None` (the default) means the host did not say;
    /// Auto then treats [`Density::Standard`] as touch-first and denser
    /// scales as fine-pointer desktop layouts. Set it with
    /// [`Self::with_coarse_pointer`].
    pub coarse_pointer: Option<bool>,
}
impl Theme {
    pub fn light() -> Self {
        static THEME: std::sync::OnceLock<Theme> = std::sync::OnceLock::new();
        *THEME.get_or_init(|| Self::from_seed(Color::rgb(103, 80, 164), false))
    }
    pub fn dark() -> Self {
        static THEME: std::sync::OnceLock<Theme> = std::sync::OnceLock::new();
        *THEME.get_or_init(|| Self::from_seed(Color::rgb(103, 80, 164), true))
    }
    pub fn from_seed(seed: Color, dark: bool) -> Self {
        Self::from_color_scheme(ColorScheme::from_seed(seed, dark), dark)
    }

    /// Generate a Tonal Spot theme at Material medium contrast (0.5).
    ///
    /// The seed's RGB channels select the palette; its alpha is ignored.
    /// This is an explicit theme choice, independent of host contrast settings.
    pub fn from_seed_medium_contrast(seed: Color, dark: bool) -> Self {
        Self::from_color_scheme(ColorScheme::medium_contrast(seed, dark), dark)
    }

    /// Generate a Tonal Spot theme at the highest Material contrast level.
    ///
    /// Keep the authored seed and light or dark appearance. Use a system
    /// palette instead when the host provides explicit forced colors.
    pub fn from_seed_high_contrast(seed: Color, dark: bool) -> Self {
        Self::from_color_scheme(ColorScheme::high_contrast(seed, dark), dark)
    }

    /// Use resolved system color pairs for a Canvas-backed theme.
    ///
    /// Each pair is `(background, foreground)`. Pass the host's effective
    /// light or dark appearance. Canvas and Button pairs stay separate.
    /// Components still need an explicit edge when their surfaces coincide.
    /// Focus, error and disabled states keep their own semantics. This theme
    /// does not change platform text selection paint.
    pub fn from_forced_colors(canvas: (Color, Color), button: (Color, Color), dark: bool) -> Self {
        Self::from_color_scheme(ColorScheme::forced_colors(canvas, button), dark)
    }

    fn from_color_scheme(colors: ColorScheme, dark: bool) -> Self {
        Self {
            colors,
            is_dark: dark,
            primary: colors.primary,
            on_primary: colors.on_primary,
            background: colors.surface,
            on_background: colors.on_surface,
            container: colors.surface_container,
            on_container: colors.on_surface,
            outline: colors.outline,
            disabled: tokens::blend(colors.surface, colors.on_surface, 0.12),
            tonal: colors.secondary_container,
            on_tonal: colors.on_secondary_container,
            input_container: colors.surface_container_highest,
            density: Density::Standard,
            target_mode: TargetMode::Auto,
            motion_scheme: motion::MotionScheme::Expressive,
            coarse_pointer: None,
        }
    }

    /// Return a copy of this theme that uses `colors`, with every derived
    /// color field (`primary`, `background`, `container`, `outline`,
    /// `disabled`, `tonal`, ...) recomputed from it. Density, target mode,
    /// motion scheme and pointer kind are kept.
    pub fn with_color_scheme(self, colors: ColorScheme, dark: bool) -> Self {
        Self::from_color_scheme(colors, dark).with_settings_from(&self)
    }

    /// Recompute the derived color fields from `self.colors` and
    /// `self.is_dark` after editing `colors` in place, so a custom scheme
    /// does not keep the baseline `disabled` fill.
    pub fn sync_derived_colors(&mut self) {
        *self = Self::from_color_scheme(self.colors, self.is_dark).with_settings_from(self);
    }

    /// Return a copy of this theme configured with `density`.
    pub fn with_density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// Return a copy of this theme configured with `mode`.
    pub fn with_target_mode(mut self, mode: TargetMode) -> Self {
        self.target_mode = mode;
        self
    }

    /// Return a copy of this theme that knows whether the host's primary
    /// pointer is coarse (touch). [`TargetMode::Auto`] then follows the
    /// pointer, the same as the HTML `@media (pointer: coarse)` rule.
    pub fn with_coarse_pointer(mut self, coarse: bool) -> Self {
        self.coarse_pointer = Some(coarse);
        self
    }

    /// Return a copy of this theme that follows the host's report. A setting
    /// the host did not report stays as it is.
    pub fn with_host_preferences(mut self, preferences: surface_app::HostPreferences) -> Self {
        self.coarse_pointer = preferences.coarse_pointer.or(self.coarse_pointer);
        self
    }

    /// Return a copy of this theme configured with `scheme`.
    pub fn with_motion_scheme(mut self, scheme: motion::MotionScheme) -> Self {
        self.motion_scheme = scheme;
        self
    }

    /// Resolve an optional per-component density override against this theme's density.
    pub const fn effective_density(&self, override_density: Option<Density>) -> Density {
        match override_density {
            Some(density) => density,
            None => self.density,
        }
    }

    /// Return a copy of this theme with an optional per-component density override applied.
    pub fn with_density_override(self, override_density: Option<Density>) -> Self {
        self.with_density(self.effective_density(override_density))
    }

    /// Resolve the interactive hit-target size for a component with `visual_size`
    /// rendered at `density`.
    ///
    /// - [`TargetMode::Touch`] always enforces at least `48 dp`.
    /// - [`TargetMode::Pointer`] always matches `visual_size`.
    /// - [`TargetMode::Auto`] follows [`Self::coarse_pointer`]: `48 dp` on a
    ///   coarse pointer, `visual_size` on a fine one. When the host has not
    ///   set it, Auto treats [`Density::Standard`] as touch-first (`48 dp`)
    ///   and denser scales as fine-pointer layouts (`visual_size`).
    pub fn hit_target_size(&self, visual_size: f32, density: Density) -> f32 {
        let coarse = self.coarse_pointer.unwrap_or(density == Density::Standard);
        self.target_mode.hit_target_size(visual_size, coarse)
    }

    /// Resolve the interactive hit-target size for an explicit pointer coarseness.
    pub fn hit_target_size_for(&self, visual_size: f32, is_coarse_pointer: bool) -> f32 {
        self.target_mode
            .hit_target_size(visual_size, is_coarse_pointer)
    }

    /// Return the configured spatial spring preset for `speed`.
    pub const fn spatial_spring(&self, speed: motion::MotionSpeed) -> motion::MotionSpring {
        self.motion_scheme
            .spring(motion::MotionTrack::Spatial, speed)
    }

    /// Preserve density, target mode, and motion scheme when deriving a forced-colors theme.
    pub(crate) fn with_settings_from(mut self, source: &Theme) -> Self {
        self.density = source.density;
        self.target_mode = source.target_mode;
        self.motion_scheme = source.motion_scheme;
        self.coarse_pointer = source.coarse_pointer;
        self
    }
    pub fn page<M>(&self, children: impl IntoIterator<Item = View<M>>) -> View<M> {
        View::new(
            Node::new(Role::Window, "Application")
                .id("surface-page")
                .styled(
                    Style::column()
                        .padding(28.)
                        .gap(24.)
                        .clip(true)
                        .background(self.background)
                        .foreground(self.on_background),
                ),
        )
        .children(children)
    }
    pub fn heading<M>(&self, id: &str, text: impl Into<String>) -> View<M> {
        let text = text.into();
        View::new(
            Node::new(Role::Heading, text.clone())
                .id(id)
                .text(text)
                .styled(
                    Style::default()
                        .with_text_style(typography::HEADLINE_LARGE)
                        .foreground(self.on_background),
                ),
        )
    }
    pub fn text<M>(&self, id: &str, text: impl Into<String>) -> View<M> {
        self.body_text(Role::Text, id, text.into())
    }
    /// Show a passive message with status semantics. It looks like
    /// [`Self::text`]. The platform accessibility adapters announce the
    /// message politely when the status first appears and again each time
    /// its text changes while it stays in the tree.
    ///
    /// Keep a non-empty ID while the message changes. An adapter tracks the
    /// live region by that ID. An empty ID turns tracking off, so nothing is
    /// announced. A new ID, or a status that leaves the tree and returns, is
    /// a new region and is announced as an insertion. A status that is
    /// hidden, has no size or lies outside an open modal is not announced.
    pub fn status<M>(&self, id: &str, text: impl Into<String>) -> View<M> {
        self.body_text(Role::Status, id, text.into())
    }
    fn body_text<M>(&self, role: Role, id: &str, text: String) -> View<M> {
        View::new(
            Node::new(role, text.clone()).id(id).text(text).styled(
                Style::default()
                    .with_text_style(typography::BODY_LARGE)
                    .foreground(self.on_background),
            ),
        )
    }
    pub fn card<M>(&self, id: &str, children: impl IntoIterator<Item = View<M>>) -> View<M> {
        View::new(
            Node::new(Role::Group, "Card").id(id).styled(
                Style::column()
                    .padding(24.)
                    .gap(16.)
                    .background(self.container)
                    .foreground(self.on_container)
                    .corners(shape::MEDIUM),
            ),
        )
        .children(children)
    }
    pub fn row<M>(&self, children: impl IntoIterator<Item = View<M>>) -> View<M> {
        View::new(
            Node::new(Role::Group, "Row")
                .styled(Style::row().gap(12.).align(Align::Center).wrap(true)),
        )
        .children(children)
    }
    pub fn button<M>(&self, id: &str, label: &str, message: M) -> View<M> {
        self.button_with(id, label, ButtonKind::Filled, false, message)
    }
    pub fn tonal_button<M>(&self, id: &str, label: &str, message: M) -> View<M> {
        self.button_with(id, label, ButtonKind::Tonal, false, message)
    }
    pub fn disabled_button<M>(&self, id: &str, label: &str, message: M) -> View<M> {
        self.button_with(id, label, ButtonKind::Filled, true, message)
    }
    pub fn checkbox<M>(&self, id: &str, label: &str, checked: bool, message: M) -> View<M> {
        self.checkbox_with(
            id,
            label,
            if checked {
                CheckValue::Checked
            } else {
                CheckValue::Unchecked
            },
            false,
            message,
        )
    }
    /// Controlled text field with runtime caret, selection and IME support.
    pub fn text_field<M>(
        &self,
        id: &str,
        label: &str,
        value: &str,
        on_input: impl Fn(String) -> M + 'static,
    ) -> View<M> {
        let height = self.density.scale_height(
            surface_material_tokens::components::text_field::FACE_MIN_HEIGHT,
            surface_material_tokens::components::text_field::MIN_VISUAL_HEIGHT,
        );
        let padding = self.density.scale_padding(16., 10.);
        View::new(
            Node::new(Role::TextInput, label).id(id).text(value).styled(
                Style::default()
                    .with_text_style(typography::BODY_LARGE)
                    .padding(padding)
                    .height(Length::Px(height))
                    .corners(shape::EXTRA_SMALL_TOP)
                    .background(self.input_container)
                    .foreground(self.on_container),
            ),
        )
        .on_input(on_input)
        .cursor(CursorStyle::Text)
    }
}
impl Default for Theme {
    fn default() -> Self {
        Self::light()
    }
}

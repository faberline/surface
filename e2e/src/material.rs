//! Material gallery journey: choices, slider, buttons, chips, dialogs,
//! menus, Tab cycles and mobile sizing.
//! Port of `scripts/browser-material.mjs` (M1–M23 in issue #62).

#[path = "material_adaptive_navigation_badges.rs"]
mod material_adaptive_navigation_badges;
#[path = "material_adaptive_navigation_scaffold.rs"]
mod material_adaptive_navigation_scaffold;
#[path = "material_adaptive_window_classes_qualification.rs"]
mod material_adaptive_window_classes_qualification;
#[path = "material_app_bar.rs"]
mod material_app_bar;
#[path = "material_app_bar_touch.rs"]
mod material_app_bar_touch;
#[path = "material_badge.rs"]
mod material_badge;
#[path = "material_badge_motion.rs"]
mod material_badge_motion;
#[path = "material_baseline_fab.rs"]
mod material_baseline_fab;
#[path = "material_bottom_sheet.rs"]
mod material_bottom_sheet;
#[path = "material_button_group.rs"]
mod material_button_group;
#[path = "material_button_group_system_colors.rs"]
mod material_button_group_system_colors;
#[path = "material_buttons.rs"]
mod material_buttons;
#[path = "material_buttons_qualification.rs"]
mod material_buttons_qualification;
#[path = "material_card.rs"]
mod material_card;
#[path = "material_carousel.rs"]
mod material_carousel;
#[path = "material_checkbox.rs"]
mod material_checkbox;
#[path = "material_chip_reorder.rs"]
mod material_chip_reorder;
#[path = "material_chips.rs"]
mod material_chips;
#[path = "material_choice_menu.rs"]
mod material_choice_menu;
#[path = "material_choice_menu_forced.rs"]
mod material_choice_menu_forced;
#[path = "material_command_menu.rs"]
mod material_command_menu;
#[path = "material_command_menu_submenus.rs"]
mod material_command_menu_submenus;
#[path = "material_date_picker.rs"]
mod material_date_picker;
#[path = "material_date_picker_gestures.rs"]
mod material_date_picker_gestures;
#[path = "material_date_pickers_qualification.rs"]
mod material_date_pickers_qualification;
#[path = "material_date_range_picker.rs"]
mod material_date_range_picker;
#[path = "material_dialog.rs"]
mod material_dialog;
#[path = "material_dialog_contrast.rs"]
mod material_dialog_contrast;
#[path = "material_divider.rs"]
mod material_divider;
#[path = "material_divider_composition.rs"]
mod material_divider_composition;
#[path = "material_docked_date_picker.rs"]
mod material_docked_date_picker;
#[path = "material_drawer.rs"]
mod material_drawer;
#[path = "material_elevation_foundation_qualification.rs"]
mod material_elevation_foundation_qualification;
#[path = "material_extended_fab.rs"]
mod material_extended_fab;
#[path = "material_fab.rs"]
mod material_fab;
#[path = "material_fab_contrast.rs"]
mod material_fab_contrast;
#[path = "material_fab_menu.rs"]
mod material_fab_menu;
#[path = "material_fab_menu_system_colors.rs"]
mod material_fab_menu_system_colors;
#[path = "material_filled_text_field.rs"]
mod material_filled_text_field;
#[path = "material_flexible_navigation_badges.rs"]
mod material_flexible_navigation_badges;
#[path = "material_flexible_navigation_bar.rs"]
mod material_flexible_navigation_bar;
#[path = "material_horizontal_navigation_bar.rs"]
mod material_horizontal_navigation_bar;
#[path = "material_icon_buttons.rs"]
mod material_icon_buttons;
#[path = "material_interaction_foundation_qualification.rs"]
mod material_interaction_foundation_qualification;
#[path = "material_list_actions.rs"]
mod material_list_actions;
#[path = "material_list_corners.rs"]
mod material_list_corners;
#[path = "material_list_expansion.rs"]
mod material_list_expansion;
#[path = "material_list_extension_ripple.rs"]
mod material_list_extension_ripple;
#[path = "material_list_media.rs"]
mod material_list_media;
#[path = "material_list_reorder.rs"]
mod material_list_reorder;
#[path = "material_list_ripple.rs"]
mod material_list_ripple;
#[path = "material_list_system_colors.rs"]
mod material_list_system_colors;
#[path = "material_lists.rs"]
mod material_lists;
#[path = "material_lists_multi.rs"]
mod material_lists_multi;
#[path = "material_loading.rs"]
mod material_loading;
#[path = "material_menus_expressive.rs"]
mod material_menus_expressive;
#[path = "material_menus_system_colors.rs"]
mod material_menus_system_colors;
#[path = "material_motion_springs_qualification.rs"]
mod material_motion_springs_qualification;
#[path = "material_multiline_text_field.rs"]
mod material_multiline_text_field;
#[path = "material_navigation_bar_qualification.rs"]
mod material_navigation_bar_qualification;
#[path = "material_navigation_drawer_qualification.rs"]
mod material_navigation_drawer_qualification;
#[path = "material_navigation_rail_qualification.rs"]
mod material_navigation_rail_qualification;
#[path = "material_outlined_text_field.rs"]
mod material_outlined_text_field;
#[path = "material_progress.rs"]
mod material_progress;
#[path = "material_radio.rs"]
mod material_radio;
#[path = "material_rail.rs"]
mod material_rail;
#[path = "material_range_slider.rs"]
mod material_range_slider;
#[path = "material_scroll_choice_fields.rs"]
mod material_scroll_choice_fields;
#[path = "material_scroll_fields.rs"]
mod material_scroll_fields;
#[path = "material_scroll_loop_fields.rs"]
mod material_scroll_loop_fields;
#[path = "material_scroll_modal_fields.rs"]
mod material_scroll_modal_fields;
#[path = "material_scroll_pair_fields.rs"]
mod material_scroll_pair_fields;
#[path = "material_scroll_popup_fields.rs"]
mod material_scroll_popup_fields;
#[path = "material_search_overlay.rs"]
mod material_search_overlay;
#[path = "material_search_overlay_qualification.rs"]
mod material_search_overlay_qualification;
#[path = "material_segmented.rs"]
mod material_segmented;
#[path = "material_segmented_system_colors.rs"]
mod material_segmented_system_colors;
#[path = "material_shape_clip_qualification.rs"]
mod material_shape_clip_qualification;
#[path = "material_side_sheet.rs"]
mod material_side_sheet;
#[path = "material_slider_forms.rs"]
mod material_slider_forms;
#[path = "material_slider_inset.rs"]
mod material_slider_inset;
#[path = "material_slider_system_colors.rs"]
mod material_slider_system_colors;
#[path = "material_snackbar.rs"]
mod material_snackbar;
#[path = "material_split_button.rs"]
mod material_split_button;
#[path = "material_split_button_qualification.rs"]
mod material_split_button_qualification;
#[path = "material_standard_slider.rs"]
mod material_standard_slider;
#[path = "material_switch.rs"]
mod material_switch;
#[path = "material_tabs.rs"]
mod material_tabs;
#[path = "material_text_field_adornments.rs"]
mod material_text_field_adornments;
#[path = "material_text_field_boundary_motion.rs"]
mod material_text_field_boundary_motion;
#[path = "material_text_field_counter.rs"]
mod material_text_field_counter;
#[path = "material_text_field_disabled_contrast.rs"]
mod material_text_field_disabled_contrast;
#[path = "material_text_field_error_indicator.rs"]
mod material_text_field_error_indicator;
#[path = "material_text_field_label_motion.rs"]
mod material_text_field_label_motion;
#[path = "material_text_field_placeholder.rs"]
mod material_text_field_placeholder;
#[path = "material_text_field_system_pair.rs"]
mod material_text_field_system_pair;
#[path = "material_time_baseline.rs"]
mod material_time_baseline;
#[path = "material_time_dial.rs"]
mod material_time_dial;
#[path = "material_time_input.rs"]
mod material_time_input;
#[path = "material_time_pickers_qualification.rs"]
mod material_time_pickers_qualification;
#[path = "material_time_scroll.rs"]
mod material_time_scroll;
#[path = "material_toolbar.rs"]
mod material_toolbar;
#[path = "material_tooltip.rs"]
mod material_tooltip;
#[path = "material_typography.rs"]
mod material_typography;
#[path = "material_typography_family_qualification.rs"]
mod material_typography_family_qualification;
#[path = "material_typography_spacing.rs"]
mod material_typography_spacing;
#[path = "material_vertical_centered_slider.rs"]
mod material_vertical_centered_slider;
#[path = "material_web_contrast.rs"]
mod material_web_contrast;
#[path = "material_web_contrast_png.rs"]
mod material_web_contrast_png;
#[path = "material_wide_navigation_badges.rs"]
mod material_wide_navigation_badges;

use anyhow::Result;
use serde_json::{json, Value};

use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::{check, check_eq, Env};

pub const STEPS: &[&str] = &[
    "M1", "M2", "M3", "M4", "M5", "M6", "M7", "M8", "M9", "M10", "M11", "M12", "M13", "M14", "M15",
    "M16", "M17", "M18", "M19", "M20", "M21", "M22", "M24", "M25", "M26", "M27", "M28", "M29",
    "M30", "M31", "M32", "M33", "M34", "M35", "M36", "M37", "M38", "M39", "M40", "M41", "M42",
    "M43", "M44", "M45", "M46", "M47", "M48", "M49", "M50", "M51", "M52", "M53", "M54", "M55",
    "M56", "M57", "M58", "M59", "M60", "M61", "M62", "M63", "M64", "M65", "M66", "M67", "M68",
    "M69", "M70", "M71", "M72", "M73", "M74", "M75", "M76", "M77", "M78", "M79", "M80", "M81",
    "M82", "M83", "M84", "M85", "M86", "M87", "M88", "M89", "M90", "M91", "M92", "M93", "M94",
    "M95", "M96", "M97", "M98", "M99", "M100", "M101", "M102", "M103", "M104", "M105", "M106",
    "M107", "M108", "M109", "M110", "M111", "M112", "M113", "M114", "M115", "M116", "M117", "M118",
    "M119", "M120", "M121", "M122", "M123", "M124", "M125", "M126", "M127", "M128", "M129", "M130",
    "M131", "M132", "M133", "M134", "M135", "M136", "M137", "M138", "M139", "M140", "M141", "M142",
    "M143", "M144", "M145", "M146", "M147", "M148", "M149", "M150", "M151", "M152", "M153", "M154",
    "M155", "M156", "M157", "M158", "M159", "M160", "M161", "M162", "M163", "M164", "M165", "M166",
    "M167", "M168", "M169", "M170", "M171", "M172", "M173", "M174", "M175", "M176", "M177", "M178",
    "M179", "M180", "M181", "M182", "M183", "M184", "M185", "M186", "M187", "M188", "M189", "M190",
    "M191", "M192", "M193", "M194", "M195", "M196", "M197", "M198", "M199", "M200", "M201", "M202",
    "M203", "M204", "M205", "M206", "M207", "M208", "M209", "M210", "M211", "M212", "M213", "M214",
    "M215", "M216", "M217", "M218", "M219", "M220", "M221", "M222", "M223", "M224", "M225", "M226",
    "M227", "M228", "M229", "M230", "M231", "M232", "M233", "M234", "M235", "M236", "M237", "M238",
    "M239", "M240", "M241", "M242", "M243", "M244", "M245", "M246", "M247", "M248", "M249", "M250",
    "M251", "M252", "M253", "M254", "M255", "M256", "M257", "M258", "M259", "M260", "M261", "M262",
    "M263", "M264", "M265", "M266", "M267", "M268", "M269", "M270", "M271", "M272", "M273", "M274",
    "M275", "M276", "M277", "M278", "M279", "M280", "M281", "M282", "M283", "M284", "M285", "M286",
    "M287", "M288", "M289", "M290", "M291", "M292", "M293", "M294", "M295", "M296", "M297", "M298",
    "M299", "M300", "M301", "M302", "M303", "M304", "M305", "M306", "M307", "M308", "M309", "M310",
    "M311", "M312", "M313", "M314", "M315", "M316", "M317", "M318", "M319", "M320", "M321", "M322",
    "M323", "M324", "M325", "M326", "M327", "M328", "M329", "M330", "M331", "M332", "M333", "M334",
    "M335", "M336", "M337", "M338", "M339", "M340", "M341", "M342", "M343", "M344", "M345", "M346",
    "M347", "M348", "M349", "M350", "M351", "M352", "M353", "M354", "M355", "M356", "M357", "M358",
    "M359", "M360", "M361", "M362", "M363", "M364", "M365", "M366", "M367", "M368", "M369", "M370",
    "M371", "M372", "M373", "M374", "M375", "M376", "M377", "M378", "M379", "M380", "M381", "M382",
    "M383", "M384", "M385", "M386", "M387", "M388", "M389", "M390", "M391", "M392", "M393", "M394",
    "M395", "M396", "M397", "M398", "M399", "M400", "M401", "M402", "M403", "M404", "M405", "M406",
    "M407", "M408", "M409", "M410", "M411", "M412", "M413", "M414", "M415", "M416", "M417", "M418",
    "M419", "M420", "M421", "M422", "M441", "M442", "M423", "M439", "M440", "M453", "M424", "M451",
    "M458", "M459", "M425", "M426", "M427", "M428", "M429", "M430", "M431", "M432", "M435", "M436",
    "M437", "M438", "M433", "M434", "M454", "M455", "M447", "M448", "M456", "M457", "M462", "M463",
    "M460", "M461", "M464", "M465", "M466", "M467", "M468", "M469", "M470", "M471", "M472", "M473",
    "M474", "M475", "M476", "M477", "M478", "M479", "M480", "M481", "M482", "M483", "M484", "M485",
    "M486", "M487", "M488", "M489", "M490", "M491", "M492", "M493", "M494", "M495", "M496", "M497",
    "M498", "M499", "M500", "M501", "M502", "M503", "M504", "M505", "M506", "M507", "M508", "M509",
    "M510", "M511", "M512", "M513", "M514", "M515", "M516", "M517", "M518", "M519", "M520", "M521",
    "M522", "M523", "M524", "M525", "M526", "M527",
];

const STATE: &str = "JSON.parse(window.gallery.inspect())";

async fn state(tab: &Tab) -> Result<Value> {
    tab.eval_json("window.gallery.inspect()").await
}

async fn until(tab: &Tab, condition: &str) -> Result<()> {
    tab.wait_for(&format!("(s => {condition})({STATE})")).await
}

struct Point {
    x: f64,
    y: f64,
    b: Vec<f64>,
    canvas: [f64; 4],
}

async fn point(tab: &Tab, id: &str) -> Result<Point> {
    tab.wait_for(&format!(
        "window.gallery.control_bounds({}).length === 4",
        js(id)
    ))
    .await?;
    let b = tab
        .eval_f64s(&format!("window.gallery.control_bounds({})", js(id)))
        .await?;
    let canvas = tab.canvas_box().await?;
    Ok(Point {
        x: canvas[0] + b[0] + b[2] / 2.0,
        y: canvas[1] + b[1] + b[3] / 2.0,
        b,
        canvas,
    })
}

async fn click(tab: &Tab, id: &str) -> Result<()> {
    let p = point(tab, id).await?;
    tab.click(p.x, p.y).await
}

async fn focus(tab: &Tab, id: &str, host: &str) -> Result<()> {
    tab.wait_for(&format!(
        "{STATE}.focused === {} && document.activeElement?.id === {}",
        js(id),
        js(host)
    ))
    .await
}

pub async fn run(env: &Env, chrome: &Chrome) -> Result<()> {
    let (_server, url) = env.serve("material-gallery")?;
    let tab = chrome.page(1100, 1100, 2.0).await?;
    tab.goto(&url).await?;
    let result = journey(env, chrome, &tab).await;
    if result.is_err() {
        step(
            "M23",
            "failure dump: state, active element, DOM export, screenshot",
        );
        let dump = tab
            .eval(
                "(() => ({state: JSON.parse(window.gallery.inspect()),
                  active: document.activeElement?.id,
                  dom: JSON.parse(window.gallery.export_dom())}))()",
            )
            .await
            .unwrap_or_else(|e| json!({"dump_error": e.to_string()}));
        let _ = env.write_json("material-failure.json", &dump);
        let _ = tab.screenshot(&env.artifact("material-failure.png")).await;
    }
    result?;
    material_snackbar::run(env, chrome, &url).await?;
    material_badge::run(env, chrome, &url).await?;
    material_drawer::run(env, chrome, &url).await?;
    material_progress::run(env, chrome, &url).await?;
    material_side_sheet::run(env, chrome, &url).await?;
    material_bottom_sheet::run(env, chrome, &url).await?;
    material_app_bar::run(env, chrome, &url).await?;
    material_toolbar::run(env, chrome, &url).await?;
    material_tooltip::run(env, chrome, &url).await?;
    material_carousel::run(env, chrome, &url).await?;
    material_card::run(env, chrome, &url).await?;
    material_button_group::run(env, chrome, &url).await?;
    material_split_button::run(env, chrome, &url).await?;
    material_extended_fab::run(env, chrome, &url).await?;
    material_fab::run(env, chrome, &url).await?;
    material_fab_menu::run(env, chrome, &url).await?;
    material_date_picker::run(env, chrome, &url).await?;
    material_docked_date_picker::run(env, chrome, &url).await?;
    material_date_range_picker::run(env, chrome, &url).await?;
    material_date_picker_gestures::run(env, chrome, &url).await?;
    material_time_input::run(env, chrome, &url).await?;
    material_time_dial::run(env, chrome, &url).await?;
    material_time_dial::motion::run(env, chrome, &url).await?;
    material_time_scroll::run(env, chrome, &url).await?;
    material_time_baseline::run(env, chrome, &url).await?;
    material_lists::run(env, chrome, &url).await?;
    material_lists_multi::run(env, chrome, &url).await?;
    material_list_actions::run(env, chrome, &url).await?;
    material_list_expansion::run(env, chrome, &url).await?;
    material_list_reorder::run(env, chrome, &url).await?;
    material_list_media::run(env, chrome, &url).await?;
    material_list_corners::run(env, chrome, &url).await?;
    material_list_ripple::run(env, chrome, &url).await?;
    material_loading::run(env, chrome, &url).await?;
    material_scroll_fields::run(env, chrome, &url).await?;
    material_scroll_choice_fields::run(env, chrome, &url).await?;
    material_scroll_loop_fields::run(env, chrome, &url).await?;
    material_scroll_pair_fields::run(env, chrome, &url).await?;
    material_scroll_popup_fields::run(env, chrome, &url).await?;
    material_scroll_modal_fields::run(env, chrome, &url).await?;
    material_web_contrast::run(env, chrome, &url).await?;
    material_search_overlay::run(env, chrome, &url).await?;
    material_dialog::run(env, chrome, &url).await?;
    material_divider::run(env, chrome, &url).await?;
    material_command_menu::run(env, chrome, &url).await?;
    material_flexible_navigation_bar::run(env, chrome, &url).await?;
    material_switch::run(env, chrome, &url).await?;
    material_checkbox::run(env, chrome, &url).await?;
    material_radio::run(env, chrome, &url).await?;
    material_tabs::run(env, chrome, &url).await?;
    material_chips::run(env, chrome, &url).await?;
    material_icon_buttons::run(env, chrome, &url).await?;
    material_standard_slider::run(env, chrome, &url).await?;
    material_slider_forms::run(env, chrome, &url).await?;
    material_range_slider::run(env, chrome, &url).await?;
    material_vertical_centered_slider::run(env, chrome, &url).await?;
    material_slider_inset::run(env, chrome, &url).await?;
    material_buttons::run(env, chrome, &url).await?;
    material_segmented::run(env, chrome, &url).await?;
    material_outlined_text_field::run(env, chrome, &url).await?;
    material_filled_text_field::run(env, chrome, &url).await?;
    material_text_field_adornments::run(env, chrome, &url).await?;
    material_text_field_counter::run(env, chrome, &url).await?;
    material_multiline_text_field::run(env, chrome, &url).await?;
    material_text_field_label_motion::run(env, chrome, &url).await?;
    material_text_field_placeholder::run(env, chrome, &url).await?;
    material_text_field_boundary_motion::run(env, chrome, &url).await?;
    material_text_field_disabled_contrast::run(env, chrome, &url).await?;
    material_text_field_system_pair::run(env, chrome, &url).await?;
    material_horizontal_navigation_bar::run(env, chrome, &url).await?;
    material_adaptive_navigation_scaffold::run(env, chrome, &url).await?;
    material_command_menu::run_vertical(env, chrome, &url).await?;
    material_choice_menu::run(env, chrome, &url).await?;
    material_command_menu_submenus::run(env, chrome, &url).await?;
    material_choice_menu_forced::run(env, chrome, &url).await?;
    material_divider_composition::run(env, chrome, &url).await?;
    material_typography::run(env, chrome, &url).await?;
    material_flexible_navigation_badges::run(env, chrome, &url).await?;
    material_wide_navigation_badges::run(env, chrome, &url).await?;
    material_adaptive_navigation_badges::run(env, chrome, &url).await?;
    material_radio::run_forced_colors(env, chrome, &url).await?;
    material_snackbar::run_motion(env, chrome, &url).await?;
    material_checkbox::run_forced_colors(env, chrome, &url).await?;
    material_checkbox::run_error_variants(env, chrome, &url).await?;
    material_switch::run_forced_colors(env, chrome, &url).await?;
    material_switch::run_thumb_drag(env, chrome, &url).await?;
    material_tooltip::run_motion(env, chrome, &url).await?;
    material_tabs::run_badges(env, chrome, &url).await?;
    material_badge_motion::run(env, chrome, &url).await?;
    material_tabs::run_page_swipe(env, chrome, &url).await?;
    material_badge::run_short_labels(env, chrome, &url).await?;
    material_tabs::run_system_colors(env, chrome, &url).await?;
    material_carousel::run_hero_controls(env, chrome, &url).await?;
    material_tabs::run_icon_only(env, chrome, &url).await?;
    material_badge::run_app_bar_badges(env, chrome, &url).await?;
    material_tabs::run_label_fitting(env, chrome, &url).await?;
    material_snackbar::run_keyboard_feedback(env, chrome, &url).await?;
    material_tabs::run_divider(env, chrome, &url).await?;
    material_tabs::run_increased_contrast(env, chrome, &url).await?;
    material_typography_spacing::run(env, chrome, &url).await?;
    material_card::run_ripple(env, chrome, &url).await?;
    material_card::run_artwork(env, chrome, &url).await?;
    material_card::run_ripple_compact(env, chrome, &url).await?;
    material_extended_fab::run_ripple(env, chrome, &url).await?;
    material_extended_fab::run_exact_visibility(env, chrome, &url).await?;
    material_extended_fab::run_forced_colors(env, chrome, &url).await?;
    material_progress::run_custom_colors(env, chrome, &url).await?;
    material_progress::run_circular_colors(env, chrome, &url).await?;
    material_progress::run_thickness(env, chrome, &url).await?;
    material_carousel::run_emphasized(env, chrome, &url).await?;
    material_carousel::run_pagination(env, chrome, &url).await?;
    material_carousel::run_artwork(env, chrome, &url).await?;
    material_baseline_fab::run(env, chrome, &url).await?;
    material_fab_contrast::run(env, chrome, &url).await?;
    material_bottom_sheet::run_emphasized(env, chrome, &url).await?;
    material_bottom_sheet::run_nested(env, chrome, &url).await?;
    material_bottom_sheet::run_desktop(env, chrome, &url).await?;
    material_tooltip::run_persistence(env, chrome, &url).await?;
    material_icon_buttons::run_forced(env, chrome, &url).await?;
    material_loading::run_determinate(env, chrome, &url).await?;
    material_loading::run_pull_refresh(env, chrome, &url).await?;
    material_chips::run_forced(env, chrome, &url).await?;
    material_chip_reorder::run(env, chrome, &url).await?;
    material_dialog_contrast::run(env, chrome, &url).await?;
    material_menus_expressive::run(env, chrome, &url).await?;
    material_menus_system_colors::run(env, chrome, &url).await?;
    material_search_overlay_qualification::run(env, chrome, &url).await?;
    material_app_bar::run_search_motion(env, chrome, &url).await?;
    material_app_bar_touch::run(env, chrome, &url).await?;
    material_app_bar::run_title_variants(env, chrome, &url).await?;
    material_list_system_colors::run(env, chrome, &url).await?;
    material_list_extension_ripple::run(env, chrome, &url).await?;
    material_toolbar::run_touch_motion(env, chrome, &url).await?;
    material_slider_system_colors::run(env, chrome, &url).await?;
    material_scroll_fields::run_selection_motion(env, chrome, &url).await?;
    material_scroll_loop_fields::run_selection_motion(env, chrome, &url).await?;
    material_text_field_error_indicator::run(env, chrome, &url).await?;
    material_button_group_system_colors::run(env, chrome, &url).await?;
    material_buttons_qualification::run(env, chrome, &url).await?;
    material_fab_menu_system_colors::run(env, chrome, &url).await?;
    material_segmented_system_colors::run(env, chrome, &url).await?;
    material_split_button_qualification::run(env, chrome, &url).await?;
    material_date_pickers_qualification::run(env, chrome, &url).await?;
    material_time_pickers_qualification::run(env, chrome, &url).await?;
    material_navigation_bar_qualification::run(env, chrome, &url).await?;
    material_navigation_drawer_qualification::run(env, chrome, &url).await?;
    material_navigation_rail_qualification::run(env, chrome, &url).await?;
    material_adaptive_window_classes_qualification::run(env, chrome, &url).await?;
    material_motion_springs_qualification::run(env, chrome, &url).await?;
    material_elevation_foundation_qualification::run(env, chrome, &url).await?;
    material_typography_family_qualification::run(env, chrome, &url).await?;
    material_shape_clip_qualification::run(env, chrome, &url).await?;
    material_interaction_foundation_qualification::run(env, chrome, &url).await?;
    Ok(())
}

async fn journey(env: &Env, chrome: &Chrome, tab: &Tab) -> Result<()> {
    step("M1", "Ready");
    crate::smoke::ready(tab, "gallery").await?;

    step("M2", "radio arrows");
    click(tab, "radio-0").await?;
    tab.press("ArrowDown").await?;
    until(tab, "s.radio === 1").await?;
    tab.press("ArrowDown").await?;
    until(tab, "s.radio === 0").await?;

    step("M3", "segment manual focus, Space selects");
    click(tab, "segment-0").await?;
    tab.press("ArrowRight").await?;
    until(tab, "s.focused === 'segment-1'").await?;
    check_eq!(
        state(tab).await?["segment"],
        json!(0),
        "manual group focus does not select"
    );
    tab.press("Space").await?;
    until(tab, "s.segment === 1").await?;

    step("M4", "check and switch");
    click(tab, "check").await?;
    until(tab, "s.check === 'Checked'").await?;
    click(tab, "enabled").await?;
    until(tab, "s.enabled").await?;

    step("M5", "slider pointer and keys");
    let volume = point(tab, "volume").await?;
    tab.click(
        volume.canvas[0] + volume.b[0] + 12.0 + 0.85 * (volume.b[2] - 24.0),
        volume.y,
    )
    .await?;
    until(tab, "s.volume === 85").await?;
    tab.press("ArrowLeft").await?;
    until(tab, "s.volume === 80").await?;
    tab.press("Home").await?;
    until(tab, "s.volume === 0").await?;
    tab.press("End").await?;
    until(tab, "s.volume === 100").await?;

    step("M6", "light screenshot, theme → dark, dark screenshot");
    tab.screenshot(&env.artifact("material-selection-light.png"))
        .await?;
    click(tab, "theme").await?;
    until(tab, "s.dark").await?;
    tab.screenshot(&env.artifact("material-selection-dark.png"))
        .await?;

    step("M7", "section 1");
    click(tab, "section-1").await?;
    until(tab, "s.section === 1").await?;

    step("M8", "button updates on release");
    let filled = point(tab, "filled").await?;
    tab.mouse_move(filled.x, filled.y).await?;
    tab.mouse_down().await?;
    check_eq!(
        state(tab).await?["clicks"],
        json!(0),
        "press updates on release"
    );
    tab.mouse_up().await?;
    until(tab, "s.clicks === 1").await?;

    step("M9", "disabled action does nothing");
    click(tab, "disabled-action").await?;
    check_eq!(
        state(tab).await?["clicks"],
        json!(1),
        "disabled action clicks"
    );

    step("M10", "filter chip on; input chip removed; screenshot");
    click(tab, "filter").await?;
    until(tab, "s.filter").await?;
    click(tab, "input-chip-remove").await?;
    until(tab, "!s.input_chip").await?;
    tab.screenshot(&env.artifact("material-actions.png"))
        .await?;

    step("M11", "section 2, open dialog, textarea focused");
    click(tab, "section-2").await?;
    until(tab, "s.section === 2").await?;
    click(tab, "open-dialog").await?;
    until(tab, "s.dialog").await?;
    tab.wait_for("document.activeElement?.id === 'surface-text-input'")
        .await?;

    step("M12", "insert draft; saved name unchanged");
    tab.shortcut("A").await?;
    tab.insert_text("中文框架").await?;
    until(tab, "s.draft === '中文框架'").await?;
    check_eq!(
        state(tab).await?["name"],
        json!("Surface"),
        "dialog draft stays separate"
    );

    step("M13", "Escape closes dialog and restores focus");
    tab.press("Escape").await?;
    until(tab, "!s.dialog && s.focused === 'open-dialog'").await?;
    check_eq!(
        state(tab).await?["name"],
        json!("Surface"),
        "name after Escape"
    );

    step("M14", "outside click dismisses without activating the tab");
    click(tab, "open-dialog").await?;
    until(tab, "s.dialog").await?;
    point(tab, "rename-dialog").await?;
    click(tab, "section-1").await?;
    until(tab, "!s.dialog").await?;
    check_eq!(
        state(tab).await?["section"],
        json!(2),
        "outside dismiss must not activate a background tab"
    );

    step("M15", "Tab through dialog with DOM host checks");
    click(tab, "open-dialog").await?;
    tab.wait_for("document.activeElement?.id === 'surface-text-input'")
        .await?;
    tab.shortcut("A").await?;
    tab.insert_text("中文框架").await?;
    until(tab, "s.draft === '中文框架'").await?;
    tab.press("Tab").await?;
    until(tab, "s.focused === 'dialog-cancel'").await?;
    tab.wait_for("document.activeElement?.id === 'surface'")
        .await?;
    tab.press("Tab").await?;
    until(tab, "s.focused === 'dialog-save'").await?;
    tab.press("Tab").await?;
    until(tab, "s.focused === 'dialog-name'").await?;
    tab.wait_for("document.activeElement?.id === 'surface-text-input'")
        .await?;

    step("M16", "three Tab / Shift+Tab cycles");
    for _ in 0..3 {
        for (key, id, host) in [
            ("Tab", "dialog-cancel", "surface"),
            ("Tab", "dialog-save", "surface"),
            ("Tab", "dialog-name", "surface-text-input"),
            ("Shift+Tab", "dialog-save", "surface"),
            ("Shift+Tab", "dialog-cancel", "surface"),
            ("Shift+Tab", "dialog-name", "surface-text-input"),
        ] {
            tab.press(key).await?;
            focus(tab, id, host).await?;
        }
    }

    step("M17", "dialog screenshot and DOM export");
    tab.screenshot(&env.artifact("material-dialog.png")).await?;
    let export = tab.eval_json("window.gallery.export_dom()").await?;
    check_eq!(
        export["text_inputs"]["dialog-name"]["value"],
        json!("中文框架"),
        "dialog draft value"
    );
    check_eq!(
        export["interaction"]["focused"],
        json!("dialog-name"),
        "focused"
    );
    check!(
        export["dom"]["nodes"].as_array().is_some_and(|n| n
            .iter()
            .any(|n| n["role"] == "Dialog" && n["stable_id"] == "rename-dialog")),
        "no Dialog node rename-dialog"
    );
    check_eq!(
        export["layout"]["nodes"].as_array().map(Vec::len),
        export["dom"]["nodes"].as_array().map(Vec::len),
        "layout count equals node count"
    );
    env.write_json("material-dom-export.json", &export)?;

    step("M18", "save the dialog");
    click(tab, "dialog-save").await?;
    until(tab, "s.name === '中文框架' && !s.dialog").await?;

    step("M19", "menu focus, arrows and Escape");
    click(tab, "open-menu").await?;
    until(tab, "s.focused === 'menu-rename'").await?;
    tab.press("ArrowDown").await?;
    until(tab, "s.focused === 'menu-close'").await?;
    tab.press("Escape").await?;
    until(tab, "!s.menu && s.focused === 'open-menu'").await?;

    step("M20", "480×760 dialog fits; mobile screenshot");
    material_time_input::resize(tab, 480, 716).await?;
    click(tab, "open-dialog").await?;
    until(tab, "s.dialog").await?;
    let dialog = point(tab, "rename-dialog").await?;
    check!(
        dialog.b[0] >= 0.0 && dialog.b[0] + dialog.b[2] <= 480.0,
        "dialog does not fit 480 px: {:?}",
        dialog.b
    );
    tab.screenshot(&env.artifact("material-dialog-mobile.png"))
        .await?;

    step("M21", "canvas corner click dismisses; section stays 2");
    let canvas = tab.canvas_box().await?;
    tab.click(canvas[0] + 1.0, canvas[1] + 1.0).await?;
    until(tab, "!s.dialog").await?;
    check_eq!(
        state(tab).await?["section"],
        json!(2),
        "outside dismiss must not activate the background tab"
    );

    step("M22", "no page errors; evidence JSON");
    let errors = tab.errors();
    check!(errors.is_empty(), "page errors:\n{}", errors.join("\n"));
    let evidence = json!({"browser": chrome.version, "driver": "jet-bridge CDP", "state": state(tab).await?, "errors": errors});
    env.write_json("browser-material.json", &evidence)?;
    println!("  evidence: {}", evidence["state"]);
    material_rail::journey(env, tab).await
}

#[cfg(test)]
mod tests {
    #[test]
    fn card_browser_steps_are_unique_and_keep_the_tabs_identifier() {
        for (index, step) in super::STEPS.iter().enumerate() {
            assert!(
                !super::STEPS[..index].contains(step),
                "duplicate material step {step}"
            );
        }
        assert_eq!(super::material_tabs::INCREASED_CONTRAST_STEPS, ["M422"]);
        assert_eq!(super::material_typography_spacing::STEPS, ["M441", "M442"]);
        assert_eq!(super::material_card::RIPPLE_STEPS, ["M423", "M453"]);
        assert_eq!(super::material_card::ARTWORK_STEPS, ["M439", "M440"]);
        for step in [
            "M422", "M423", "M424", "M439", "M440", "M441", "M442", "M451", "M453",
        ] {
            assert_eq!(
                super::STEPS
                    .iter()
                    .filter(|registered| **registered == step)
                    .count(),
                1,
                "material step {step} must be registered once"
            );
        }
        assert!(super::STEPS
            .windows(4)
            .any(|steps| steps == ["M423", "M439", "M440", "M453"]));
        assert!(super::STEPS
            .windows(2)
            .any(|steps| steps == ["M424", "M451"]));
    }

    #[test]
    fn text_field_counter_steps_are_required_by_the_material_case() {
        let counter = super::material_text_field_counter::STEPS;
        assert!(super::STEPS
            .windows(counter.len())
            .any(|steps| steps == counter));
    }

    #[test]
    fn multiline_text_field_steps_are_required_by_the_material_case() {
        let multiline = super::material_multiline_text_field::STEPS;
        assert!(super::STEPS
            .windows(multiline.len())
            .any(|steps| steps == multiline));
    }

    #[test]
    fn text_field_label_motion_steps_are_required_by_the_material_case() {
        let label = super::material_text_field_label_motion::STEPS;
        let placeholder = super::material_text_field_placeholder::STEPS;
        assert!(super::STEPS
            .windows(label.len() + placeholder.len())
            .any(|scope| { scope[..label.len()] == label && scope[label.len()..] == placeholder }));
        let boundary = super::material_text_field_boundary_motion::STEPS;
        let disabled_contrast = super::material_text_field_disabled_contrast::STEPS;
        let system_field_pair = super::material_text_field_system_pair::STEPS;
        let horizontal_bar = super::material_horizontal_navigation_bar::STEPS;
        let adaptive_navigation = super::material_adaptive_navigation_scaffold::STEPS;
        let vertical_menu = super::material_command_menu::VERTICAL_STEPS;
        let choice_menu = super::material_choice_menu::STEPS;
        let submenu_menu = super::material_command_menu_submenus::STEPS;
        let forced_choice_menu = super::material_choice_menu_forced::STEPS;
        let required = [
            placeholder.as_slice(),
            boundary.as_slice(),
            disabled_contrast.as_slice(),
            system_field_pair.as_slice(),
            horizontal_bar.as_slice(),
            adaptive_navigation.as_slice(),
            vertical_menu.as_slice(),
            choice_menu.as_slice(),
            submenu_menu.as_slice(),
            forced_choice_menu.as_slice(),
            super::material_divider_composition::STEPS.as_slice(),
            super::material_typography::STEPS.as_slice(),
            super::material_flexible_navigation_badges::STEPS.as_slice(),
            super::material_wide_navigation_badges::STEPS.as_slice(),
            super::material_adaptive_navigation_badges::STEPS.as_slice(),
            super::material_radio::CONTRAST_STEPS.as_slice(),
            super::material_snackbar::MOTION_STEPS.as_slice(),
            super::material_checkbox::CONTRAST_STEPS.as_slice(),
            super::material_checkbox::ERROR_VARIANT_STEPS.as_slice(),
            super::material_switch::CONTRAST_STEPS.as_slice(),
            super::material_switch::DRAG_STEPS.as_slice(),
            super::material_tooltip::MOTION_STEPS.as_slice(),
            super::material_tabs::BADGE_STEPS.as_slice(),
            super::material_badge_motion::STEPS.as_slice(),
            super::material_tabs::SWIPE_STEPS.as_slice(),
            super::material_badge::SHORT_LABEL_STEPS.as_slice(),
            super::material_tabs::SYSTEM_COLOR_STEPS.as_slice(),
            super::material_carousel::HERO_CONTROL_STEPS.as_slice(),
            super::material_tabs::ICON_ONLY_STEPS.as_slice(),
            super::material_badge::APP_BAR_BADGE_STEPS.as_slice(),
            super::material_tabs::LABEL_FITTING_STEPS.as_slice(),
            super::material_snackbar::KEYBOARD_STEPS.as_slice(),
            super::material_tabs::DIVIDER_STEPS.as_slice(),
            super::material_tabs::INCREASED_CONTRAST_STEPS.as_slice(),
            super::material_typography_spacing::STEPS.as_slice(),
            ["M423", "M439", "M440", "M453"].as_slice(),
            super::material_extended_fab::RIPPLE_STEPS.as_slice(),
            super::material_extended_fab::MOTION_STEPS.as_slice(),
            super::material_extended_fab::FORCED_STEPS.as_slice(),
            super::material_progress::CUSTOM_COLOR_STEPS.as_slice(),
            super::material_progress::CIRCULAR_COLOR_STEPS.as_slice(),
            super::material_progress::THICKNESS_STEPS.as_slice(),
            super::material_carousel::EMPHASIZED_STEPS.as_slice(),
            super::material_carousel::PAGINATION_STEPS.as_slice(),
            super::material_carousel::ARTWORK_STEPS.as_slice(),
            super::material_baseline_fab::STEPS.as_slice(),
            super::material_fab_contrast::STEPS.as_slice(),
            super::material_bottom_sheet::EMPHASIZED_STEPS.as_slice(),
            super::material_bottom_sheet::NESTED_STEPS.as_slice(),
            super::material_bottom_sheet::DESKTOP_STEPS.as_slice(),
            super::material_tooltip::PERSISTENCE_STEPS.as_slice(),
            super::material_icon_buttons::FORCED_STEPS.as_slice(),
            ["M465", "M466", "M467", "M468", "M469"].as_slice(),
            super::material_menus_expressive::STEPS.as_slice(),
            super::material_menus_system_colors::STEPS.as_slice(),
            super::material_search_overlay_qualification::STEPS.as_slice(),
            ["M473", "M474", "M475"].as_slice(),
            ["M476", "M477"].as_slice(),
            ["M478", "M479"].as_slice(),
            ["M480"].as_slice(),
            super::material_slider_system_colors::STEPS.as_slice(),
            ["M483", "M484", "M485", "M486", "M487"].as_slice(),
            super::material_button_group_system_colors::STEPS.as_slice(),
            super::material_buttons_qualification::STEPS.as_slice(),
            super::material_fab_menu_system_colors::STEPS.as_slice(),
            super::material_segmented_system_colors::STEPS.as_slice(),
            super::material_split_button_qualification::STEPS.as_slice(),
            super::material_date_pickers_qualification::STEPS.as_slice(),
            super::material_time_pickers_qualification::STEPS.as_slice(),
            super::material_navigation_bar_qualification::STEPS.as_slice(),
            super::material_navigation_drawer_qualification::STEPS.as_slice(),
            super::material_navigation_rail_qualification::STEPS.as_slice(),
            super::material_adaptive_window_classes_qualification::STEPS.as_slice(),
            super::material_motion_springs_qualification::STEPS.as_slice(),
            super::material_elevation_foundation_qualification::STEPS.as_slice(),
            super::material_typography_family_qualification::STEPS.as_slice(),
            super::material_shape_clip_qualification::STEPS.as_slice(),
            super::material_interaction_foundation_qualification::STEPS.as_slice(),
        ]
        .concat();
        assert!(super::STEPS.ends_with(&required));
    }

    #[test]
    fn text_field_adornment_steps_are_required_by_the_material_case() {
        let adornments = super::material_text_field_adornments::STEPS;
        assert!(super::STEPS
            .windows(adornments.len())
            .any(|steps| steps == adornments));
    }

    #[test]
    fn text_field_error_indicator_steps_are_required_by_the_material_case() {
        let indicator = super::material_text_field_error_indicator::STEPS;
        assert!(super::STEPS
            .windows(indicator.len())
            .any(|steps| steps == indicator));
    }

    #[test]
    fn filled_text_field_steps_are_required_by_the_material_case() {
        let filled = super::material_filled_text_field::STEPS;
        assert!(super::STEPS
            .windows(filled.len())
            .any(|steps| steps == filled));
    }

    #[test]
    fn outlined_text_field_steps_are_required_by_the_material_case() {
        let outlined = super::material_outlined_text_field::STEPS;
        assert!(super::STEPS
            .windows(outlined.len())
            .any(|steps| steps == outlined));
    }

    #[test]
    fn segmented_steps_are_required_by_the_material_case() {
        let segmented = super::material_segmented::STEPS;
        assert!(super::STEPS
            .windows(segmented.len())
            .any(|steps| steps == segmented));
    }

    #[test]
    fn common_button_steps_are_required_by_the_material_case() {
        let buttons = super::material_buttons::STEPS;
        assert!(super::STEPS
            .windows(buttons.len())
            .any(|steps| steps == buttons));
    }

    #[test]
    fn button_qualification_steps_are_required_by_the_material_case() {
        let buttons = super::material_buttons_qualification::STEPS;
        assert!(super::STEPS
            .windows(buttons.len())
            .any(|steps| steps == buttons));
    }

    #[test]
    fn inset_slider_steps_are_required_by_the_material_case() {
        let inset = super::material_slider_inset::STEPS;
        assert!(super::STEPS
            .windows(inset.len())
            .any(|steps| steps == inset));
    }

    #[test]
    fn vertical_centered_steps_are_required_by_the_material_case() {
        let centered = super::material_vertical_centered_slider::STEPS;
        assert!(super::STEPS
            .windows(centered.len())
            .any(|steps| steps == centered));
    }

    #[test]
    fn range_slider_steps_are_required_by_the_material_case() {
        let range = super::material_range_slider::STEPS;
        assert!(super::STEPS
            .windows(range.len())
            .any(|steps| steps == range));
    }

    #[test]
    fn failure_dump_step_is_not_required() {
        // M23 only runs on failure, so a passing run must not require it.
        assert!(!super::STEPS.contains(&"M23"));
    }
}

//! Project a rendered Surface node without adding browser-native actions.

use super::image::ImageText;
use surface::{ChoiceRole, GridRole, Node, Role};
use surface_app::AccessibilityNode;
use wasm_bindgen::JsValue;
use web_sys::{Document, Element};

/// Build the element of one node. The second value is the image description
/// of a container. The caller adds it to the element's description.
pub(super) fn element<'a>(
    document: &Document,
    source: &AccessibilityNode<'a>,
    modal: bool,
    leaf: bool,
    slider_limits: Option<(f64, f64)>,
) -> Result<(Element, Option<&'a str>), JsValue> {
    let node = source.node;
    let role = if modal && node.is_alert_dialog() {
        Some("alertdialog")
    } else {
        aria_role(node)
    };
    let image = ImageText::of(node, role, leaf);
    let role = ImageText::role(image, role);
    let element = document.create_element(if matches!(node.role(), Role::Text | Role::Label) {
        "span"
    } else {
        "div"
    })?;
    if let Some(role) = role {
        element.set_attribute("role", role)?;
    }
    if role == Some("toolbar") {
        let orientation = if node.toolbar_is_vertical() == Some(true) {
            "vertical"
        } else {
            "horizontal"
        };
        element.set_attribute("aria-orientation", orientation)?;
    }
    if role == Some("slider") && node.is_vertical_slider() {
        element.set_attribute("aria-orientation", "vertical")?;
    }
    if modal && matches!(role, Some("dialog" | "alertdialog")) {
        element.set_attribute("aria-modal", "true")?;
    }
    if node.role() == Role::Heading {
        // MicroDOM does not distinguish heading levels.
        element.set_attribute("aria-level", "2")?;
    }

    let label = ImageText::label(image)
        .or(node.combobox_label())
        .unwrap_or(node.name());
    let reads_content = matches!(
        node.role(),
        Role::Text | Role::Heading | Role::Status | Role::Tooltip | Role::Label
    );
    if reads_content {
        let text = node.text_value().or_else(|| leaf.then_some(label));
        element.set_text_content(text);
    } else if role.is_some() && !label.trim().is_empty() {
        element.set_attribute("aria-label", label)?;
    }
    if node.is_disabled() {
        element.set_attribute("aria-disabled", "true")?;
    }
    if node.is_invalid() {
        element.set_attribute("aria-invalid", "true")?;
    }
    if let Some(expanded) = node.expanded_state() {
        set_bool(&element, "aria-expanded", expanded)?;
    }
    if role == Some("combobox") {
        element.set_attribute("aria-haspopup", "listbox")?;
        // The content of a select-only combobox is its value.
        element.set_text_content(node.combobox_value());
    } else if node.has_menu_popup() {
        element.set_attribute("aria-haspopup", "menu")?;
    }
    let current_page = node.is_current_page();
    if node.is_current_date() {
        element.set_attribute("aria-current", "date")?;
    } else if role != Some("gridcell") && current_page == Some(true) {
        element.set_attribute("aria-current", "page")?;
    }

    match role {
        Some("checkbox" | "menuitemcheckbox") => {
            let checked = if node.is_mixed() {
                "mixed"
            } else {
                bool_value(node.is_checked().unwrap_or(false))
            };
            element.set_attribute("aria-checked", checked)?;
        }
        Some("radio" | "switch" | "menuitemradio") => {
            let checked = node.is_checked().or(node.is_selected()).unwrap_or(false);
            set_bool(&element, "aria-checked", checked)?;
        }
        Some("listbox") if node.uses_web_multiselect_listbox_semantics() => {
            element.set_attribute("aria-multiselectable", "true")?;
        }
        Some("option") => {
            set_bool(
                &element,
                "aria-selected",
                node.is_checked().or(node.is_selected()).unwrap_or(false),
            )?;
        }
        Some("button") => {
            let pressed = match current_page {
                Some(_) => node.is_checked(),
                None => node.is_checked().or(node.is_selected()),
            };
            if let Some(pressed) = pressed {
                set_bool(&element, "aria-pressed", pressed)?;
            }
        }
        Some("tab") => {
            set_bool(
                &element,
                "aria-selected",
                node.is_selected().unwrap_or(false),
            )?;
        }
        Some("grid") if node.is_grid_multiselectable() => {
            element.set_attribute("aria-multiselectable", "true")?;
        }
        Some("gridcell") => {
            if let Some(selected) = node.is_selected() {
                set_bool(&element, "aria-selected", selected)?;
            }
        }
        Some("spinbutton") => {
            if let Some(range) = node.accessibility_adjustable() {
                element.set_attribute("aria-valuemin", &range.min.to_string())?;
                element.set_attribute("aria-valuemax", &range.max.to_string())?;
                if let Some(value) = range.value {
                    element.set_attribute("aria-valuenow", &value.to_string())?;
                }
                if let Some(text) = range
                    .value_text
                    .as_deref()
                    .filter(|text| !text.trim().is_empty())
                {
                    element.set_attribute("aria-valuetext", text)?;
                    if range.value.is_none() {
                        // Chrome exposes a default numeric zero and can drop
                        // value text when the authored current value is absent.
                        element.set_attribute("aria-description", text)?;
                    }
                }
            }
        }
        Some("slider" | "progressbar") => {
            if let Some(range) = node.range_value().filter(|range| range.is_valid()) {
                let (min, max) = if role == Some("slider") {
                    slider_limits.unwrap_or((range.min, range.max))
                } else {
                    (range.min, range.max)
                };
                element.set_attribute("aria-valuemin", &min.to_string())?;
                element.set_attribute("aria-valuemax", &max.to_string())?;
                element.set_attribute("aria-valuenow", &range.value.to_string())?;
                if let Some(text) = node.slider_value_text() {
                    element.set_attribute("aria-valuetext", text)?;
                }
            }
        }
        Some("textbox") => {
            if let Some(options) = source.text_options {
                set_bool(&element, "aria-multiline", options.multiline)?;
                set_bool(&element, "aria-readonly", options.read_only)?;
            }
            if let Some(value) = node.text_value().filter(|_| leaf) {
                // Preserve the committed value without a separate readable
                // child in the browser accessibility tree.
                element.set_attribute("style", "white-space:pre")?;
                let text = document.create_element("span")?;
                text.set_attribute("aria-hidden", "true")?;
                text.set_text_content(Some(value));
                element.append_child(&text)?;
            }
        }
        _ => {}
    }
    Ok((element, ImageText::description(image)))
}

fn aria_role(node: &Node) -> Option<&'static str> {
    if let Some(role) = node.accessibility_grid_role() {
        return Some(match role {
            GridRole::Grid => "grid",
            GridRole::Row => "row",
            GridRole::ColumnHeader => "columnheader",
            GridRole::GridCell => "gridcell",
        });
    }
    if node.accessibility_adjustable().is_some() {
        return Some("spinbutton");
    }
    if let Some(role) = node.accessibility_choice_role() {
        return Some(match role {
            ChoiceRole::ComboBox => "combobox",
            ChoiceRole::ListBox => "listbox",
            ChoiceRole::Option => "option",
        });
    }
    Some(match node.role() {
        Role::Group if node.uses_web_multiselect_listbox_semantics() => "listbox",
        Role::Group if node.toolbar_is_vertical().is_some() => "toolbar",
        Role::Group if node.name().trim().is_empty() && !node.is_focusable() => return None,
        Role::Group | Role::Window => "group",
        Role::Heading => "heading",
        Role::Text => return None,
        Role::Button => "button",
        Role::Checkbox if node.uses_web_multiselect_listbox_semantics() => "option",
        Role::Checkbox => "checkbox",
        Role::TextInput => "textbox",
        Role::Navigation => "navigation",
        Role::Radio if node.uses_web_listbox_semantics() => "option",
        Role::Radio => "radio",
        Role::RadioGroup if node.uses_web_listbox_semantics() => "listbox",
        Role::RadioGroup => "radiogroup",
        Role::Switch => "switch",
        Role::Slider => "slider",
        Role::Tab => "tab",
        Role::TabList => "tablist",
        Role::Menu => "menu",
        Role::MenuItem if node.menu_radio_checked_state().is_some() => "menuitemradio",
        Role::MenuItem if node.is_checked().is_some() => "menuitemcheckbox",
        Role::MenuItem => "menuitem",
        Role::Dialog => "dialog",
        Role::Progress => "progressbar",
        Role::Status => "status",
        Role::Separator => "separator",
        Role::Tooltip => "tooltip",
        Role::List => "list",
        Role::ListItem => "listitem",
        Role::Table => "table",
        Role::Row => "row",
        Role::Cell => "cell",
        Role::ColumnHeader => "columnheader",
        Role::Label => return None,
        Role::Main => "main",
    })
}

fn bool_value(value: bool) -> &'static str {
    if value {
        "true"
    } else {
        "false"
    }
}

fn set_bool(element: &Element, attribute: &str, value: bool) -> Result<(), JsValue> {
    element.set_attribute(attribute, bool_value(value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_radio_role_requires_explicit_opt_in_and_keeps_unchecked_items() {
        let command = Node::new(Role::MenuItem, "Paper");
        assert_eq!(aria_role(&command), Some("menuitem"));
        assert_eq!(aria_role(&command.clone().selected(true)), Some("menuitem"));
        for checked in [false, true] {
            assert_eq!(
                aria_role(&command.clone().checked(checked)),
                Some("menuitemcheckbox")
            );
            assert_eq!(
                aria_role(&command.clone().menu_radio_checked(checked)),
                Some("menuitemradio")
            );
        }
    }
}

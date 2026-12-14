use std::collections::{HashMap, HashSet};

use surface::{Element, Node, Role, SurfaceNode, SurfaceSnapshot};
use surface_app::{TextOptions, View};

use crate::style::StyleResolver;

/// Messages produced by lowered element views.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ElementMsg {
    Click(String),
    Change(String, String),
    Checked(String, bool),
    Flush,
}

/// Errors returned while lowering an `Element` tree.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum LowerError {
    #[error("unexpanded component `{component}` at `{node_id}`")]
    UnexpandedComponent { node_id: String, component: String },
    #[error("duplicate semantic id `{id}`")]
    DuplicateId { id: String },
    #[error("unknown snapshot role `{role}` at `{node_id}`")]
    UnknownRole { node_id: String, role: String },
}

/// Map a `SurfaceSnapshot` role string to a `surface::Role`.
pub fn role_from_snapshot(node_id: &str, role: Option<&str>) -> Result<Role, LowerError> {
    match role {
        None => Ok(Role::Group),
        Some("button") => Ok(Role::Button),
        Some("checkbox") => Ok(Role::Checkbox),
        Some("textbox") => Ok(Role::TextInput),
        Some("label") => Ok(Role::Label),
        Some("main") => Ok(Role::Main),
        Some("navigation") => Ok(Role::Navigation),
        Some("table") => Ok(Role::Table),
        Some("row") => Ok(Role::Row),
        Some("cell") => Ok(Role::Cell),
        Some("columnheader") => Ok(Role::ColumnHeader),
        Some("list") => Ok(Role::List),
        Some("listitem") => Ok(Role::ListItem),
        Some(other) => Err(LowerError::UnknownRole {
            node_id: node_id.to_owned(),
            role: other.to_owned(),
        }),
    }
}

/// Lower an expanded `Element` tree into a `View<ElementMsg>`.
///
/// Roles, accessible names, and semantic ids come directly from
/// [`SurfaceSnapshot::from_element`]; there is no second role table.
pub fn lower(
    root: &Element,
    styles: &mut dyn StyleResolver,
) -> Result<View<ElementMsg>, LowerError> {
    let snapshot = SurfaceSnapshot::from_element(root);
    let by_node_id: HashMap<&str, &SurfaceNode> = snapshot
        .nodes
        .iter()
        .map(|node| (node.node_id.as_str(), node))
        .collect();
    let mut seen_ids = HashSet::new();

    match root {
        Element::Empty => Ok(View::new(Node::new(Role::Group, "").id("root"))),
        Element::Fragment(children) => {
            seen_ids.insert("root".to_owned());
            let mut out = Vec::new();
            for (idx, child) in children.iter().enumerate() {
                lower_into(
                    child,
                    format!("root/fragment/{idx}"),
                    &by_node_id,
                    &mut seen_ids,
                    styles,
                    &mut out,
                )?;
            }
            Ok(View::new(Node::new(Role::Group, "").id("root")).children(out))
        }
        _ => {
            let mut out = Vec::with_capacity(1);
            lower_into(
                root,
                "root".to_owned(),
                &by_node_id,
                &mut seen_ids,
                styles,
                &mut out,
            )?;
            Ok(out
                .into_iter()
                .next()
                .unwrap_or_else(|| View::new(Node::new(Role::Group, "").id("root"))))
        }
    }
}

fn lower_into(
    element: &Element,
    node_id: String,
    by_node_id: &HashMap<&str, &SurfaceNode>,
    seen_ids: &mut HashSet<String>,
    styles: &mut dyn StyleResolver,
    out: &mut Vec<View<ElementMsg>>,
) -> Result<(), LowerError> {
    match element {
        Element::Intrinsic {
            tag,
            props,
            children,
        } => {
            let snap = by_node_id
                .get(node_id.as_str())
                .copied()
                .expect("SurfaceSnapshot::from_element emits every Intrinsic node");
            let semantic_id = snap.semantic_id.clone();
            if !seen_ids.insert(semantic_id.clone()) {
                return Err(LowerError::DuplicateId { id: semantic_id });
            }

            let role = role_from_snapshot(&node_id, snap.role.as_deref())?;
            let name = snap.name.as_deref().unwrap_or("");
            let resolved = styles.resolve(tag, props);

            let mut node = Node::new(role, name)
                .id(semantic_id.clone())
                .styled(resolved.style);
            if props.disabled() {
                node = node.disabled(true);
            }
            if role == Role::Checkbox {
                node = node.checked(props.checked().unwrap_or(false));
            } else if let Some(checked) = props.checked() {
                node = node.checked(checked);
            }
            if role == Role::TextInput {
                node = node.text(props.value().unwrap_or(""));
            }

            let mut view = View::new(node);
            if role == Role::Checkbox && props.on_checked_change().is_some() {
                let next = !props.checked().unwrap_or(false);
                view = view.on_press(ElementMsg::Checked(semantic_id.clone(), next));
            } else if props.on_click().is_some() {
                view = view.on_press(ElementMsg::Click(semantic_id.clone()));
            }
            if role == Role::TextInput {
                if props.on_change().is_some() {
                    let target_id = semantic_id.clone();
                    view = view.on_input(move |value| ElementMsg::Change(target_id.clone(), value));
                }
                if *tag == "textarea" {
                    view = view.text_options(TextOptions {
                        multiline: true,
                        ..TextOptions::default()
                    });
                }
            }

            let mut lowered_children = Vec::new();
            for (idx, child) in children.iter().enumerate() {
                lower_into(
                    child,
                    format!("{node_id}/{idx}"),
                    by_node_id,
                    seen_ids,
                    styles,
                    &mut lowered_children,
                )?;
            }
            if !lowered_children.is_empty() {
                view = view.children(lowered_children);
            }
            out.push(view);
            Ok(())
        }
        Element::Text(text) => {
            let snap = by_node_id
                .get(node_id.as_str())
                .copied()
                .expect("SurfaceSnapshot::from_element emits every Text node");
            let semantic_id = snap.semantic_id.clone();
            if !seen_ids.insert(semantic_id.clone()) {
                return Err(LowerError::DuplicateId { id: semantic_id });
            }
            let node = Node::new(Role::Text, "").id(semantic_id).text(text.clone());
            out.push(View::new(node));
            Ok(())
        }
        Element::Component(component) => Err(LowerError::UnexpandedComponent {
            node_id,
            component: component.name().to_owned(),
        }),
        Element::Fragment(children) => {
            for (idx, child) in children.iter().enumerate() {
                lower_into(
                    child,
                    format!("{node_id}/fragment/{idx}"),
                    by_node_id,
                    seen_ids,
                    styles,
                    out,
                )?;
            }
            Ok(())
        }
        Element::Empty => Ok(()),
    }
}

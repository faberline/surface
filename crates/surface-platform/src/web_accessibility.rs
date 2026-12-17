//! Publish the canvas's current semantic tree to the browser.
mod descriptions;
mod image;
mod live_status;
mod semantics;
mod tabs;

use crate::{key_route, web_dom, HostProxy, UserEvent};
use descriptions::DescriptionRelations;
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};
use surface::{ChoiceRole, NodeId, Role};
use surface_app::{
    AccessibilityActivationTarget, AccessibilityFocusTarget, AccessibilityFrame,
    AccessibilityFrameId, EditKey, Event, Key, KeyPress, Modifiers,
};
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use web_sys::{Document, Element, HtmlCanvasElement, HtmlElement, KeyboardEvent};

type EventListener = Closure<dyn FnMut(web_sys::Event)>;

pub(super) fn defer_focus_check(proxy: &HostProxy) {
    let Some(browser) = web_sys::window() else {
        return;
    };
    // During blur the document can report the body before focusing another
    // Surface control. Check at the next task, after the browser moves focus.
    let proxy = proxy.clone();
    let callback = Closure::once_into_js(move || {
        let _ = proxy.send_event(UserEvent::VerifyWebFocus);
    });
    let _ = browser.set_timeout_with_callback(callback.unchecked_ref());
}

pub(crate) enum Action {
    Focus(AccessibilityFocusTarget),
    Press(AccessibilityActivationTarget),
    Key(AccessibilityFocusTarget, KeyPress, Option<Event>),
    /// A key handled outside this tree moved the focus. Follow it.
    FollowFocus,
    ReleaseKey(Key),
}

struct Target {
    element: Element,
    focus: AccessibilityFocusTarget,
    press: Option<AccessibilityActivationTarget>,
}

#[derive(Default, PartialEq, Eq)]
struct Relations {
    headings: BTreeMap<NodeId, NodeId>,
    descriptions: DescriptionRelations,
    tabs: tabs::TabRelations,
}

impl Relations {
    fn heading_id(id: NodeId) -> String {
        format!("surface-accessibility-heading-{}", id.index())
    }
}

struct Published {
    generation: AccessibilityFrameId,
    visible: BTreeSet<NodeId>,
    relations: Relations,
    editor: Option<NodeId>,
    tree: Element,
}

pub(crate) struct WebAccessibility {
    ids: web_dom::Ids,
    root: Element,
    document: Document,
    targets: Rc<RefCell<BTreeMap<usize, Target>>>,
    published: Option<Published>,
    live_status: live_status::LiveStatus,
    assertive_status: live_status::LiveStatus,
    follow_focus: bool,
    projecting_focus: Rc<RefCell<Option<Element>>>,
    listeners: Vec<(&'static str, EventListener)>,
}

impl WebAccessibility {
    pub(crate) fn new(proxy: HostProxy, ids: web_dom::Ids) -> Result<Self, JsValue> {
        let browser = web_sys::window()
            .ok_or_else(|| JsValue::from_str("Surface requires a browser window"))?;
        let document = browser
            .document()
            .ok_or_else(|| JsValue::from_str("Surface requires a browser document"))?;
        let root = document.create_element("div")?;
        root.set_id(&ids.root());
        // Keep the semantic tree available without covering the canvas.
        root.set_attribute(
            "style",
            concat!(
                "position:fixed;top:0;left:0;width:1px;height:1px;overflow:hidden;",
                "opacity:0;white-space:nowrap;pointer-events:none",
            ),
        )?;
        let live_status = live_status::LiveStatus::new(browser.clone(), &document, false)?;
        let assertive_status = live_status::LiveStatus::new(browser, &document, true)?;
        live_status.mount(&root)?;
        assertive_status.mount(&root)?;
        let mut bridge = Self {
            ids,
            root,
            document,
            targets: Rc::default(),
            published: None,
            live_status,
            assertive_status,
            follow_focus: false,
            projecting_focus: Rc::default(),
            listeners: Vec::new(),
        };
        for name in ["focusin", "click", "keydown", "keyup", "focusout"] {
            let proxy = proxy.clone();
            let targets = Rc::clone(&bridge.targets);
            let document = bridge.document.clone();
            let projecting_focus = Rc::clone(&bridge.projecting_focus);
            let callback = EventListener::new(move |event: web_sys::Event| {
                if name == "focusout" {
                    defer_focus_check(&proxy);
                    return;
                }
                if name == "keyup" {
                    let released =
                        event
                            .dyn_ref::<KeyboardEvent>()
                            .and_then(|key| match key.key().as_str() {
                                " " => Some(Key::Space),
                                "Enter" => Some(Key::Enter),
                                _ => None,
                            });
                    if let Some(key) = released {
                        let _ =
                            proxy.send_event(UserEvent::WebAccessibility(Action::ReleaseKey(key)));
                    }
                    return;
                }
                let Some(element) = event
                    .target()
                    .and_then(|target| target.dyn_into::<Element>().ok())
                    .and_then(|element| {
                        element
                            .closest("[data-surface-id], [data-surface-node]")
                            .ok()
                            .flatten()
                    })
                else {
                    return;
                };
                if (name == "focusin" && projecting_focus.borrow().as_ref() == Some(&element))
                    || (name == "keydown" && document.active_element().as_ref() != Some(&element))
                {
                    return;
                }
                let Some(id) = element
                    .get_attribute("data-surface-node")
                    .and_then(|id| id.parse().ok())
                else {
                    return;
                };
                // A key on a combobox with an active option acts on the option.
                let id = if name == "keydown" {
                    element
                        .get_attribute(ACTIVE)
                        .and_then(|option| document.get_element_by_id(&option))
                        .and_then(|option| option.get_attribute("data-surface-node"))
                        .and_then(|option| option.parse().ok())
                        .map_or((id, element.clone()), |option| {
                            let element = targets
                                .borrow()
                                .get(&option)
                                .map_or(element.clone(), |target| target.element.clone());
                            (option, element)
                        })
                } else {
                    (id, element.clone())
                };
                let (id, element) = id;
                let action = {
                    let targets = targets.borrow();
                    let Some(target) = targets.get(&id).filter(|target| target.element == element)
                    else {
                        return;
                    };
                    match name {
                        "focusin" => Some(Action::Focus(target.focus.clone())),
                        "click" => target.press.clone().map(Action::Press),
                        "keydown" => event
                            .dyn_ref::<KeyboardEvent>()
                            .and_then(projected_key)
                            .map(|(press, event)| Action::Key(target.focus.clone(), press, event)),
                        _ => None,
                    }
                };
                if let Some(action) = action {
                    if !matches!(action, Action::Key(_, _, None)) {
                        event.prevent_default();
                    }
                    event.stop_propagation();
                    let _ = proxy.send_event(UserEvent::WebAccessibility(action));
                }
            });
            bridge
                .root
                .add_event_listener_with_callback(name, callback.as_ref().unchecked_ref())?;
            bridge.listeners.push((name, callback));
        }
        bridge
            .document
            .body()
            .ok_or_else(|| JsValue::from_str("Surface requires a browser body"))?
            .append_child(&bridge.root)?;
        Ok(bridge)
    }

    pub(crate) fn root(&self) -> &Element {
        &self.root
    }

    pub(crate) fn owns_focus(&self) -> bool {
        self.document
            .active_element()
            .is_some_and(|element| self.root.contains(Some(&element)))
    }

    pub(crate) fn follow_focus(&mut self, follow: bool) {
        self.follow_focus = follow;
    }

    pub(crate) fn publish<M>(
        &mut self,
        frame: &AccessibilityFrame<'_, M>,
        canvas: &HtmlCanvasElement,
    ) -> Result<(), JsValue> {
        let generation = frame.generation();
        let same_generation = self
            .published
            .as_ref()
            .is_some_and(|old| old.generation == generation);
        let mut visible = BTreeSet::new();
        collect_visible(frame, frame.root(), &mut visible);
        let tab_relations = tabs::TabRelations::collect(frame, &visible, |id| {
            // IDs inside our previous tree leave with that tree. Exclude
            // matches elsewhere so references cannot name foreign elements.
            let matches = self
                .document
                .query_selector_all(&format!("#{}", self.ids.in_tree(id)))?;
            Ok::<_, JsValue>((0..matches.length()).all(|index| {
                matches.item(index).is_some_and(|node| {
                    self.published
                        .as_ref()
                        .is_some_and(|old| old.tree.contains(Some(&node)))
                })
            }))
        })?;
        let mut relations = Relations {
            descriptions: DescriptionRelations::collect(frame, &visible),
            tabs: tab_relations,
            ..Relations::default()
        };
        for source in &visible {
            if let Some(heading) = frame.dialog_heading_target(*source) {
                relations.headings.insert(*source, heading);
            }
        }
        let mut statuses = BTreeMap::new();
        let mut assertive = BTreeMap::new();
        for (key, text, priority) in visible
            .iter()
            .filter_map(|id| live_status::message(frame, *id))
        {
            let region = if priority {
                &mut assertive
            } else {
                &mut statuses
            };
            region.insert(key.to_owned(), text.to_owned());
        }
        let focused = frame.focused();
        let editor = focused.filter(|id| {
            frame
                .node(*id)
                .is_some_and(|source| source.node.role() == Role::TextInput)
        });
        let keep_focus = self.owns_focus()
            || (self.follow_focus
                && self.document.active_element().as_ref() == Some(canvas.unchecked_ref()));
        if self.published.as_ref().is_none_or(|old| {
            old.generation != generation
                || old.visible != visible
                || old.relations != relations
                || old.editor != editor
        }) {
            let mut targets = BTreeMap::new();
            let tree = project(
                &self.document,
                &self.ids,
                frame,
                frame.root(),
                &visible,
                editor,
                &relations,
                &mut targets,
            )?;
            // A referenced hidden element still supplies its description.
            // Keep it separate from the focusable and readable projection.
            for (id, text) in &relations.descriptions.clipped_text {
                let hidden = self.document.create_element("span")?;
                hidden.set_id(&self.ids.in_tree(&relations.descriptions.target_id(*id)));
                hidden.set_attribute("hidden", "")?;
                hidden.set_text_content(Some(text));
                tree.append_child(&hidden)?;
            }
            for (panel_id, tab_id) in &relations.tabs.placeholders {
                let placeholder = self.document.create_element("div")?;
                placeholder.set_id(&self.ids.in_tree(panel_id));
                placeholder.set_attribute("role", "tabpanel")?;
                placeholder.set_attribute("aria-labelledby", &self.ids.in_tree(tab_id))?;
                placeholder.set_attribute("hidden", "")?;
                placeholder.set_attribute("aria-hidden", "true")?;
                tree.append_child(&placeholder)?;
            }
            // Put the live regions inside the active modal. A browser may
            // prune accessibility content outside an aria-modal dialog.
            let parent = if frame.modal_root().is_some() {
                &tree
            } else {
                &self.root
            };
            self.live_status.mount(parent)?;
            self.assertive_status.mount(parent)?;
            if let Some(old) = &self.published {
                self.root.replace_child(&tree, &old.tree)?;
            } else {
                self.root
                    .insert_before(&tree, self.root.first_child().as_ref())?;
            }
            *self.targets.borrow_mut() = targets;
            if let Some(textbox) = self.document.get_element_by_id(&self.ids.text_input()) {
                if let Some(id) = editor.and_then(|id| relations.descriptions.described_by(id)) {
                    textbox.set_attribute("aria-describedby", &self.ids.in_tree(&id))?;
                } else {
                    textbox.remove_attribute("aria-describedby")?;
                }
                if editor
                    .and_then(|id| frame.node(id))
                    .is_some_and(|source| source.node.is_invalid())
                {
                    textbox.set_attribute("aria-invalid", "true")?;
                } else {
                    textbox.remove_attribute("aria-invalid")?;
                }
            }
            self.published = Some(Published {
                generation,
                visible,
                relations,
                editor,
                tree,
            });
        }
        self.live_status
            .publish(frame, &statuses, same_generation)?;
        self.assertive_status
            .publish(frame, &assertive, same_generation)?;
        // While a listbox is open, DOM focus stays on its combobox, which
        // names the focused option.
        let active = frame.active_combobox();
        for (index, target) in self.targets.borrow().iter() {
            match active.filter(|(combobox, _)| combobox.index() == *index) {
                Some((_, option)) => target
                    .element
                    .set_attribute(ACTIVE, &self.ids.in_tree(&choice_id(option)))?,
                None => target.element.remove_attribute(ACTIVE)?,
            }
        }
        if keep_focus {
            let destination = active
                .map(|(combobox, _)| combobox)
                .or(focused)
                .and_then(|id| {
                    self.targets
                        .borrow()
                        .get(&id.index())
                        .map(|entry| entry.element.clone())
                })
                .or_else(|| {
                    editor.and_then(|_| self.document.get_element_by_id(&self.ids.text_input()))
                });
            if let Some(destination) = destination {
                if self.document.active_element().as_ref() != Some(&destination) {
                    let control = destination.clone().dyn_into::<HtmlElement>()?;
                    // This is the browser's reflection of focus the Runtime
                    // already selected. A queued echo could undo later input.
                    self.projecting_focus.replace(Some(destination));
                    let result = web_dom::focus(&control);
                    self.projecting_focus.take();
                    result?;
                }
            } else if self.owns_focus()
                || self.document.active_element().as_ref() != Some(canvas.unchecked_ref())
            {
                web_dom::focus(canvas)?;
            }
        }
        Ok(())
    }
}

impl Drop for WebAccessibility {
    fn drop(&mut self) {
        for (name, callback) in &self.listeners {
            let _ = self
                .root
                .remove_event_listener_with_callback(name, callback.as_ref().unchecked_ref());
        }
        self.root.remove();
    }
}

const ACTIVE: &str = "aria-activedescendant";

fn choice_id(id: NodeId) -> String {
    format!("surface-accessibility-choice-{}", id.index())
}

fn collect_visible<M>(
    frame: &AccessibilityFrame<'_, M>,
    id: NodeId,
    visible: &mut BTreeSet<NodeId>,
) -> bool {
    let Some(source) = frame.node(id) else {
        return false;
    };
    let bounds = source.layout.bounds.intersect(source.layout.clip);
    let mut show = (bounds.width > 0. && bounds.height > 0.)
        || id == frame.root()
        || frame.web_clipped_tab(id);
    for child in frame.children(id) {
        show |= collect_visible(frame, child, visible);
    }
    if show {
        visible.insert(id);
    }
    show
}

#[allow(clippy::too_many_arguments)]
fn project<M>(
    document: &Document,
    ids: &web_dom::Ids,
    frame: &AccessibilityFrame<'_, M>,
    id: NodeId,
    visible: &BTreeSet<NodeId>,
    editor: Option<NodeId>,
    relations: &Relations,
    targets: &mut BTreeMap<usize, Target>,
) -> Result<Element, JsValue> {
    let source = frame.node(id).expect("visible nodes belong to the frame");
    // A combobox reports its value as its content. Its painted text is not
    // projected.
    let combobox = source.node.accessibility_choice_role() == Some(ChoiceRole::ComboBox);
    let children: Vec<_> = frame
        .children(id)
        .filter(|id| !combobox && visible.contains(id))
        .collect();
    let (element, image_description) = semantics::element(
        document,
        &source,
        frame.modal_root() == Some(id),
        children.is_empty(),
        frame.slider_adjustment_bounds(id),
    )?;
    if source.node.is_assertive_live_status() || live_status::message(frame, id).is_some() {
        // Keep this status readable where it was authored. The persistent
        // region delivers text changes without re-announcing the new tree.
        element.set_attribute("aria-live", "off")?;
    }
    if let Some(stable_id) = source.node.stable_id() {
        element.set_attribute("data-surface-id", stable_id)?;
    }
    if source.node.role() == Role::Tooltip || relations.descriptions.text_targets.contains(&id) {
        element.set_id(&ids.in_tree(&relations.descriptions.target_id(id)));
    } else if source.node.role() == Role::Heading
        && relations.headings.values().any(|target| *target == id)
    {
        element.set_id(&ids.in_tree(&Relations::heading_id(id)));
    }
    if let Some(heading) = relations.headings.get(&id) {
        element.set_attribute(
            "aria-labelledby",
            &ids.in_tree(&Relations::heading_id(*heading)),
        )?;
        element.remove_attribute("aria-label")?;
    }
    if let Some(tab_id) = relations.tabs.tab_ids.get(&id) {
        element.set_id(&ids.in_tree(tab_id));
    }
    if let Some(panel_id) = relations.tabs.controls.get(&id) {
        element.set_attribute("aria-controls", &ids.in_tree(panel_id))?;
    }
    if let Some(panel) = relations.tabs.panels.get(&id) {
        element.set_attribute("role", "tabpanel")?;
        if let Some(panel_id) = &panel.dom_id {
            element.set_id(&ids.in_tree(panel_id));
        }
        if let Some(label) = &panel.labelled_by {
            element.set_attribute("aria-labelledby", &ids.in_tree(label))?;
            element.remove_attribute("aria-label")?;
        } else if source.node.name().trim().is_empty() {
            element.set_attribute("aria-label", &panel.fallback_label)?;
        }
    }
    match source.node.accessibility_choice_role() {
        Some(ChoiceRole::ListBox | ChoiceRole::Option) => {
            element.set_id(&ids.in_tree(&choice_id(id)))
        }
        _ => {}
    }
    if let Some(listbox) = frame
        .controlled_listbox(id)
        .filter(|listbox| visible.contains(listbox))
    {
        element.set_attribute("aria-controls", &ids.in_tree(&choice_id(listbox)))?;
    }
    // The referenced text stays hidden as a standalone item. Project the
    // selected value first so it precedes any authored hint.
    let hidden_text = |dom_id: String, text: &str| {
        let hidden = document.create_element("span")?;
        hidden.set_id(&ids.in_tree(&dom_id));
        hidden.set_attribute("hidden", "")?;
        hidden.set_text_content(Some(text));
        element.append_child(&hidden)?;
        Ok::<_, JsValue>(dom_id)
    };
    let value = source
        .node
        .web_adjustable_description_text()
        .map(|text| hidden_text(format!("surface-accessibility-value-{}", id.index()), text))
        .transpose()?;
    // A container's image description is a referenced element too. A
    // browser ignores `aria-description` next to `aria-describedby`.
    let image = image_description
        .map(|text| hidden_text(image::description_id(id), text))
        .transpose()?;
    let description = image::described_by(
        value.as_deref(),
        image.as_deref(),
        relations.descriptions.described_by(id).as_deref(),
    );
    if let Some(description) = description {
        element.set_attribute("aria-describedby", &ids.in_tree(&description))?;
    }
    if let Some(focus) = frame
        .focus_target(id)
        .or_else(|| frame.web_clipped_tab_focus_target(id))
    {
        let press = frame
            .activation_target(id)
            .or_else(|| frame.web_clipped_tab_activation_target(id));
        element.set_attribute("data-surface-node", &id.index().to_string())?;
        element.set_attribute("tabindex", "-1")?;
        if press.is_some() {
            element.set_attribute("data-surface-action", "press")?;
        }
        targets.insert(
            id.index(),
            Target {
                element: element.clone(),
                focus,
                press,
            },
        );
    }
    for child in children {
        if editor == Some(child) {
            element.set_attribute("aria-owns", &ids.text_input())?;
            continue;
        }
        let child_element = project(
            document, ids, frame, child, visible, editor, relations, targets,
        )?;
        element.append_child(&child_element)?;
    }
    Ok(element)
}

fn projected_key(event: &KeyboardEvent) -> Option<(KeyPress, Option<Event>)> {
    if key_route::dom_composing(event.is_composing(), event.key_code(), false) {
        return None;
    }
    let key = event.key();
    // `WebInput::function_keys` gave these to the app before this listener.
    if key_route::from_dom(&key).is_some_and(|key| key_route::is_function_key(&key)) {
        return None;
    }
    let modifiers = Modifiers {
        shift: event.shift_key(),
        control: event.ctrl_key(),
        alt: event.alt_key(),
        meta: event.meta_key(),
    };
    let action = if modifiers.control || modifiers.alt || modifiers.meta {
        None
    } else {
        match key.as_str() {
            "Tab" => Some(Event::FocusNext {
                reverse: modifiers.shift,
            }),
            "Escape" => Some(Event::Cancel),
            "Enter" | " " => Some(Event::Activate),
            name => {
                let edit = match name {
                    "ArrowLeft" => Some(EditKey::Left),
                    "ArrowRight" => Some(EditKey::Right),
                    "ArrowUp" => Some(EditKey::Up),
                    "ArrowDown" => Some(EditKey::Down),
                    "Home" => Some(EditKey::Home),
                    "End" => Some(EditKey::End),
                    "PageUp" => Some(EditKey::PageUp),
                    "PageDown" => Some(EditKey::PageDown),
                    _ => None,
                };
                edit.map(|key| Event::Edit {
                    key,
                    extend: modifiers.shift,
                    by_word: false,
                })
            }
        }
    };
    let press = KeyPress::new(key_route::from_dom(&key)?, modifiers).with_repeat(event.repeat());
    Some((press, action))
}

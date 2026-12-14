use surface::{
    Callback, Component, Element, Length, Props, Role, Style, SurfaceNodeKind, SurfaceSnapshot,
};
use surface_app::{Application, DomExport, Runtime, View};
use surface_element::{
    lower, role_from_snapshot, DefaultResolver, ElementMsg, LowerError, Resolved, StyleResolver,
};

struct StaticApp {
    root: Element,
}

impl Application for StaticApp {
    type Message = ElementMsg;

    fn title(&self) -> &str {
        "fixture"
    }

    fn update(&mut self, _message: Self::Message) {}

    fn view(&self) -> View<Self::Message> {
        let mut resolver = DefaultResolver;
        lower(&self.root, &mut resolver).expect("fixture lowers cleanly")
    }
}

fn export_for(root: Element) -> DomExport {
    let runtime = Runtime::new(StaticApp { root }).expect("runtime builds cleanly");
    runtime.snapshot()
}

fn expected_role(kind: &SurfaceNodeKind, role: Option<&str>) -> Role {
    match kind {
        SurfaceNodeKind::Text => Role::Text,
        SurfaceNodeKind::Element => match role {
            Some("button") => Role::Button,
            Some("checkbox") => Role::Checkbox,
            Some("textbox") => Role::TextInput,
            Some("label") => Role::Label,
            Some("main") => Role::Main,
            Some("navigation") => Role::Navigation,
            Some("table") => Role::Table,
            Some("row") => Role::Row,
            Some("cell") => Role::Cell,
            Some("columnheader") => Role::ColumnHeader,
            Some("list") => Role::List,
            Some("listitem") => Role::ListItem,
            None => Role::Group,
            Some(other) => panic!("unexpected snapshot role in test: {other}"),
        },
        SurfaceNodeKind::Component => panic!("unexpected component node in valid fixture"),
    }
}

fn assert_dom_export_matches_snapshot(root: Element) {
    let snap = SurfaceSnapshot::from_element(&root);
    let export = export_for(root);

    assert_eq!(
        export.dom.nodes.len(),
        snap.nodes.len(),
        "node count mismatch between DomExport and SurfaceSnapshot"
    );

    for (dom_node, snap_node) in export.dom.nodes.iter().zip(snap.nodes.iter()) {
        assert_eq!(
            dom_node.stable_id(),
            Some(snap_node.semantic_id.as_str()),
            "semantic id mismatch at {}",
            snap_node.node_id
        );
        assert_eq!(
            dom_node.role(),
            expected_role(&snap_node.kind, snap_node.role.as_deref()),
            "role mismatch at {}",
            snap_node.node_id
        );
        assert_eq!(
            dom_node.name(),
            snap_node.name.as_deref().unwrap_or(""),
            "accessible name mismatch at {}",
            snap_node.node_id
        );
        if snap_node.kind == SurfaceNodeKind::Text {
            assert_eq!(dom_node.text_value(), snap_node.text.as_deref());
        }
    }
}

#[test]
fn fixture_corpus_matches_surface_snapshot_roles_names_and_ids() {
    let corpus = vec![
        // 1. Main landmark + nav + button + text + fragment + empty
        Element::intrinsic(
            "main",
            Props::default()
                .with_id("app-main")
                .with_aria_label("Workspace"),
            vec![
                Element::intrinsic(
                    "nav",
                    Props::default().with_aria_label("Primary"),
                    vec![Element::intrinsic(
                        "ul",
                        Props::default(),
                        vec![
                            Element::intrinsic("li", Props::default(), vec![Element::text("Home")]),
                            Element::intrinsic(
                                "li",
                                Props::default().with_id("nav-settings"),
                                vec![Element::text("Settings")],
                            ),
                        ],
                    )],
                ),
                Element::Fragment(vec![
                    Element::intrinsic(
                        "button",
                        Props::default()
                            .with_id("inc")
                            .with_on_click(Callback::new(|()| {})),
                        vec![Element::text("Increment")],
                    ),
                    Element::Empty,
                ]),
            ],
        ),
        // 2. Form controls: label, text input, textarea, checkbox, disabled
        Element::intrinsic(
            "div",
            Props::default().with_id("form"),
            vec![
                Element::intrinsic(
                    "label",
                    Props::default().with_html_for("name-input"),
                    vec![Element::text("Full name")],
                ),
                Element::intrinsic(
                    "input",
                    Props::default()
                        .with_id("name-input")
                        .with_input_type("text")
                        .with_value("Ada")
                        .with_placeholder("Enter name")
                        .with_on_change(Callback::new(|_| {})),
                    vec![],
                ),
                Element::intrinsic(
                    "textarea",
                    Props::default()
                        .with_id("bio")
                        .with_placeholder("Tell us more")
                        .with_disabled(true),
                    vec![],
                ),
                Element::intrinsic(
                    "input",
                    Props::default()
                        .with_id("agree")
                        .with_input_type("checkbox")
                        .with_checked(true)
                        .with_aria_label("Accept terms")
                        .with_on_checked_change(Callback::new(|_| {})),
                    vec![],
                ),
            ],
        ),
        // 3. Table roles: table, tr, th, td, ol/li
        Element::intrinsic(
            "table",
            Props::default().with_id("metrics"),
            vec![
                Element::intrinsic(
                    "tr",
                    Props::default(),
                    vec![
                        Element::intrinsic("th", Props::default(), vec![Element::text("Metric")]),
                        Element::intrinsic("th", Props::default(), vec![Element::text("Value")]),
                    ],
                ),
                Element::intrinsic(
                    "tr",
                    Props::default(),
                    vec![
                        Element::intrinsic("td", Props::default(), vec![Element::text("Latency")]),
                        Element::intrinsic("td", Props::default(), vec![Element::text("12ms")]),
                    ],
                ),
            ],
        ),
        // 4. Ordered list
        Element::intrinsic(
            "ol",
            Props::default(),
            vec![Element::intrinsic(
                "li",
                Props::default(),
                vec![Element::text("Step 1")],
            )],
        ),
    ];

    for fixture in corpus {
        assert_dom_export_matches_snapshot(fixture);
    }
}

#[test]
fn style_resolver_applies_style_and_default_resolver_does_no_css() {
    struct RecordingResolver {
        seen: Vec<(String, Option<String>)>,
    }

    impl StyleResolver for RecordingResolver {
        fn resolve(&mut self, tag: &str, props: &Props) -> Resolved {
            self.seen
                .push((tag.to_owned(), props.style().map(str::to_owned)));
            let mut style = Style::default();
            if tag == "button" {
                style.width = Length::Px(120.0);
                style.height = Length::Px(40.0);
            }
            Resolved::new(style).with_dropped(vec!["box-shadow: none".to_owned()])
        }
    }

    struct StyledApp {
        root: Element,
    }
    impl Application for StyledApp {
        type Message = ElementMsg;
        fn title(&self) -> &str {
            "styled"
        }
        fn update(&mut self, _message: Self::Message) {}
        fn view(&self) -> View<Self::Message> {
            let mut resolver = RecordingResolver { seen: Vec::new() };
            let view = lower(&self.root, &mut resolver).expect("lowers");
            assert_eq!(resolver.seen.len(), 2);
            assert_eq!(resolver.seen[0].0, "div");
            assert_eq!(resolver.seen[1].0, "button");
            assert_eq!(resolver.seen[1].1.as_deref(), Some("color: red"));
            view
        }
    }

    let root = Element::intrinsic(
        "div",
        Props::default().with_id("container"),
        vec![Element::intrinsic(
            "button",
            Props::default().with_id("go").with_style("color: red"),
            vec![Element::text("Go")],
        )],
    );

    let rt = Runtime::new(StyledApp { root }).expect("runtime builds");
    let export = rt.snapshot();
    let btn = export
        .dom
        .nodes
        .iter()
        .find(|n| n.stable_id() == Some("go"))
        .expect("button present");
    assert_eq!(btn.style().width, Length::Px(120.0));
    assert_eq!(btn.style().height, Length::Px(40.0));

    let mut default_resolver = DefaultResolver;
    let resolved = default_resolver.resolve("div", &Props::default().with_style("display: grid"));
    assert_eq!(resolved.style, Style::default());
    assert_eq!(resolved.dropped, vec!["display: grid".to_owned()]);
}

#[test]
fn error_fixtures_return_expected_lower_error_without_panicking() {
    let mut resolver = DefaultResolver;

    // 1. Unexpanded component at root
    let comp_root = Element::Component(Component::new(
        "Counter",
        |_| Element::Empty,
        std::rc::Rc::new(()),
    ));
    assert_eq!(
        lower(&comp_root, &mut resolver).err(),
        Some(LowerError::UnexpandedComponent {
            node_id: "root".to_owned(),
            component: "Counter".to_owned(),
        })
    );

    // 2. Unexpanded component nested inside intrinsic
    let comp_nested = Element::intrinsic(
        "div",
        Props::default(),
        vec![Element::Component(Component::new(
            "Badge",
            |_| Element::Empty,
            std::rc::Rc::new(()),
        ))],
    );
    assert_eq!(
        lower(&comp_nested, &mut resolver).err(),
        Some(LowerError::UnexpandedComponent {
            node_id: "root/0".to_owned(),
            component: "Badge".to_owned(),
        })
    );

    // 3. Duplicate explicit semantic ids
    let dup = Element::intrinsic(
        "div",
        Props::default().with_id("box"),
        vec![
            Element::intrinsic("button", Props::default().with_id("dup"), vec![]),
            Element::intrinsic("button", Props::default().with_id("dup"), vec![]),
        ],
    );
    assert_eq!(
        lower(&dup, &mut resolver).err(),
        Some(LowerError::DuplicateId {
            id: "dup".to_owned(),
        })
    );

    // 4. Explicit id colliding with structural path id
    let path_collision = Element::intrinsic(
        "div",
        Props::default(),
        vec![
            Element::intrinsic("span", Props::default(), vec![]),
            Element::intrinsic("span", Props::default().with_id("root/0"), vec![]),
        ],
    );
    assert_eq!(
        lower(&path_collision, &mut resolver).err(),
        Some(LowerError::DuplicateId {
            id: "root/0".to_owned(),
        })
    );

    // 5. Unknown role
    assert_eq!(
        role_from_snapshot("root/1", Some("marquee")),
        Err(LowerError::UnknownRole {
            node_id: "root/1".to_owned(),
            role: "marquee".to_owned(),
        })
    );
}

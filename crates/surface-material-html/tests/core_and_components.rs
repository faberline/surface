use std::borrow::Cow;

use surface_material_html::{
    baseline_button, button, card, escape_html, generate_combined_css, generate_tokens_css,
    icon_node, render_node, text_field, theme_css_from_seed, validate_nodes, validate_tree,
    BaselineButtonOptions, ButtonAction, ButtonAppearance, ButtonOptions, ButtonShape, ButtonSize,
    CardAction, CardButtonAction, CardContent, CardKind, CardOptions, CardTag, Element, Event,
    Host, Href, IconSource, Node, Plain, SubmitAction, TextFieldAppearance,
    TextFieldCounterOptions, TextFieldEditability, TextFieldKind, TextFieldLines, TextFieldOptions,
    ValidationError, COMBINED_CSS, COMBINED_CSS_HASH, CSS_FILES, ELEMENTS_JS, ELEMENTS_JS_HASH,
    TOKENS_CSS, VERSION,
};
use surface_material_tokens::{ColorScheme, MaterialSymbol};

// ---------------------------------------------------------------------------
// Host / Send / Node invariants
// ---------------------------------------------------------------------------

struct CallbackHost;

impl Host for CallbackHost {
    type Slot = Vec<Node<CallbackHost>>;
    type Handler = Box<dyn Fn() + Send>;
}

#[test]
fn node_is_send_when_slot_and_handler_are_send() {
    fn assert_send<T: Send>() {}
    assert_send::<Node<Plain>>();
    assert_send::<Element<Plain>>();
    assert_send::<Node<CallbackHost>>();
    assert_send::<Element<CallbackHost>>();
}

// ---------------------------------------------------------------------------
// Href validation & bad URL fuzz list
// ---------------------------------------------------------------------------

#[test]
fn href_accepts_safe_schemes_and_relative_urls() {
    let allowed = [
        "/trips/tainan",
        "./local",
        "../parent",
        "page.html",
        "foo/bar:baz",
        "?next=javascript:alert(1)",
        "#section:2",
        "https://example.com/path?a=1&b=2",
        "HTTPS://example.com/upper",
        "http://localhost:8080/health",
        "mailto:user@example.com",
        "MAILTO:team@example.com",
        "tel:+886912345678",
        "  https://example.com/trimmed  ",
        "https://example.com/no\tcontrol\nchars",
    ];
    for raw in allowed {
        assert!(Href::new(raw).is_some(), "expected Href to accept {raw:?}");
    }
    assert_eq!(
        Href::new("  https://example.com/a\tb\nc  ")
            .unwrap()
            .as_str(),
        "https://example.com/abc"
    );
}

#[test]
fn href_rejects_bad_url_fuzz_list() {
    let rejected = [
        "",
        "   ",
        "\t\r\n",
        "javascript:alert(1)",
        "JAVASCRIPT:alert(1)",
        "JaVaScRiPt:alert(1)",
        "  javascript:alert(1)",
        "\tjavascript:alert(1)",
        "\njavascript:alert(1)",
        "\rjavascript:alert(1)",
        "\x00javascript:alert(1)",
        "\x01\x02java\tscr\nipt\r:alert(1)",
        "java\x0bscript:alert(1)",
        "java\x1fscript:alert(1)",
        "java\x7fscript:alert(1)",
        "java script:alert(1)",
        "javascript\t:alert(1)",
        "data:text/html,<script>alert(1)</script>",
        "DATA:text/plain;base64,SGVsbG8=",
        "da\tta:text/html,hi",
        "vbscript:msgbox(1)",
        "VBSCRIPT:msgbox(1)",
        "file:///etc/passwd",
        "blob:https://example.com/uuid",
        "ftp://example.com/file",
        "http:",
        "https:",
        "http://",
        "https://",
        "mailto:",
        "tel:",
        "custom+scheme:payload",
    ];
    for raw in rejected {
        assert!(Href::new(raw).is_none(), "expected Href to reject {raw:?}");
    }
}

// ---------------------------------------------------------------------------
// Renderer: escaping, textarea leading newline, void elements, flags
// ---------------------------------------------------------------------------

#[test]
fn renderer_escapes_html_once_and_handles_textarea_and_flags() {
    assert_eq!(escape_html("<b>&\"'"), "&lt;b&gt;&amp;&quot;&#39;");

    // Void element + boolean flags vs aria-*/data-* flags.
    let input = Element::<Plain>::new("input")
        .attr("type", "text")
        .attr("value", "\"><b>&'")
        .flag("disabled", true)
        .flag("required", false)
        .flag("aria-invalid", true)
        .flag("aria-hidden", false)
        .flag("data-active", true)
        .flag("data-ready", false)
        .into_node();
    assert_eq!(
        render_node(&input),
        "<input type=\"text\" value=\"&quot;&gt;&lt;b&gt;&amp;&#39;\" disabled aria-invalid=\"true\" aria-hidden=\"false\" data-active=\"true\" data-ready=\"false\">"
    );

    // <textarea> always inserts one leading \n per HTML Standard.
    let ta_leading = Element::<Plain>::new("textarea")
        .attr("name", "bio")
        .text("\nfirst line\n</textarea><script>")
        .into_node();
    assert_eq!(
        render_node(&ta_leading),
        "<textarea name=\"bio\">\n\nfirst line\n&lt;/textarea&gt;&lt;script&gt;</textarea>"
    );

    let ta_empty = Element::<Plain>::new("textarea")
        .attr("name", "empty")
        .into_node();
    assert_eq!(
        render_node(&ta_empty),
        "<textarea name=\"empty\">\n</textarea>"
    );
}

#[test]
fn icon_renders_inline_svg_with_expected_attributes() {
    let svg = icon_node::<Plain>(
        &IconSource::from(MaterialSymbol::Send),
        Some("sm-button__icon"),
    );
    let html = render_node(&svg);
    assert!(html.starts_with(
        "<svg class=\"sm-button__icon\" viewBox=\"0 -960 960 960\" fill=\"currentColor\" aria-hidden=\"true\" focusable=\"false\"><path d=\""
    ));
    assert!(html.ends_with("\"/></svg>"));
    assert!(html.contains(MaterialSymbol::Send.outlined_path()));

    let custom = icon_node::<Plain>(&IconSource::custom_path("M0 0h10v10z"), None);
    assert_eq!(
        render_node(&custom),
        "<svg viewBox=\"0 -960 960 960\" fill=\"currentColor\" aria-hidden=\"true\" focusable=\"false\"><path d=\"M0 0h10v10z\"/></svg>"
    );
}

// ---------------------------------------------------------------------------
// Button golden tests
// ---------------------------------------------------------------------------

#[test]
fn button_submit_with_leading_icon_golden() {
    let node = button::<Plain>(
        ButtonOptions::new(
            "save",
            "Save",
            ButtonAction::Submit(SubmitAction::new().name("intent").value("save")),
        )
        .leading_icon(IconSource::custom_path("M10 10")),
    )
    .expect("valid submit button");

    validate_tree(&node).expect("button tree must pass structural validator");

    assert_eq!(
        render_node(&node),
        "<surface-button class=\"sm-button-host\">\
         <button id=\"save\" type=\"submit\" name=\"intent\" value=\"save\" class=\"sm-button sm-button--filled sm-button--small sm-button--round\">\
         <svg class=\"sm-button__icon\" viewBox=\"0 -960 960 960\" fill=\"currentColor\" aria-hidden=\"true\" focusable=\"false\"><path d=\"M10 10\"/></svg>\
         <span class=\"sm-button__label\">Save</span>\
         </button>\
         </surface-button>"
    );
}

#[test]
fn button_variants_links_toggles_baseline_and_validation() {
    // Link button (enabled).
    let link = button::<Plain>(
        ButtonOptions::new(
            "docs",
            "Read docs",
            ButtonAction::Link(Href::new("/docs").unwrap()),
        )
        .appearance(ButtonAppearance::Outlined)
        .size(ButtonSize::Large)
        .shape(ButtonShape::Square)
        .trailing_icon(IconSource::custom_path("M1 2")),
    )
    .unwrap();
    assert_eq!(
        render_node(&link),
        "<surface-button class=\"sm-button-host\">\
         <a id=\"docs\" href=\"/docs\" class=\"sm-button sm-button--outlined sm-button--large sm-button--square\">\
         <span class=\"sm-button__label\">Read docs</span>\
         <svg class=\"sm-button__icon\" viewBox=\"0 -960 960 960\" fill=\"currentColor\" aria-hidden=\"true\" focusable=\"false\"><path d=\"M1 2\"/></svg>\
         </a>\
         </surface-button>"
    );

    // Disabled link omits href and sets role="link" aria-disabled="true".
    let disabled_link = button::<Plain>(
        ButtonOptions::new(
            "docs-off",
            "Read docs",
            ButtonAction::Link(Href::new("/docs").unwrap()),
        )
        .disabled(true),
    )
    .unwrap();
    let html = render_node(&disabled_link);
    assert!(!html.contains("href="));
    assert!(html.contains("role=\"link\""));
    assert!(html.contains("aria-disabled=\"true\""));

    // Toggle submit button.
    let toggle = button::<Plain>(
        ButtonOptions::new(
            "fav",
            "Favorite",
            ButtonAction::Submit(SubmitAction::new().name("fav").value("1")),
        )
        .appearance(ButtonAppearance::Tonal)
        .size(ButtonSize::ExtraSmall)
        .selected(true)
        .accessible_name("Favorite this item"),
    )
    .unwrap();
    assert_eq!(
        render_node(&toggle),
        "<surface-button class=\"sm-button-host\">\
         <button id=\"fav\" type=\"submit\" name=\"fav\" value=\"1\" class=\"sm-button sm-button--tonal sm-button--extra-small sm-button--round\" aria-label=\"Favorite this item\" aria-pressed=\"true\">\
         <span class=\"sm-button__label\">Favorite</span>\
         </button>\
         </surface-button>"
    );

    // Baseline button.
    let base = baseline_button::<Plain>(
        BaselineButtonOptions::new(
            "cancel",
            "Cancel",
            ButtonAction::Submit(SubmitAction::new()),
        )
        .appearance(ButtonAppearance::Text),
    )
    .unwrap();
    assert_eq!(
        render_node(&base),
        "<surface-button class=\"sm-button-host\">\
         <button id=\"cancel\" type=\"submit\" class=\"sm-button sm-button--text sm-button--baseline\">\
         <span class=\"sm-button__label\">Cancel</span>\
         </button>\
         </surface-button>"
    );

    // Command button with CallbackHost attaches Event::Click.
    let cmd = button::<CallbackHost>(ButtonOptions::new(
        "run",
        "Run",
        ButtonAction::Command(Box::new(|| {}) as Box<dyn Fn() + Send>),
    ))
    .unwrap();
    let Node::Element(host_el) = cmd else {
        panic!("expected host element");
    };
    let Node::Element(btn_el) = &host_el.children[0] else {
        panic!("expected inner button");
    };
    assert_eq!(btn_el.events.len(), 1);
    assert_eq!(btn_el.events[0].0, Event::Click);

    // Escaping in button label.
    let escaped = button::<Plain>(ButtonOptions::new(
        "esc",
        "<b>&\"'",
        ButtonAction::Submit(SubmitAction::new()),
    ))
    .unwrap();
    assert!(render_node(&escaped)
        .contains("<span class=\"sm-button__label\">&lt;b&gt;&amp;&quot;&#39;</span>"));

    // Invalid option combinations return None.
    assert!(button::<Plain>(ButtonOptions::new(
        "",
        "Save",
        ButtonAction::Submit(SubmitAction::new())
    ))
    .is_none());
    assert!(button::<Plain>(ButtonOptions::new(
        "bad id",
        "Save",
        ButtonAction::Submit(SubmitAction::new())
    ))
    .is_none());
    assert!(button::<Plain>(ButtonOptions::new(
        "save",
        "   ",
        ButtonAction::Submit(SubmitAction::new())
    ))
    .is_none());
    assert!(button::<Plain>(
        ButtonOptions::new("t", "Toggle", ButtonAction::Submit(SubmitAction::new()))
            .appearance(ButtonAppearance::Text)
            .checked(true)
    )
    .is_none());
    assert!(button::<Plain>(
        ButtonOptions::new("l", "Link", ButtonAction::Link(Href::new("/home").unwrap()))
            .checked(false)
    )
    .is_none());
}

// ---------------------------------------------------------------------------
// Text field golden tests
// ---------------------------------------------------------------------------

#[test]
fn text_field_outlined_and_error_golden() {
    let field = text_field::<Plain>(
        TextFieldOptions::new("email", "email", "Email")
            .kind(TextFieldKind::Email)
            .required(true)
            .supporting_text("We reply here."),
    )
    .expect("valid email field");
    validate_tree(&field).expect("email field tree valid");

    assert_eq!(
        render_node(&field),
        "<surface-text-field class=\"sm-text-field-host\">\
         <div class=\"sm-text-field sm-text-field--outlined\">\
         <div class=\"sm-text-field__face\">\
         <input id=\"email\" class=\"sm-text-field__input\" type=\"email\" name=\"email\" value=\"\" placeholder=\" \" required aria-describedby=\"email-support\">\
         <label class=\"sm-text-field__label\" for=\"email\">Email</label>\
         <span class=\"sm-text-field__outline\" aria-hidden=\"true\"><span class=\"sm-text-field__notch\">Email</span></span>\
         </div>\
         <div class=\"sm-text-field__below\">\
         <p id=\"email-support\" class=\"sm-text-field__support\">We reply here.</p>\
         </div>\
         </div>\
         </surface-text-field>"
    );

    // Failed submit error state replaces supporting text and adds aria-invalid="true".
    let err_field = text_field::<Plain>(
        TextFieldOptions::new("email", "email", "Email")
            .kind(TextFieldKind::Email)
            .value("jo@")
            .required(true)
            .autofocus(true)
            .supporting_text("We reply here.")
            .error("Enter a full address."),
    )
    .unwrap();
    validate_tree(&err_field).unwrap();
    let html = render_node(&err_field);
    assert!(html.contains("sm-text-field--error"));
    assert!(html.contains("value=\"jo@\""));
    assert!(html.contains("autofocus"));
    assert!(html.contains("aria-invalid=\"true\""));
    assert!(html.contains("Enter a full address."));
    assert!(!html.contains("We reply here."));
}

#[test]
fn text_field_multiline_counter_graphemes_password_and_rules() {
    // Filled Grow textarea with joined emoji (counts as 1 grapheme!) and leading newline.
    let family_emoji = "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}\u{200D}\u{1F466}";
    let value = format!("\n{family_emoji}hi"); // 4 graphemes: \n, family emoji, h, i
    let grow = text_field::<Plain>(
        TextFieldOptions::new("msg", "message", "Message")
            .appearance(TextFieldAppearance::Filled)
            .lines(TextFieldLines::Grow)
            .value(&value)
            .counter_options(
                TextFieldCounterOptions::new(3).over_limit_error("Message is too long."),
            )
            .leading_icon(IconSource::custom_path("M0 0"))
            .trailing_icon(IconSource::custom_path("M1 1"))
            .prefix("$", "US dollars")
            .suffix("kg", "kilograms"),
    )
    .unwrap();
    validate_tree(&grow).unwrap();
    let html = render_node(&grow);
    assert!(html.contains("sm-text-field--filled"));
    assert!(html.contains("sm-text-field--grow"));
    assert!(html.contains("sm-text-field--error"));
    assert!(html.contains("sm-text-field--over-limit"));
    assert!(html.contains("rows=\"1\""));
    assert!(html.contains("aria-invalid=\"true\""));
    // aria-describedby order: support, prefix, suffix, count
    assert!(html.contains("aria-describedby=\"msg-support msg-prefix msg-suffix msg-count\""));
    assert!(html.contains("data-sm-counter=\"3\">4/3</p>"));
    assert!(!html.contains("maxlength"));
    // Leading \n inside <textarea> gets one extra \n so it round-trips.
    assert!(html.contains(&format!(">\n\n{family_emoji}hi</textarea>")));

    // Password never writes value into HTML.
    let pw = text_field::<Plain>(
        TextFieldOptions::new("pw", "password", "Password")
            .kind(TextFieldKind::Password)
            .value("super-secret-123"),
    )
    .unwrap();
    let pw_html = render_node(&pw);
    assert!(!pw_html.contains("super-secret-123"));
    assert!(pw_html.contains("type=\"password\""));
    assert!(pw_html.contains("value=\"\""));

    // Disabled field shows no error and is never invalid.
    let dis = text_field::<Plain>(
        TextFieldOptions::new("d", "d", "Label")
            .editability(TextFieldEditability::Disabled)
            .error("Should not show"),
    )
    .unwrap();
    let dis_html = render_node(&dis);
    assert!(!dis_html.contains("aria-invalid"));
    assert!(!dis_html.contains("sm-text-field--error"));
    assert!(!dis_html.contains("Should not show"));
    assert!(dis_html.contains(" disabled"));

    // Read-only omits `required`.
    let ro = text_field::<Plain>(
        TextFieldOptions::new("ro", "ro", "Code")
            .readonly(true)
            .required(true),
    )
    .unwrap();
    let ro_html = render_node(&ro);
    assert!(ro_html.contains(" readonly"));
    assert!(!ro_html.contains(" required"));

    // Invalid inputs return None.
    assert!(text_field::<Plain>(TextFieldOptions::new("", "n", "L")).is_none());
    assert!(text_field::<Plain>(TextFieldOptions::new("bad id", "n", "L")).is_none());
    assert!(text_field::<Plain>(TextFieldOptions::new("id", "", "L")).is_none());
    assert!(text_field::<Plain>(TextFieldOptions::new("id", "n", "   ")).is_none());
    assert!(text_field::<Plain>(
        TextFieldOptions::new("id", "n", "L").lines(TextFieldLines::Multiline(0))
    )
    .is_none());
    assert!(text_field::<Plain>(TextFieldOptions::new("id", "n", "L").counter(0)).is_none());
}

// ---------------------------------------------------------------------------
// Card golden tests
// ---------------------------------------------------------------------------

#[test]
fn card_passive_link_press_and_toggle_golden() {
    // Passive card (default group).
    let passive = card::<Plain>(
        CardOptions::new("trip")
            .kind(CardKind::Outlined)
            .heading_level(3),
        CardContent::new()
            .title("Two days in Tainan")
            .subtitle("12 to 13 March")
            .supporting("Temples, food and the old harbor.")
            .body(vec![Element::new("p").text("Body slot").into_node()]),
    )
    .unwrap();
    validate_tree(&passive).unwrap();
    assert_eq!(
        render_node(&passive),
        "<surface-card class=\"sm-card-host\">\
         <div id=\"trip\" class=\"sm-card sm-card--outlined\" role=\"group\" aria-labelledby=\"trip-title\">\
         <div class=\"sm-card__heading\">\
         <h3 id=\"trip-title\" class=\"sm-card__title\">Two days in Tainan</h3>\
         <p class=\"sm-card__subtitle\">12 to 13 March</p>\
         </div>\
         <p class=\"sm-card__supporting\">Temples, food and the old harbor.</p>\
         <div class=\"sm-card__body\"><p>Body slot</p></div>\
         </div>\
         </surface-card>"
    );

    // Passive <article> and <section> with heading levels 1..6.
    let article = card::<Plain>(
        CardOptions::new("post")
            .tag(CardTag::Article)
            .heading_level(2),
        CardContent::new().title("Release Notes"),
    )
    .unwrap();
    assert!(render_node(&article).contains("<article id=\"post\" class=\"sm-card sm-card--outlined\" aria-labelledby=\"post-title\"><div class=\"sm-card__heading\"><h2 id=\"post-title\""));

    let section = card::<Plain>(
        CardOptions::new("sec")
            .tag(CardTag::Section)
            .heading_level(1),
        CardContent::new().title("Overview"),
    )
    .unwrap();
    assert!(render_node(&section).contains("<section id=\"sec\""));
    assert!(render_node(&section).contains("<h1 id=\"sec-title\""));

    // Link card.
    let link_card = card::<Plain>(
        CardOptions::new("trip-link")
            .kind(CardKind::Elevated)
            .link(Href::new("/trips/tainan").unwrap()),
        CardContent::new()
            .title("Two days in Tainan")
            .supporting("Temples, food and the old harbor."),
    )
    .unwrap();
    validate_tree(&link_card).unwrap();
    assert_eq!(
        render_node(&link_card),
        "<surface-card class=\"sm-card-host\">\
         <div id=\"trip-link\" class=\"sm-card sm-card--elevated sm-card--link\">\
         <div class=\"sm-card__heading\">\
         <h3 class=\"sm-card__title\"><a class=\"sm-card__target\" href=\"/trips/tainan\">Two days in Tainan</a></h3>\
         </div>\
         <p class=\"sm-card__supporting\">Temples, food and the old harbor.</p>\
         </div>\
         </surface-card>"
    );

    // Toggle card (submit).
    let toggle_card = card::<Plain>(
        CardOptions::new("plan-basic")
            .name("Basic plan")
            .kind(CardKind::Filled)
            .toggle(
                true,
                CardButtonAction::Submit(SubmitAction::new().name("plan").value("basic")),
            ),
        CardContent::new()
            .title("Basic")
            .subtitle("One project")
            .supporting("For trying things out."),
    )
    .unwrap();
    validate_tree(&toggle_card).unwrap();
    let toggle_html = render_node(&toggle_card);
    assert!(toggle_html.starts_with(
        "<surface-card class=\"sm-card-host\">\
         <button id=\"plan-basic\" type=\"submit\" name=\"plan\" value=\"basic\" class=\"sm-card sm-card--filled sm-card--press\" aria-label=\"Basic plan\" aria-pressed=\"true\">\
         <span class=\"sm-card__mark\"><svg class=\"sm-card__mark-icon\""
    ));
    assert!(toggle_html.contains("<span class=\"sm-card__title\">Basic</span>"));
    assert!(!toggle_html.contains("<h3"));

    // Command press card attaches Event::Click.
    let press_cmd = card::<CallbackHost>(
        CardOptions::new("cmd-card").action(CardAction::Press(CardButtonAction::Command(
            Box::new(|| {}) as Box<dyn Fn() + Send>,
        ))),
        CardContent::new().title("Run job"),
    )
    .unwrap();
    let Node::Element(card_host) = press_cmd else {
        panic!("expected surface-card host");
    };
    let Node::Element(card_btn) = &card_host.children[0] else {
        panic!("expected inner button");
    };
    assert_eq!(card_btn.events.len(), 1);
    assert_eq!(card_btn.events[0].0, Event::Click);

    // Invalid card combinations return None.
    assert!(card::<Plain>(CardOptions::new(""), CardContent::new().title("Hi")).is_none());
    assert!(card::<Plain>(CardOptions::new("bad id"), CardContent::new().title("Hi")).is_none());
    assert!(card::<Plain>(CardOptions::new("no-name"), CardContent::new()).is_none());
    assert!(card::<Plain>(
        CardOptions::new("bad-h").heading_level(0),
        CardContent::new().title("Hi")
    )
    .is_none());
    assert!(card::<Plain>(
        CardOptions::new("bad-h").heading_level(7),
        CardContent::new().title("Hi")
    )
    .is_none());
    assert!(card::<Plain>(
        CardOptions::new("link-no-title")
            .name("Named")
            .link(Href::new("/x").unwrap()),
        CardContent::new()
    )
    .is_none());
    assert!(card::<Plain>(
        CardOptions::new("press-with-body").press(CardButtonAction::Submit(SubmitAction::new())),
        CardContent::new()
            .title("Bad")
            .body(vec![Node::Text(Cow::Borrowed("not allowed"))])
    )
    .is_none());
}

// ---------------------------------------------------------------------------
// Composed acceptance page & structural HTML validator tests
// ---------------------------------------------------------------------------

#[test]
fn acceptance_feedback_page_passes_structural_validator() {
    let email = text_field::<Plain>(
        TextFieldOptions::new("email", "email", "Email")
            .kind(TextFieldKind::Email)
            .required(true),
    )
    .unwrap();
    let message = text_field::<Plain>(
        TextFieldOptions::new("message", "message", "Message")
            .appearance(TextFieldAppearance::Filled)
            .lines(TextFieldLines::Grow)
            .required(true)
            .counter(200),
    )
    .unwrap();
    let send = button::<Plain>(
        ButtonOptions::new("send", "Send", ButtonAction::Submit(SubmitAction::new()))
            .leading_icon(MaterialSymbol::Send),
    )
    .unwrap();
    let form = Element::<Plain>::new("form")
        .attr("method", "post")
        .flag("novalidate", true)
        .child(email)
        .child(message)
        .child(send)
        .into_node();
    let page_card = card::<Plain>(
        CardOptions::new("feedback")
            .kind(CardKind::Outlined)
            .heading_level(2),
        CardContent::new().title("Send feedback").body(vec![form]),
    )
    .unwrap();

    validate_tree(&page_card).expect("composed feedback page must be structurally valid");
    let html = render_node(&page_card);
    assert!(!html.contains("<script"));
    assert!(!html.contains("<style"));
    assert!(!html.contains(" style="));
    assert!(!html.contains(" onclick="));
}

#[test]
fn validator_rejects_duplicate_ids_dangling_refs_nested_controls_and_inline_code() {
    // Duplicate ID
    let dup = vec![
        Element::<Plain>::new("div").attr("id", "same").into_node(),
        Element::<Plain>::new("p").attr("id", "same").into_node(),
    ];
    let errs = validate_nodes(&dup).unwrap_err();
    assert!(errs.contains(&ValidationError::DuplicateId("same".into())));

    // Dangling `for` and `aria-describedby`
    let dangling = Element::<Plain>::new("div")
        .child(
            Element::new("label")
                .attr("for", "missing-input")
                .into_node(),
        )
        .child(
            Element::new("input")
                .attr("id", "a")
                .attr("aria-describedby", "missing-help")
                .into_node(),
        )
        .into_node();
    let errs = validate_tree(&dangling).unwrap_err();
    assert!(errs.contains(&ValidationError::DanglingFor {
        target: "missing-input".into()
    }));
    assert!(errs.contains(&ValidationError::DanglingAriaDescribedBy {
        element_tag: "input",
        target: "missing-help".into()
    }));

    // Nested interactive control inside <button> and <a>
    let nested_btn = Element::<Plain>::new("button")
        .child(
            Element::new("a")
                .attr("href", "/")
                .text("inner")
                .into_node(),
        )
        .into_node();
    let errs = validate_tree(&nested_btn).unwrap_err();
    assert!(errs.contains(&ValidationError::NestedInteractiveControl {
        ancestor_tag: "button",
        descendant_tag: "a",
    }));

    let nested_link = Element::<Plain>::new("a")
        .attr("href", "/")
        .child(Element::new("button").text("inner").into_node())
        .into_node();
    let errs = validate_tree(&nested_link).unwrap_err();
    assert!(errs.contains(&ValidationError::NestedInteractiveControl {
        ancestor_tag: "a",
        descendant_tag: "button",
    }));

    // Forbidden inline <script>, style attr, on* attr
    let bad_inline = Element::<Plain>::new("div")
        .attr("style", "color:red")
        .attr("onclick", "alert(1)")
        .child(Element::new("script").text("x()").into_node())
        .into_node();
    let errs = validate_tree(&bad_inline).unwrap_err();
    assert_eq!(errs.len(), 3);
}

// ---------------------------------------------------------------------------
// WCAG contrast checks (4.5:1 text, 3:1 non-text in light & dark defaults)
// ---------------------------------------------------------------------------

#[test]
fn default_light_and_dark_themes_meet_wcag_contrast_ratios() {
    for (label, scheme) in [
        ("light", ColorScheme::light()),
        ("dark", ColorScheme::dark()),
    ] {
        // 4.5:1 text pairs across Button, Text field, and Card
        let text_pairs = [
            ("primary / on_primary", scheme.primary, scheme.on_primary),
            (
                "secondary / on_secondary",
                scheme.secondary,
                scheme.on_secondary,
            ),
            (
                "secondary_container / on_secondary_container",
                scheme.secondary_container,
                scheme.on_secondary_container,
            ),
            (
                "surface_container_low / primary",
                scheme.surface_container_low,
                scheme.primary,
            ),
            ("surface / primary", scheme.surface, scheme.primary),
            ("surface / on_surface", scheme.surface, scheme.on_surface),
            (
                "surface / on_surface_variant",
                scheme.surface,
                scheme.on_surface_variant,
            ),
            (
                "surface_container_highest / on_surface",
                scheme.surface_container_highest,
                scheme.on_surface,
            ),
            (
                "surface_container_highest / on_surface_variant",
                scheme.surface_container_highest,
                scheme.on_surface_variant,
            ),
            (
                "inverse_surface / inverse_on_surface",
                scheme.inverse_surface,
                scheme.inverse_on_surface,
            ),
            ("surface / error", scheme.surface, scheme.error),
            ("error / on_error", scheme.error, scheme.on_error),
        ];

        for (pair_name, bg, fg) in text_pairs {
            let ratio = bg.contrast_ratio(fg);
            assert!(
                ratio >= 4.5,
                "{label} theme text pair {pair_name} contrast {ratio:.2} < 4.5"
            );
        }

        // 3:1 non-text contrast for focus rings (secondary) and outline / error indicators
        let non_text_pairs = [
            (
                "surface / secondary (focus ring)",
                scheme.surface,
                scheme.secondary,
            ),
            (
                "surface_container_low / secondary (focus ring)",
                scheme.surface_container_low,
                scheme.secondary,
            ),
            (
                "surface / outline (field border)",
                scheme.surface,
                scheme.outline,
            ),
            (
                "surface / error (error border)",
                scheme.surface,
                scheme.error,
            ),
            (
                "surface / primary (focus border)",
                scheme.surface,
                scheme.primary,
            ),
        ];
        for (pair_name, bg, fg) in non_text_pairs {
            let ratio = bg.contrast_ratio(fg);
            assert!(
                ratio >= 3.0,
                "{label} theme non-text pair {pair_name} contrast {ratio:.2} < 3.0"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// CSS freshness, theme generation & JS custom elements checks
// ---------------------------------------------------------------------------

#[test]
fn css_assets_are_fresh_and_hashes_are_deterministic() {
    assert_eq!(
        TOKENS_CSS,
        generate_tokens_css(),
        "tokens.css is stale; run `cargo xtask material-css`"
    );
    assert_eq!(
        COMBINED_CSS,
        generate_combined_css(),
        "surface-material.css is stale; run `cargo xtask material-css`"
    );
    assert!(COMBINED_CSS.contains(VERSION));
    assert!(COMBINED_CSS.contains("@layer surface-material"));
    assert!(COMBINED_CSS.contains("light-dark("));
    assert!(COMBINED_CSS.contains("color-mix("));
    assert!(COMBINED_CSS.contains("prefers-contrast: more"));
    assert!(COMBINED_CSS.contains("forced-colors: active"));
    assert!(COMBINED_CSS.contains("prefers-reduced-motion: reduce"));

    let file_names: Vec<&str> = CSS_FILES.iter().map(|f| f.name).collect();
    assert_eq!(
        file_names,
        vec![
            "tokens.css",
            "base.css",
            "button.css",
            "text-field.css",
            "card.css",
            "checkbox.css",
            "selection.css",
            "dialog.css",
            "menu.css",
            "tabs.css",
            "table.css",
            "navigation.css",
            "feedback.css",
            "icon-button.css",
            "segmented-button.css",
            "button-group.css",
            "split-button.css",
            "fab.css",
            "slider.css",
            "scroll-field.css",
            "search.css",
            "sheet.css",
            "carousel.css",
            "divider.css",
            "list.css",
            "tooltip.css",
            "nav-bar.css",
            "toolbar.css",
            "progress.css",
            "date-picker.css",
            "time-picker.css",
        ]
    );

    assert_eq!(COMBINED_CSS_HASH.len(), 16);
    assert!(COMBINED_CSS_HASH
        .bytes()
        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));

    let teal_css = theme_css_from_seed(0x006A6A);
    assert!(teal_css.contains("@layer surface-material"));
    assert!(teal_css.contains("prefers-contrast: more"));
    assert!(teal_css.contains("--md-sys-color-primary: light-dark("));
    assert_ne!(teal_css, theme_css_from_seed(0x6750A4));
}

#[test]
fn elements_js_is_strict_csp_safe_and_defines_batch1_custom_elements() {
    assert_eq!(ELEMENTS_JS_HASH.len(), 16);
    assert!(ELEMENTS_JS_HASH
        .bytes()
        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));

    assert!(ELEMENTS_JS.contains("surface-button"));
    assert!(ELEMENTS_JS.contains("surface-text-field"));
    assert!(ELEMENTS_JS.contains("surface-card"));
    assert!(ELEMENTS_JS.contains("surface-checkbox"));
    assert!(ELEMENTS_JS.contains("surface-dialog"));
    assert!(ELEMENTS_JS.contains("surface-menu"));
    assert!(ELEMENTS_JS.contains("surface-tabs"));
    assert!(ELEMENTS_JS.contains("surface-table"));
    assert!(ELEMENTS_JS.contains("surface-drawer"));
    assert!(ELEMENTS_JS.contains("surface-snackbar"));
    assert!(ELEMENTS_JS.contains("registerSurfaceElement"));
    assert!(ELEMENTS_JS.contains("data-sm-counter"));

    // Strict CSP safety: no eval, no new Function, no innerHTML, no inline style mutations.
    assert!(!ELEMENTS_JS.contains("eval("));
    assert!(!ELEMENTS_JS.contains("new Function"));
    assert!(!ELEMENTS_JS.contains("innerHTML"));
    assert!(!ELEMENTS_JS.contains(".style."));
    assert!(!ELEMENTS_JS.contains("setAttribute(\"style\""));
}

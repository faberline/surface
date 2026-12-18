//! Issue #469: zero-JS SSR Editorial Atlas HTML primitives (`SuiteBar`, `SpecGrid`, `PolicyBox`, `atlas_css`).

use surface_material_html::atlas::{
    atlas_css, policy_box, spec_grid, suite_bar, PolicyBox, SpecGrid, SpecItem, SuiteBar,
    SuiteBarItem, SuiteBarLangToggle, ATLAS_CSS,
};
use surface_material_html::{render_node, validate_nodes, validate_tree, Plain};

#[test]
fn suite_bar_renders_accessible_nav_items_and_lang_toggle() {
    let bar = SuiteBar::new("Editorial Atlas navigation")
        .item("Guides", "/guides", true)
        .item("Maps", "/maps", false)
        .lang_toggle("中文", "/zh/guides", Some("zh-Hant"));

    let node = bar
        .to_node::<Plain>()
        .expect("valid SuiteBar should build a node");
    validate_tree(&node).expect("SuiteBar tree must pass structural validation");

    let html = render_node(&node);
    assert_eq!(Some(html.clone()), bar.render());
    assert_eq!(
        suite_bar::<Plain>(&bar).map(|n| render_node(&n)),
        Some(html.clone())
    );

    assert!(
        html.starts_with("<nav class=\"vc-suite-bar\" aria-label=\"Editorial Atlas navigation\">"),
        "{html}"
    );
    assert!(html.contains("<ul class=\"vc-suite-bar__list\">"), "{html}");
    assert!(
        html.contains(
            "<a class=\"vc-suite-bar__link vc-suite-bar__link--active\" href=\"/guides\" aria-current=\"page\">Guides</a>"
        ),
        "{html}"
    );
    assert!(
        html.contains("<a class=\"vc-suite-bar__link\" href=\"/maps\">Maps</a>"),
        "{html}"
    );
    assert!(
        html.contains(
            "<a class=\"vc-suite-bar__lang\" href=\"/zh/guides\" hreflang=\"zh-Hant\">中文</a>"
        ),
        "{html}"
    );
    assert!(html.ends_with("</nav>"), "{html}");
}

#[test]
fn suite_bar_without_lang_toggle_omits_lang_link() {
    let bar = SuiteBar::new("Global bar")
        .push_item(SuiteBarItem::new("Home", "/", false))
        .push_item(SuiteBarItem::new("Archive", "/archive", true));

    let html = bar.render().expect("valid SuiteBar without lang toggle");
    assert!(!html.contains("vc-suite-bar__lang"), "{html}");
    assert!(html.contains("aria-current=\"page\""), "{html}");
}

#[test]
fn suite_bar_escapes_xss_in_text_and_attributes_and_rejects_unsafe_hrefs() {
    let bar = SuiteBar::new("Nav \"<script>alert(1)</script>\"")
        .item("<b>Guides</b> & 'Tips'", "/guides?q=<script>&x=\"1\"", true)
        .with_lang_toggle(SuiteBarLangToggle::new(
            "<img onerror=alert(1)>",
            "/zh?a=1&b='2'",
            Some("zh\" onload=\"alert(1)"),
        ));

    let node = bar
        .to_node::<Plain>()
        .expect("safe relative URLs escape cleanly");
    validate_tree(&node).expect("escaped SuiteBar must pass validation");
    let html = render_node(&node);

    assert!(!html.contains("<script>"), "{html}");
    assert!(!html.contains("<img"), "{html}");
    assert!(!html.contains("<b>Guides</b>"), "{html}");
    assert!(
        html.contains("aria-label=\"Nav &quot;&lt;script&gt;alert(1)&lt;/script&gt;&quot;\""),
        "{html}"
    );
    assert!(
        html.contains("&lt;b&gt;Guides&lt;/b&gt; &amp; &#39;Tips&#39;"),
        "{html}"
    );
    assert!(
        html.contains("href=\"/guides?q=&lt;script&gt;&amp;x=&quot;1&quot;\""),
        "{html}"
    );
    assert!(
        html.contains("hreflang=\"zh&quot; onload=&quot;alert(1)\""),
        "{html}"
    );

    // Unsafe URL schemes must be rejected outright.
    let js_item = SuiteBar::new("Nav").item("Evil", "javascript:alert(1)", false);
    assert!(js_item.to_node::<Plain>().is_none());

    let data_lang = SuiteBar::new("Nav").item("Home", "/", true).lang_toggle(
        "EN",
        "data:text/html,<script>alert(1)</script>",
        None,
    );
    assert!(data_lang.to_node::<Plain>().is_none());

    // Blank aria_label, empty items, or blank labels must be rejected.
    assert!(SuiteBar::new("   ")
        .item("Home", "/", true)
        .to_node::<Plain>()
        .is_none());
    assert!(SuiteBar::new("Nav").to_node::<Plain>().is_none());
    assert!(SuiteBar::new("Nav")
        .item(" ", "/", true)
        .to_node::<Plain>()
        .is_none());
    assert!(SuiteBar::new("Nav")
        .item("Home", "/", true)
        .lang_toggle("  ", "/en", None)
        .to_node::<Plain>()
        .is_none());
}

#[test]
fn spec_grid_renders_semantic_dl_with_optional_warning_highlight() {
    let grid = SpecGrid::new()
        .aria_label("Entry specifications")
        .item("Hours", "09:00–17:00")
        .warning_item("Last Entry", "16:15 strict cutoff")
        .push(SpecItem::new("Fee", "NT$ 350"));

    let node = grid
        .to_node::<Plain>()
        .expect("valid SpecGrid should build a node");
    validate_tree(&node).expect("SpecGrid tree must pass structural validation");

    let html = render_node(&node);
    assert_eq!(Some(html.clone()), grid.render());
    assert_eq!(
        spec_grid::<Plain>(&grid).map(|n| render_node(&n)),
        Some(html.clone())
    );

    assert!(
        html.starts_with("<dl class=\"vc-spec-grid\" aria-label=\"Entry specifications\">"),
        "{html}"
    );
    assert!(
        html.contains(
            "<div class=\"vc-spec-grid__row\"><dt class=\"vc-spec-grid__term\">Hours</dt><dd class=\"vc-spec-grid__detail\">09:00–17:00</dd></div>"
        ),
        "{html}"
    );
    assert!(
        html.contains(
            "<div class=\"vc-spec-grid__row vc-spec-grid__row--warning\" data-vc-tone=\"warning\"><dt class=\"vc-spec-grid__term\">Last Entry</dt><dd class=\"vc-spec-grid__detail\">16:15 strict cutoff</dd></div>"
        ),
        "{html}"
    );
    assert!(html.ends_with("</dl>"), "{html}");
}

#[test]
fn spec_grid_escapes_xss_and_rejects_invalid_inputs() {
    let grid = SpecGrid::new()
        .aria_label("Specs \"<svg>\"")
        .item("<dt>Key</dt>", "A & B < 'C'");

    let html = grid.render().expect("escaped SpecGrid should render");
    assert!(!html.contains("<svg>"), "{html}");
    assert!(html.contains("&lt;dt&gt;Key&lt;/dt&gt;"), "{html}");
    assert!(html.contains("A &amp; B &lt; &#39;C&#39;"), "{html}");

    // Empty grid or blank fields must be rejected.
    assert!(SpecGrid::new().to_node::<Plain>().is_none());
    assert!(SpecGrid::new()
        .item(" ", "val")
        .to_node::<Plain>()
        .is_none());
    assert!(SpecGrid::new().item("key", "").to_node::<Plain>().is_none());
    assert!(SpecGrid::new()
        .aria_label("   ")
        .item("key", "val")
        .to_node::<Plain>()
        .is_none());
}

#[test]
fn policy_box_renders_aside_callout_with_verified_date_and_rules() {
    let policy = PolicyBox::new(
        "Timed Entry & Queue Rules",
        "Advance online reservation is required on weekends.",
        "2026-12-18",
    )
    .rule("Doors open 15 minutes before the booked slot.")
    .rule("Late arrivals beyond 20 minutes forfeit priority queue access.");

    let node = policy
        .to_node::<Plain>()
        .expect("valid PolicyBox should build a node");
    validate_tree(&node).expect("PolicyBox tree must pass structural validation");

    let html = render_node(&node);
    assert_eq!(Some(html.clone()), policy.render());
    assert_eq!(
        policy_box::<Plain>(&policy).map(|n| render_node(&n)),
        Some(html.clone())
    );

    assert!(
        html.starts_with(
            "<aside class=\"vc-policy-box\" aria-label=\"Timed Entry &amp; Queue Rules\">"
        ),
        "{html}"
    );
    assert!(
        html.contains("<h3 class=\"vc-policy-box__title\">Timed Entry &amp; Queue Rules</h3>"),
        "{html}"
    );
    assert!(
        html.contains(
            "<time class=\"vc-policy-box__verified\" datetime=\"2026-12-18\">Verified: 2026-12-18</time>"
        ),
        "{html}"
    );
    assert!(
        html.contains(
            "<p class=\"vc-policy-box__body\">Advance online reservation is required on weekends.</p>"
        ),
        "{html}"
    );
    assert!(
        html.contains("<ul class=\"vc-policy-box__rules\">"),
        "{html}"
    );
    assert!(
        html.contains(
            "<li class=\"vc-policy-box__rule\">Doors open 15 minutes before the booked slot.</li>"
        ),
        "{html}"
    );
    assert!(html.ends_with("</aside>"), "{html}");
}

#[test]
fn policy_box_supports_custom_verified_label_escapes_xss_and_rejects_blanks() {
    let policy = PolicyBox::new(
        "Booking <script>alert(1)</script>",
        "Bring ID & \"confirmation\"",
        "2026-12-18\" onclick=\"x",
    )
    .verified_label("已查核");

    let node = policy.to_node::<Plain>().expect("valid PolicyBox");
    validate_tree(&node).expect("PolicyBox must pass validation");
    let html = render_node(&node);

    assert!(!html.contains("<script>"), "{html}");
    assert!(!html.contains("<ul"), "{html}");
    assert!(
        html.contains("datetime=\"2026-12-18&quot; onclick=&quot;x\""),
        "{html}"
    );
    assert!(html.contains("已查核: 2026-12-18&quot;"), "{html}");

    assert!(PolicyBox::new("", "body", "2026-12-18")
        .to_node::<Plain>()
        .is_none());
    assert!(PolicyBox::new("title", "   ", "2026-12-18")
        .to_node::<Plain>()
        .is_none());
    assert!(PolicyBox::new("title", "body", "")
        .to_node::<Plain>()
        .is_none());
    assert!(PolicyBox::new("title", "body", "2026-12-18")
        .verified_label(" ")
        .to_node::<Plain>()
        .is_none());
    assert!(PolicyBox::new("title", "body", "2026-12-18")
        .rule("   ")
        .to_node::<Plain>()
        .is_none());
}

#[test]
fn atlas_css_is_scoped_custom_property_based_and_csp_safe() {
    let css = atlas_css();
    assert_eq!(css, ATLAS_CSS);
    assert!(!css.trim().is_empty());

    for selector in [
        ".vc-suite-bar",
        ".vc-suite-bar__list",
        ".vc-suite-bar__link",
        ".vc-suite-bar__link--active",
        ".vc-suite-bar__lang",
        ".vc-spec-grid",
        ".vc-spec-grid__row",
        ".vc-spec-grid__row--warning",
        ".vc-spec-grid__term",
        ".vc-spec-grid__detail",
        ".vc-policy-box",
        ".vc-policy-box__header",
        ".vc-policy-box__title",
        ".vc-policy-box__verified",
        ".vc-policy-box__body",
        ".vc-policy-box__rules",
    ] {
        assert!(
            css.contains(selector),
            "atlas_css missing selector {selector}"
        );
    }

    assert!(
        css.contains("--vc-"),
        "atlas_css must use --vc-* custom properties"
    );
    assert!(
        css.contains("prefers-reduced-motion"),
        "atlas_css must respect prefers-reduced-motion"
    );
    assert!(!css.contains("url("), "atlas_css must stay CSP-safe");
    assert!(!css.contains("expression("), "atlas_css must stay CSP-safe");
    assert!(
        !css.contains("@import"),
        "atlas_css must stay self-contained"
    );
}

#[test]
fn composed_atlas_primitives_pass_validate_nodes() {
    let nodes = vec![
        SuiteBar::new("Atlas Bar")
            .item("Overview", "/overview", true)
            .item("Transit", "/transit", false)
            .lang_toggle("EN", "/en/overview", Some("en"))
            .to_node::<Plain>()
            .unwrap(),
        SpecGrid::new()
            .item("Access", "MRT Red Line")
            .warning_item("Peak Queue", "45–60 min on holidays")
            .to_node::<Plain>()
            .unwrap(),
        PolicyBox::new("Queue Policy", "Tickets close 30 min prior.", "2026-12-18")
            .to_node::<Plain>()
            .unwrap(),
    ];

    validate_nodes(&nodes).expect("composed atlas page must pass structural validation");
}

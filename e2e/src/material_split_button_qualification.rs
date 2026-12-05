//! Trusted input and host colors for the Material split button.

use anyhow::{Context, Result};
use serde_json::{json, Value};

use super::{
    click,
    material_list_corners::{distance, freeze, reduced_motion, tick},
    material_time_input::{
        ax, ax_property, ax_tree, bounds, focus_projected, focused, resize, Raster,
    },
    material_web_contrast::{contrast, media_scheme, palette_with_disabled, Blend},
    state, until,
};
use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::ime::find_node;
use crate::{check, check_eq, Env};

pub(super) const STEPS: [&str; 2] = ["M498", "M499"];

const MAIN: &str = "split-track-leading";
const TRAILING: &str = "split-track-trailing";
const MAIN_FACE: &str = "split-track-leading-face";
const TRAILING_FACE: &str = "split-track-trailing-face";
const MAIN_LABEL: &str = "split-track-label";
const TRAILING_CHEVRON: &str = "split-track-chevron";
const MENU: &str = "split-track-menu";
const MENU_ITEM: &str = "split-menu-item-0";
const DISABLE_MAIN: &str = "split-disable-main";
const DISABLE_TRAILING: &str = "split-disable-options";
const MENU_NAME: &str = "匯出格式";
const TRAILING_NAME: &str = "匯出選項";
type Rect = [f64; 4];
type Rgb = [u8; 3];

fn part(id: &str, suffix: &str) -> String {
    format!("{id}-{suffix}")
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 0.8
}

fn center([x, y, w, h]: Rect) -> [f64; 2] {
    [x + w / 2., y + h / 2.]
}

fn over(backdrop: Rgb, color: [u8; 4]) -> Rgb {
    Blend::ByteSpace.over(backdrop, color)
}

fn rgba(value: &Value) -> Result<[u8; 4]> {
    serde_json::from_value(value.clone()).context("expected measured RGBA color")
}

fn rgb([r, g, b, _]: [u8; 4]) -> Rgb {
    [r, g, b]
}

fn css_role(css: &Value, pair: &str, role: &str) -> Result<[u8; 4]> {
    rgba(&css["pairs"][pair][role]).with_context(|| format!("CSS {pair}.{role}"))
}

fn style_color(dom: &Value, id: &str, key: &str) -> Result<[u8; 4]> {
    rgba(&find_node(dom, id)?["style"][key]).with_context(|| format!("{id} style {key}"))
}

fn contour_color(dom: &Value, id: &str) -> Result<[u8; 4]> {
    rgba(&find_node(dom, id)?["fill_contour"]["color"])
        .with_context(|| format!("{id} contour color"))
}

async fn capture(env: &Env, tab: &Tab, name: &str) -> Result<Raster> {
    tab.settle().await?;
    let path = env.artifact(&format!("material-split-button-qualification-{name}.png"));
    tab.screenshot(&path).await?;
    Raster::read(tab, path).await
}

async fn ax_named(tab: &Tab, role: &str, name: &str) -> Result<Value> {
    let tree = ax_tree(tab).await?;
    Ok(ax(&tree, role, name)?.clone())
}

async fn ready(tab: &Tab, predicate: &str) -> Result<Value> {
    until(tab, &format!("(d => {predicate})(s.split_button)")).await?;
    tab.settle().await?;
    Ok(state(tab).await?["split_button"].clone())
}

async fn open(tab: &Tab, url: &str) -> Result<Value> {
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 1100, 880).await?;
    click(tab, "section-1").await?;
    until(tab, "s.section === 1").await?;
    click(tab, "split-demo-show").await?;
    ready(tab, "d.open && !d.menu_open").await
}

async fn reduced(tab: &Tab, enabled: bool) -> Result<()> {
    reduced_motion(tab, enabled).await?;
    ready(tab, &format!("d.reduced_motion === {enabled}")).await?;
    Ok(())
}

async fn css(tab: &Tab, scheme: &str) -> Result<Value> {
    media_scheme(tab, true, false, Some(scheme)).await?;
    let appearance = contrast(tab, "forced").await?;
    palette_with_disabled(tab, &appearance).await
}

fn assert_color(actual: Rgb, expected: Rgb, tolerance: u16, what: &str) -> Result<()> {
    check!(
        distance(actual, expected) <= tolerance,
        "{what}: actual {actual:?}, expected {expected:?}"
    );
    Ok(())
}

async fn pointer_trace(tab: &Tab) -> Result<Value> {
    tab.eval("window.splitQualificationPointer").await
}

async fn trace_setup(tab: &Tab) -> Result<()> {
    tab.eval(
        r#"(() => {
          window.splitQualificationPointer = [];
          const surface = document.getElementById('surface');
          for (const kind of ['pointerdown','pointerup','pointercancel','gotpointercapture','lostpointercapture']) {
            surface.addEventListener(kind, e => window.splitQualificationPointer.push({
              kind, trusted:e.isTrusted, pointerType:e.pointerType, pointerId:e.pointerId
            }), {capture:true,passive:true});
          }
        })()"#,
    )
    .await?;
    Ok(())
}

async fn ripple_half(env: &Env, tab: &Tab, id: &str, face: &str, tag: &str) -> Result<Value> {
    let face_rect = bounds(tab, face).await?;
    // Keep the probes in the blank top band. The centered icon and label sit
    // lower in the face and their glyph pixels can cover the ripple.
    let sample_y = face_rect[1] + 8.0;
    let near_point = [face_rect[0] + face_rect[2] * 0.24, sample_y];
    let far_point = [face_rect[0] + face_rect[2] * 0.78, sample_y];
    let canvas = tab.canvas_box().await?;
    tab.mouse_move(canvas[0] + near_point[0], canvas[1] + near_point[1])
        .await?;
    tab.settle().await?;
    let baseline = capture(env, tab, &format!("{tag}-hover")).await?;
    let _baseline_near = baseline.sample(near_point[0], near_point[1])?;
    let _baseline_far = baseline.sample(far_point[0], far_point[1])?;
    freeze(tab).await?;
    let before = state(tab).await?["split_button"].clone();
    let trace_before = pointer_trace(tab).await?;
    tab.mouse_down().await?;
    tab.wait_for(&format!(
        "JSON.parse(window.gallery.export_dom()).interaction.pressed === {}",
        js(id)
    ))
    .await?;
    let held = state(tab).await?["split_button"].clone();
    check_eq!(
        held["primary_count"],
        before["primary_count"],
        "{id} does not activate before pointer release"
    );
    check_eq!(
        held["command_counts"],
        before["command_counts"],
        "{id} does not dispatch a menu command while held"
    );
    check_eq!(
        held["menu_open"],
        json!(false),
        "{id} does not open the menu before pointer release"
    );
    let first = capture(env, tab, &format!("{tag}-pressed-start")).await?;
    tick(tab, 48).await?;
    let partial = capture(env, tab, &format!("{tag}-pressed-partial")).await?;
    let first_near = first.sample(near_point[0], near_point[1])?;
    let first_far = first.sample(far_point[0], far_point[1])?;
    let partial_near = partial.sample(near_point[0], near_point[1])?;
    let partial_far = partial.sample(far_point[0], far_point[1])?;
    check!(
        distance(first_near, partial_near) >= 5,
        "{id} has a visible live ripple at its trusted pointer point"
    );
    check!(
        distance(first_far, partial_far) <= 6,
        "{id} ripple is still spatially limited at 48 ms"
    );
    check!(
        distance(first_near, partial_near) >= 2,
        "{id} ripple advances between captured frames"
    );
    let pointer = pointer_trace(tab).await?;
    let trace_start = trace_before.as_array().map_or(0, Vec::len);
    check!(
        pointer
            .as_array()
            .is_some_and(|events| events
                .iter()
                .skip(trace_start)
                .any(|event| event["kind"] == "pointerdown"
                    && event["trusted"] == true
                    && event["pointerType"] == "mouse")),
        "{id} ripple follows a trusted native mouse pointerdown"
    );
    Ok(
        json!({"id":id,"face":face_rect,"near":near_point,"far":far_point,"held":held,
        "baseline_hover":[_baseline_near,_baseline_far],"pressed_start":[first_near,first_far],
        "partial":[partial_near,partial_far],"trace":pointer}),
    )
}

async fn released_once(tab: &Tab, action: &str) -> Result<Value> {
    let before = state(tab).await?["split_button"].clone();
    let trace_before = pointer_trace(tab).await?;
    tab.mouse_up().await?;
    let after = if action == "primary" {
        ready(
            tab,
            &format!(
                "d.primary_count === {}",
                before["primary_count"].as_u64().unwrap_or(0) + 1
            ),
        )
        .await?
    } else {
        ready(tab, "d.menu_open").await?
    };
    if action == "primary" {
        check_eq!(
            after["menu_open"],
            json!(false),
            "primary release does not open options"
        );
        check_eq!(
            after["primary_count"],
            json!(before["primary_count"].as_u64().unwrap_or(0) + 1),
            "primary release invokes once"
        );
    } else {
        check_eq!(
            after["primary_count"],
            before["primary_count"],
            "trailing release does not invoke primary"
        );
    }
    let pointer = pointer_trace(tab).await?;
    let trace_start = trace_before.as_array().map_or(0, Vec::len);
    check!(
        pointer
            .as_array()
            .is_some_and(|events| events
                .iter()
                .skip(trace_start)
                .any(|event| event["kind"] == "pointerup"
                    && event["trusted"] == true
                    && event["pointerType"] == "mouse")),
        "{action} release is a trusted browser pointerup"
    );
    Ok(json!({"before":before,"after":after,"pointer":pointer}))
}

async fn motion_case(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step(STEPS[0], "Both split halves show advancing trusted pointer ripples, cancel safely, and activate only on release");
    let initial = open(tab, url).await?;
    reduced(tab, false).await?;
    trace_setup(tab).await?;
    freeze(tab).await?;
    let main = ripple_half(env, tab, MAIN, MAIN_FACE, "main").await?;
    released_once(tab, "primary").await?;
    let after_main = state(tab).await?["split_button"].clone();
    check_eq!(
        after_main["primary_count"],
        json!(initial["primary_count"].as_u64().unwrap_or(0) + 1),
        "only the leading face dispatches primary"
    );
    check_eq!(
        after_main["menu_open"],
        json!(false),
        "leading release keeps menu closed"
    );

    // A real emulated touch cancel exercises cancellation and the browser's
    // pointer-capture teardown without synthesizing a tap or app action.
    let trail_rect = bounds(tab, TRAILING).await?;
    let [tx, ty] = center(trail_rect);
    let canvas = tab.canvas_box().await?;
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":true,"maxTouchPoints":1}),
    )
    .await?;
    let touch = json!({"x":canvas[0] + tx,"y":canvas[1] + ty,"id":7});
    tab.cdp(
        "Input.dispatchTouchEvent",
        json!({"type":"touchStart","touchPoints":[touch]}),
    )
    .await?;
    tab.wait_for(&format!(
        "JSON.parse(window.gallery.export_dom()).interaction.pressed === {}",
        js(TRAILING)
    ))
    .await?;
    tick(tab, 48).await?;
    let canceled_raster = capture(env, tab, "trailing-before-cancel").await?;
    let canceled_pixel = canceled_raster.sample(tx, ty)?;
    tab.cdp(
        "Input.dispatchTouchEvent",
        json!({"type":"touchCancel","touchPoints":[]}),
    )
    .await?;
    tab.wait_for("JSON.parse(window.gallery.export_dom()).interaction.pressed === null")
        .await?;
    let cancel_trace = pointer_trace(tab).await?;
    check!(
        cancel_trace.as_array().is_some_and(|events| events
            .iter()
            .any(|event| event["kind"] == "pointercancel"
                && event["trusted"] == true
                && event["pointerType"] == "touch")),
        "browser delivered trusted pointercancel for the trailing hold"
    );
    check!(
        cancel_trace.as_array().is_some_and(|events| events
            .iter()
            .any(|event| event["kind"] == "lostpointercapture" && event["trusted"] == true)),
        "cancel released native pointer capture"
    );
    tab.cdp(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":false}),
    )
    .await?;
    let after_cancel = state(tab).await?["split_button"].clone();
    check_eq!(
        after_cancel["menu_open"],
        json!(false),
        "cancel does not open the menu"
    );
    check_eq!(
        after_cancel["primary_count"],
        after_main["primary_count"],
        "cancel does not cross-dispatch primary"
    );

    // Now use trusted mouse down/up on the trailing half to open exactly once.
    let trailing = ripple_half(env, tab, TRAILING, TRAILING_FACE, "trailing").await?;
    let toggle_before = state(tab).await?["split_button"].clone();
    tab.mouse_up().await?;
    let opened = ready(tab, "d.menu_open").await?;
    check_eq!(
        opened["primary_count"],
        after_main["primary_count"],
        "trailing release never dispatches the primary action"
    );
    let menu = bounds(tab, MENU).await?;
    check!(
        menu[2] > 0. && menu[3] > 0.,
        "released trailing half opens the menu"
    );
    tab.press("Escape").await?;
    let closed = ready(tab, "!d.menu_open").await?;
    check_eq!(
        closed["command_counts"],
        toggle_before["command_counts"],
        "Escape closes without dispatching a menu command"
    );

    reduced(tab, true).await?;
    focus_projected(tab, TRAILING).await?;
    tab.press("Enter").await?;
    let reduced_open = ready(tab, "d.menu_open && d.angle === 180").await?;
    let reduced_image = capture(env, tab, "reduced-open-static").await?;
    let open_colors = reduced_image.colors(bounds(tab, TRAILING_FACE).await?)?;
    tab.press("Escape").await?;
    let reduced_closed = ready(tab, "!d.menu_open && d.angle === 0").await?;
    let reduced_end = capture(env, tab, "reduced-closed-static").await?;
    let closed_colors = reduced_end.colors(bounds(tab, TRAILING_FACE).await?)?;
    check!(
        !open_colors.is_empty() && !closed_colors.is_empty() && open_colors != closed_colors,
        "Reduce Motion renders distinct stable open and closed face pixels"
    );
    Ok(
        json!({"initial":initial,"main_ripple":main,"trailing_ripple":trailing,
        "cancel":{"pixel":canceled_pixel,"trace":cancel_trace,"state":after_cancel},
        "open":opened,"closed":closed,"reduce_motion":{"open":reduced_open,"closed":reduced_closed}}),
    )
}

async fn system_colors(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    step(STEPS[1], "Forced colors preserve ButtonFace actions and paint a Canvas popup in compact dark RTL layout");
    open(tab, url).await?;
    click(tab, "split-theme").await?;
    until(tab, "s.dark").await?;
    click(tab, "split-rtl").await?;
    ready(tab, "d.rtl").await?;
    click(tab, "split-large-text").await?;
    ready(tab, "d.text_scale === 2").await?;
    resize(tab, 320, 620).await?;
    reduced(tab, true).await?;
    let baseline = ready(tab, "d.open && !d.menu_open").await?;
    let baseline_faces = [
        bounds(tab, MAIN_FACE).await?,
        bounds(tab, TRAILING_FACE).await?,
    ];
    check!(
        baseline_faces
            .iter()
            .all(|rect| rect[2] >= 48. && rect[3] >= 48.),
        "both compact split targets remain usable"
    );
    let css = css(tab, "dark").await?;
    let canvas = css_role(&css, "canvas", "background")?;
    let canvas_text = css_role(&css, "canvas", "foreground")?;
    let button_face = css_role(&css, "button", "background")?;
    let button_text = css_role(&css, "button", "foreground")?;
    let gray = rgba(&css["disabled_text"]["rgba"])?;
    let forced_dom = tab.eval_json("window.gallery.export_dom()").await?;
    check_eq!(
        style_color(&forced_dom, MAIN_FACE, "background")?,
        button_face,
        "leading action keeps ButtonFace"
    );
    check_eq!(
        style_color(&forced_dom, TRAILING_FACE, "background")?,
        button_face,
        "trailing action keeps ButtonFace"
    );
    check_eq!(
        style_color(&forced_dom, MAIN_LABEL, "foreground")?,
        button_text,
        "leading label uses ButtonText"
    );
    let forced_faces = [
        bounds(tab, MAIN_FACE).await?,
        bounds(tab, TRAILING_FACE).await?,
    ];
    check!(
        forced_faces
            .iter()
            .zip(baseline_faces.iter())
            .all(|(a, b)| a.iter().zip(b).all(|(x, y)| near(*x, *y))),
        "forced colors keep exact compact face geometry"
    );

    focus_projected(tab, TRAILING).await?;
    focused(tab, TRAILING).await?;
    let trigger_ax = ax_named(tab, "button", TRAILING_NAME).await?;
    let closed_face = bounds(tab, TRAILING_FACE).await?;
    let focus_rect = bounds(tab, &part(TRAILING, "focus-ring")).await?;
    let gap = focus_rect[0] - closed_face[0];
    check!(
        near(gap, -5.)
            || near(
                focus_rect[0] + focus_rect[2],
                closed_face[0] + closed_face[2] + 5.
            ),
        "CanvasText focus outline keeps its 5 dp separation"
    );
    let focus_image = capture(env, tab, "forced-focus-closed").await?;
    check!(
        focus_image
            .colors(focus_rect)?
            .get(&rgb(canvas_text))
            .copied()
            .unwrap_or(0)
            > 4,
        "focused trailing action raster contains CanvasText"
    );
    tab.press("Enter").await?;
    let opened = ready(tab, "d.menu_open").await?;
    let menu_ax = ax_named(tab, "menu", MENU_NAME).await?;
    let open_dom = tab.eval_json("window.gallery.export_dom()").await?;
    let expanded = find_node(&open_dom, TRAILING)?.clone();
    check_eq!(
        expanded["expanded"],
        json!(true),
        "trailing AX state exposes expanded menu"
    );
    check_eq!(
        style_color(&open_dom, TRAILING_FACE, "background")?,
        button_face,
        "expanded trailing half retains ButtonFace"
    );
    check_eq!(
        contour_color(&open_dom, TRAILING_CHEVRON)?,
        button_text,
        "expanded trailing chevron retains ButtonText"
    );
    check_eq!(
        style_color(&open_dom, MENU, "background")?,
        canvas,
        "popup face uses measured Canvas"
    );
    check_eq!(
        style_color(&open_dom, MENU, "border_color")?,
        canvas_text,
        "popup edge uses measured CanvasText"
    );
    let open_layer = style_color(&open_dom, &part(TRAILING_FACE, "open-layer"), "background")?;
    check_eq!(
        open_layer,
        [button_text[0], button_text[1], button_text[2], 26],
        "expanded trailing overlay keeps the authored 10 percent ButtonText layer"
    );
    let composite = over(rgb(button_face), open_layer);
    let open_face = bounds(tab, TRAILING_FACE).await?;
    let open_image = capture(env, tab, "forced-open").await?;
    let sample = open_image.sample(
        open_face[0] + open_face[2] * 0.22,
        open_face[1] + open_face[3] * 0.72,
    )?;
    assert_color(
        sample,
        composite,
        8,
        "open face is ButtonFace composited with the measured state layer",
    )?;
    let menu_rect = bounds(tab, MENU).await?;
    check!(
        menu_rect[0] >= 0.
            && menu_rect[1] >= 4.
            && menu_rect[0] + menu_rect[2] <= 320.
            && menu_rect[1] + menu_rect[3] + 4. <= 620.,
        "compact popup and shadow probes stay inside the viewport"
    );
    let menu_pixel = open_image.sample(
        menu_rect[0] + menu_rect[2] - 18.,
        menu_rect[1] + menu_rect[3] - 18.,
    )?;
    assert_color(
        menu_pixel,
        rgb(canvas),
        8,
        "WebGPU popup interior paints Canvas",
    )?;
    let center_x = menu_rect[0] + menu_rect[2] / 2.;
    for y in [menu_rect[1] - 3., menu_rect[1] + menu_rect[3] + 3.] {
        assert_color(
            open_image.sample(center_x, y)?,
            focus_image.sample(center_x, y)?,
            4,
            "Canvas popup leaves the same surrounding pixels after opening",
        )?;
    }
    check_eq!(
        ax_property(&trigger_ax, "expanded"),
        Some(&json!(false)),
        "pre-open AX snapshot was collapsed"
    );
    focused(tab, MENU_ITEM).await?;
    let item_ax = ax_named(tab, "menuitem", "PDF").await?;
    check_eq!(
        ax_property(&item_ax, "focused"),
        Some(&json!(true)),
        "first menu command receives keyboard focus"
    );
    tab.press("Escape").await?;
    ready(tab, "!d.menu_open").await?;
    focused(tab, TRAILING).await?;
    let collapsed_ax = ax_named(tab, "button", TRAILING_NAME).await?;
    check_eq!(
        ax_property(&collapsed_ax, "expanded"),
        Some(&json!(false)),
        "Escape restores focus and collapsed AX state"
    );
    click(tab, DISABLE_MAIN).await?;
    ready(tab, "d.leading_disabled").await?;
    let disabled_dom = tab.eval_json("window.gallery.export_dom()").await?;
    check_eq!(
        style_color(&disabled_dom, MAIN_FACE, "background")?,
        canvas,
        "disabled leading face uses Canvas"
    );
    check_eq!(
        style_color(&disabled_dom, MAIN_LABEL, "foreground")?,
        gray,
        "disabled leading label uses GrayText"
    );
    let disabled_image = capture(env, tab, "forced-disabled-main").await?;
    let disabled_face = bounds(tab, MAIN_FACE).await?;
    let content = bounds(tab, "split-track-leading-content").await?;
    assert_color(
        disabled_image.sample(
            disabled_face[0] + disabled_face[2] / 2.,
            (disabled_face[1] + content[1]) / 2.,
        )?,
        rgb(canvas),
        8,
        "disabled face raster paints Canvas",
    )?;
    let disabled_main_ax = ax_named(tab, "button", "匯出報告").await?;
    check_eq!(
        ax_property(&disabled_main_ax, "disabled"),
        Some(&json!(true)),
        "Chrome AX exposes disabled primary half"
    );

    let close_state = state(tab).await?["split_button"].clone();
    check_eq!(
        close_state["menu_open"],
        json!(false),
        "Escape leaves menu closed"
    );
    click(tab, DISABLE_MAIN).await?;
    ready(tab, "!d.leading_disabled").await?;
    click(tab, DISABLE_TRAILING).await?;
    ready(tab, "d.trailing_disabled").await?;
    let disabled_trailing_dom = tab.eval_json("window.gallery.export_dom()").await?;
    check_eq!(
        style_color(&disabled_trailing_dom, TRAILING_FACE, "background")?,
        canvas,
        "disabled trailing face uses Canvas"
    );
    check_eq!(
        contour_color(&disabled_trailing_dom, TRAILING_CHEVRON)?,
        gray,
        "disabled trailing chevron uses GrayText"
    );
    let disabled_trailing_ax = ax_named(tab, "button", TRAILING_NAME).await?;
    check_eq!(
        ax_property(&disabled_trailing_ax, "disabled"),
        Some(&json!(true)),
        "Chrome AX exposes disabled trailing half"
    );
    let disabled_trailing_image = capture(env, tab, "forced-disabled-trailing").await?;
    let trailing_face = bounds(tab, TRAILING_FACE).await?;
    assert_color(
        disabled_trailing_image.sample(
            trailing_face[0] + trailing_face[2] * 0.2,
            trailing_face[1] + trailing_face[3] * 0.72,
        )?,
        rgb(canvas),
        8,
        "disabled trailing face raster paints Canvas",
    )?;
    click(tab, DISABLE_TRAILING).await?;
    ready(tab, "!d.trailing_disabled").await?;

    media_scheme(tab, false, false, Some("dark")).await?;
    let normal = contrast(tab, "normal").await?;
    let normal_dom = tab.eval_json("window.gallery.export_dom()").await?;
    check_eq!(
        style_color(&normal_dom, MAIN_FACE, "background")?,
        rgba(&normal["theme"]["primary"])?,
        "normal restore returns theme face colors"
    );
    let restored_faces = [
        bounds(tab, MAIN_FACE).await?,
        bounds(tab, TRAILING_FACE).await?,
    ];
    check!(
        restored_faces
            .iter()
            .zip(forced_faces.iter())
            .all(|(a, b)| a.iter().zip(b).all(|(x, y)| near(*x, *y))),
        "normal restore preserves split geometry"
    );
    let normal_image = capture(env, tab, "normal-restored").await?;
    Ok(
        json!({"baseline":baseline,"css":css,"trigger_ax":trigger_ax,"menu_ax":menu_ax,
        "opened":opened,"item_ax":item_ax,"collapsed_ax":collapsed_ax,"button_layer":open_layer,"open_face_sample":sample,
        "menu_pixel":menu_pixel,"disabled_trailing_pixel":disabled_trailing_image.sample(trailing_face[0]+trailing_face[2]*0.2,trailing_face[1]+trailing_face[3]*0.72)?,
        "focus_gap":gap,"disabled":disabled_dom,"disabled_ax":disabled_main_ax,
        "disabled_trailing":disabled_trailing_dom,"disabled_trailing_ax":disabled_trailing_ax,
        "normal":normal,"faces":restored_faces,
        "normal_pixel":normal_image.sample(restored_faces[0][0]+restored_faces[0][2]*0.7,restored_faces[0][1]+restored_faces[0][3]*0.72)?}),
    )
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(1100, 924, 2.).await?;
    let result: Result<()> = async {
        let motion = motion_case(env, &tab, url).await?;
        let colors = system_colors(env, &tab, url).await?;
        check!(tab.errors().is_empty(), "split button browser errors: {:?}", tab.errors());
        env.write_json("browser-material-split-button-qualification.json", &json!({"browser":chrome.version,"motion":motion,"system_colors":colors,"errors":tab.errors()}))?;
        Ok(())
    }.await;
    if let Err(error) = &result {
        let _ = env.write_json("material-split-button-qualification-failure.json", &json!({"error":format!("{error:#}"),"state":state(&tab).await.ok(),"dom":tab.eval_json("window.gallery.export_dom()").await.ok()}));
        let _ = tab
            .screenshot(&env.artifact("material-split-button-qualification-failure.png"))
            .await;
    }
    result
}

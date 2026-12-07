//! Basic, alert and responsive full-screen dialogs through the real Chrome host.

use anyhow::{Context, Result};
use serde_json::{json, Value};

use super::material_time_input::{
    activate, ax, ax_property, ax_tree, bounds, contains, focus_projected, focused, projected,
    resize, Raster,
};
use super::{click, point, state, until};
use crate::browser::{js, Chrome, Tab};
use crate::check::step;
use crate::{check, check_eq, Env};

#[path = "material_dialog_motion.rs"]
mod motion;
#[path = "material_dialog_transform.rs"]
mod transform;

const SHOW: &str = "dialog-demo-show";
const BASIC: &str = "dialog-demo-basic";
const ALERT: &str = "dialog-demo-alert";
const EDIT: &str = "dialog-demo-edit";
const DISCARD: &str = "dialog-demo-discard";
const EDITOR: &str = "dialog-demo-editor";
const INPUT: &str = "document.getElementById('surface-text-input')";
const INITIAL: &str = "週末行程";
const CHANGED: &str = "秋日散步";

type Rect = [f64; 4];

async fn ready(tab: &Tab, condition: &str) -> Result<()> {
    until(tab, &format!("(d => {condition})(s.dialog_demo)")).await?;
    tab.settle().await
}

async fn route(tab: &Tab, url: &str, width: u32, height: u32) -> Result<()> {
    tab.viewport(960, 1844).await?;
    tab.goto(url).await?;
    crate::smoke::ready(tab, "gallery").await?;
    resize(tab, 960, 1800).await?;
    activate(tab, "section-2").await?;
    until(tab, "s.section === 2").await?;
    activate(tab, SHOW).await?;
    ready(tab, "d.visible && d.open === null").await?;
    resize(tab, width, height).await
}

async fn open(tab: &Tab, id: &str, kind: &str) -> Result<()> {
    activate(tab, &format!("{id}-open")).await?;
    ready(tab, &format!("d.open === {}", js(kind))).await
}

async fn tab_to(tab: &Tab, key: &str, id: &str) -> Result<()> {
    tab.press(key).await?;
    focused(tab, id).await
}

async fn dismiss(tab: &Tab, opener: &str) -> Result<()> {
    ready(tab, "d.open === null").await?;
    focused(tab, opener).await
}

async fn pointer_focus(tab: &Tab, id: &str) -> Result<()> {
    until(tab, &format!("s.focused === {}", js(id))).await?;
    tab.wait_for(&format!(
        "document.activeElement === document.getElementById('surface') || document.activeElement === {}",
        projected(id)
    )).await
}

async fn screen(env: &Env, tab: &Tab, name: &str) -> Result<()> {
    tab.settle().await?;
    tab.screenshot(&env.artifact(&format!("material-dialog-adaptive-{name}.png")))
        .await
}

async fn named_modal(tab: &Tab, id: &str, role: &str, label: &str) -> Result<Value> {
    let target = projected(id);
    tab.wait_for(&format!(
        "{target}?.getAttribute('role') === {} && {target}?.getAttribute('aria-modal') === 'true'",
        js(role)
    ))
    .await?;
    let relation = tab
        .eval(&format!(
            "(() => {{const e={target}; const heading=document.getElementById(e.getAttribute('aria-labelledby')); return {{id:heading?.dataset.surfaceId,text:heading?.textContent}};}})()"
        ))
        .await?;
    check_eq!(
        relation["text"],
        label,
        "dialog refers to its projected heading"
    );
    let tree = ax_tree(tab).await?;
    let node = ax(&tree, role, label)?;
    check_eq!(
        ax_property(node, "modal"),
        Some(&json!(true)),
        "Chrome AX marks the named dialog modal"
    );
    Ok(json!({"role":role,"name":node["name"]["value"],"heading":relation,"modal":true}))
}

async fn background_blocked(tab: &Tab) -> Result<()> {
    for id in [
        "dialog-demo-back",
        "dialog-demo-basic-open",
        "dialog-demo-alert-open",
        "dialog-demo-edit-open",
    ] {
        check_eq!(
            tab.eval(&format!("{} === null", projected(id))).await?,
            true,
            "background {id} is pruned from projected AX"
        );
    }
    Ok(())
}

async fn basic(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    route(tab, url, 960, 720).await?;
    open(tab, BASIC, "basic").await?;
    let role = named_modal(tab, BASIC, "dialog", "行程通知").await?;
    check_eq!(
        role["heading"]["id"],
        "dialog-demo-basic-heading",
        "Basic heading ID"
    );
    background_blocked(tab).await?;
    focused(tab, "dialog-demo-basic-cancel").await?;
    tab_to(tab, "Tab", "dialog-demo-basic-confirm").await?;
    tab_to(tab, "Tab", "dialog-demo-basic-cancel").await?;
    tab_to(tab, "Shift+Tab", "dialog-demo-basic-confirm").await?;
    tab_to(tab, "Tab", "dialog-demo-basic-cancel").await?;
    ready(tab, "d.opacity.basic === 1").await?;
    screen(env, tab, "basic-wide").await?;
    tab.press("Escape").await?;
    dismiss(tab, "dialog-demo-basic-open").await?;

    open(tab, BASIC, "basic").await?;
    let panel = bounds(tab, BASIC).await?;
    let [x, y, ..] = tab.canvas_box().await?;
    check!(
        panel[0] > 8. && panel[1] > 8.,
        "pointer is outside the Basic panel: {panel:?}"
    );
    tab.click(x + 4., y + 4.).await?;
    ready(tab, "d.open === null").await?;
    pointer_focus(tab, "dialog-demo-basic-open").await?;
    action_feedback(env, tab, url).await?;
    Ok(
        json!({"ax":role,"panel":panel,"tab_cycle":["cancel","confirm","cancel","confirm","cancel"],"escape_return":true,"scrim_return":true}),
    )
}

async fn action_feedback(env: &Env, tab: &Tab, url: &str) -> Result<()> {
    motion::preference(tab, true).await?;
    route(tab, url, 960, 720).await?;
    open(tab, BASIC, "basic").await?;
    tab.mouse_move(1., 1.).await?;
    tab_to(tab, "Tab", "dialog-demo-basic-confirm").await?;
    let id = "dialog-demo-basic-confirm";
    let [x, y, w, h] = bounds(tab, id).await?;
    let cx = x + w / 2.;
    let cy = y + h / 2.;
    let frame = raster(env, tab, "action-keyboard-focus").await?;
    let panel_ink = frame.sample(x - 7., cy)?;
    let ring_ink = frame.sample(x - 3.5, cy)?;
    check!(
        ring_ink != panel_ink,
        "keyboard paints the exterior action outline"
    );
    for distance in [2.5, 3.5, 4.5] {
        check_eq!(
            frame.sample(x - distance, cy)?,
            ring_ink,
            "three dp of focus ink"
        );
    }
    for distance in [0.5, 1.5, 5.5] {
        check_eq!(
            frame.sample(x - distance, cy)?,
            panel_ink,
            "focus gap and outer surface"
        );
    }
    let fill = frame.sample(cx, y + 10.)?;
    let ink = [101_u8, 85, 143]; // Primary in the Gallery's light palette.
    let blend = |alpha: u16| -> [u8; 3] {
        std::array::from_fn(|i| {
            ((u16::from(panel_ink[i]) * (255 - alpha) + u16::from(ink[i]) * alpha + 127) / 255)
                as u8
        })
    };
    let near = |a: [u8; 3], b: [u8; 3]| a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 1);
    check!(near(fill, blend(26)), "keyboard face has 10% ink: {fill:?}");
    tab_to(tab, "Tab", "dialog-demo-basic-cancel").await?;
    let at = point(tab, id).await?;
    tab.mouse_move(at.x, at.y).await?;
    let hover = raster(env, tab, "action-hover").await?;
    check!(
        near(hover.sample(cx, y + 10.)?, blend(20)),
        "hover face has 8% ink"
    );
    tab.mouse_down().await?;
    let held = raster(env, tab, "action-held-reduced").await?;
    check!(
        near(held.sample(cx, y + 10.)?, blend(26)),
        "reduced-motion hold has 10% ink"
    );
    check_eq!(
        held.sample(x - 3.5, cy)?,
        panel_ink,
        "pointer hold hides the keyboard outline"
    );
    tab.cdp(
        "Input.dispatchMouseEvent",
        json!({"type":"mouseMoved","x":at.canvas[0]+2.,"y":at.canvas[1]+2.,"buttons":1}),
    )
    .await?;
    tab.cdp("Input.dispatchMouseEvent", json!({"type":"mouseReleased","x":at.canvas[0]+2.,"y":at.canvas[1]+2.,"button":"left","buttons":0,"clickCount":1})).await?;
    tab.mouse_move(1., 1.).await?;
    ready(tab, "d.open === 'basic'").await?;
    pointer_focus(tab, id).await?;
    let canceled = raster(env, tab, "action-canceled").await?;
    check_eq!(
        canceled.sample(x - 3.5, cy)?,
        panel_ink,
        "canceled pointer has no outline"
    );
    check_eq!(
        canceled.sample(cx, y + 10.)?,
        panel_ink,
        "canceled pointer restores the resting surface"
    );
    Ok(())
}

async fn pinned_bounds(tab: &Tab) -> Result<[Rect; 4]> {
    Ok([
        bounds(tab, "dialog-demo-basic-heading").await?,
        bounds(tab, "dialog-demo-basic-body").await?,
        bounds(tab, "dialog-demo-basic-cancel").await?,
        bounds(tab, "dialog-demo-basic-confirm").await?,
    ])
}

async fn short(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    route(tab, url, 320, 400).await?;
    activate(tab, "dialog-demo-theme").await?;
    activate(tab, "dialog-demo-large-text").await?;
    until(tab, "s.dark && s.dialog_demo.text_scale === 2").await?;
    open(tab, BASIC, "basic").await?;
    let panel = bounds(tab, BASIC).await?;
    let [heading, body, cancel, confirm] = pinned_bounds(tab).await?;
    check!(
        contains([0., 0., 320., 400.], panel),
        "Basic stays within the 320×400 viewport: {panel:?}"
    );
    for target in [heading, body, cancel, confirm] {
        check!(
            contains(panel, target),
            "pinned component remains inside panel: {target:?} / {panel:?}"
        );
    }
    for target in [cancel, confirm] {
        check!(
            target[2] >= 48. && target[3] >= 48.,
            "complete 48 dp action target: {target:?}"
        );
        check!(
            body[1] + body[3] <= target[1] + 0.5,
            "actions remain below body: {target:?} / {body:?}"
        );
    }
    check!(
        heading[1] + heading[3] <= body[1] && body[3] > 0.,
        "heading stays above a nonempty scroll body"
    );
    let tail = "dialog-demo-basic-offline";
    let before = bounds(tab, tail).await?;
    check!(
        before[1] >= body[1] + body[3],
        "last description initially below body: {before:?}"
    );
    ready(tab, "d.opacity.basic === 1").await?;
    screen(env, tab, "basic-short-before").await?;

    let target = point(tab, "dialog-demo-basic-body").await?;
    tab.mouse_move(target.x, target.y).await?;
    tab.wheel(0., 1800.).await?;
    tab.wait_for(&format!(
        "window.gallery.control_bounds({})[1] < {}",
        js(tail),
        before[1] - 40.
    ))
    .await?;
    tab.settle().await?;
    let after = bounds(tab, tail).await?;
    check!(
        after[1] < body[1] + body[3] && after[1] + after[3] > body[1],
        "trusted wheel reveals the last description: {after:?} / {body:?}"
    );
    check_eq!(
        pinned_bounds(tab).await?,
        [heading, body, cancel, confirm],
        "heading, scroll frame and both action targets stay pinned"
    );
    screen(env, tab, "basic-short-after").await?;
    tab.press("Enter").await?;
    dismiss(tab, "dialog-demo-basic-open").await?;
    scroll_full_screen(env, tab, url).await?;
    Ok(
        json!({"viewport":[320,400],"dark":true,"text_scale":2,"panel":panel,"heading":heading,"body":body,"actions":[cancel,confirm],"last_content_before":before,"last_content_after":after,"pinned":true}),
    )
}

async fn scroll_full_screen(env: &Env, tab: &Tab, url: &str) -> Result<()> {
    route(tab, url, 320, 900).await?;
    activate(tab, "dialog-demo-large-text").await?;
    open(tab, EDIT, "edit").await?;
    resize(tab, 320, 300).await?;
    ready(tab, "d.presentation === 'fullscreen' && d.text_scale === 2").await?;
    let header = bounds(tab, "dialog-demo-edit-header").await?;
    let form = bounds(tab, "dialog-demo-edit-form").await?;
    let body = bounds(tab, "dialog-demo-edit-body").await?;
    let sample = |image: &Raster| image.sample(header[0] + 8., header[1] + 15.);
    let rest = sample(&raster(env, tab, "header-at-top").await?)?;
    let [x, y, ..] = tab.canvas_box().await?;
    tab.mouse_move(x + body[0] + 8., y + body[1] + body[3] - 12.)
        .await?;
    tab.wheel(0., 850.).await?;
    tab.wait_for(&format!(
        "gallery.control_bounds('dialog-demo-edit-form')[1] < {}",
        form[1] - 50.
    ))
    .await?;
    let elevated = sample(&raster(env, tab, "header-after-scroll").await?)?;
    check!(
        elevated != rest,
        "scrolled content changes the pinned header from Surface to SurfaceContainer"
    );
    check_eq!(
        bounds(tab, "dialog-demo-edit-header").await?,
        header,
        "scroll keeps the header pinned"
    );
    tab.wheel(0., -1000.).await?;
    tab.wait_for(&format!(
        "gallery.control_bounds('dialog-demo-edit-form')[1] === {}",
        form[1]
    ))
    .await?;
    check_eq!(
        sample(&raster(env, tab, "header-back-at-top").await?)?,
        rest,
        "returning to the top restores the resting Surface"
    );
    Ok(())
}

async fn alert(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    route(tab, url, 960, 720).await?;
    open(tab, ALERT, "alert").await?;
    let role = named_modal(tab, ALERT, "alertdialog", "連線中斷").await?;
    check_eq!(
        role["heading"]["id"],
        "dialog-demo-alert-heading",
        "Alert heading ID"
    );
    let tree = ax_tree(tab).await?;
    let dialog = ax(&tree, "alertdialog", "連線中斷")?;
    let description = "目前無法同步行程。請確認網路連線後再試。";
    check_eq!(
        dialog["description"]["value"],
        description,
        "Chrome AX reads the linked alert description"
    );
    ax(&tree, "button", "知道了")?;
    check!(
        ax(&tree, "button", "編輯行程").is_err(),
        "Chrome AX suppresses the background control"
    );
    background_blocked(tab).await?;
    focused(tab, "dialog-demo-alert-confirm").await?;
    tab_to(tab, "Tab", "dialog-demo-alert-confirm").await?;
    tab_to(tab, "Shift+Tab", "dialog-demo-alert-confirm").await?;
    tab.press("Escape").await?;
    ready(tab, "d.open === 'alert' && d.alerts === 0").await?;

    let panel = bounds(tab, ALERT).await?;
    let body = bounds(tab, "dialog-demo-alert-body").await?;
    let face = bounds(tab, "dialog-demo-alert-confirm").await?;
    let body_gap = face[1] + 4. - body[1] - body[3];
    let bottom_gap = panel[1] + panel[3] - (face[1] + face[3] - 4.);
    check!(
        (body_gap - 24.).abs() <= 1. && (bottom_gap - 24.).abs() <= 1.,
        "short Alert body and panel bottom each sit 24dp from the action face: {body_gap}, {bottom_gap}"
    );
    let background = point(tab, "dialog-demo-edit-open").await?;
    check!(
        background.x < background.canvas[0] + panel[0]
            || background.y < background.canvas[1] + panel[1],
        "real background button lies outside the alert"
    );
    tab.click(background.x, background.y).await?;
    ready(tab, "d.open === 'alert' && d.alerts === 0 && d.saves === 0").await?;
    pointer_focus(tab, "dialog-demo-alert-confirm").await?;
    ready(tab, "d.opacity.alert === 1").await?;
    screen(env, tab, "alert").await?;
    focus_projected(tab, "dialog-demo-alert-confirm").await?;
    tab.press("Enter").await?;
    dismiss(tab, "dialog-demo-alert-open").await?;
    ready(tab, "d.alerts === 1").await?;
    Ok(
        json!({"ax":role,"description":description,"panel":panel,"escape_blocked":true,"click_through_blocked":true,"acknowledgements":1}),
    )
}

async fn editor_focus(tab: &Tab) -> Result<()> {
    until(tab, &format!("s.focused === {}", js(EDITOR))).await?;
    tab.wait_for(&format!(
        "document.activeElement === {INPUT} && {INPUT}.getAttribute('aria-label') === '行程名稱'"
    ))
    .await?;
    tab.settle().await
}

async fn fill(tab: &Tab, value: &str) -> Result<()> {
    editor_focus(tab).await?;
    tab.shortcut("a").await?;
    tab.insert_text(value).await?;
    ready(tab, &format!("d.draft === {} && d.saves === 0", js(value))).await
}

async fn selection(tab: &Tab) -> Result<Value> {
    tab.eval(&format!(
        "(() => {{const e={INPUT}; const input=JSON.parse(window.gallery.export_dom()).text_inputs[{}]; return {{same:e===window.__dialogEditor,value:e.value,range:[e.selectionStart,e.selectionEnd],direction:e.selectionDirection,runtime:input}};}})()",
        js(EDITOR)
    )).await
}

async fn select_last_character(tab: &Tab) -> Result<Value> {
    tab.eval(&format!("window.__dialogEditor={INPUT}")).await?;
    tab.press("End").await?;
    tab.press("Shift+ArrowLeft").await?;
    tab.wait_for(&format!("{INPUT}.selectionStart === 3 && {INPUT}.selectionEnd === 4 && {INPUT}.selectionDirection === 'backward'")).await?;
    tab.settle().await?;
    selection(tab).await
}

async fn breakpoint(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    route(tab, url, 599, 500).await?;
    open(tab, EDIT, "edit").await?;
    ready(tab, "d.presentation === 'fullscreen'").await?;
    editor_focus(tab).await?;
    let compact = bounds(tab, EDIT).await?;
    check_eq!(
        compact,
        [0., 0., 599., 500.],
        "599dp uses the measured full-screen panel"
    );
    let full_role = named_modal(tab, EDIT, "dialog", "編輯行程").await?;
    check_eq!(
        full_role["heading"]["id"],
        "dialog-demo-edit-title",
        "full-screen title ID"
    );
    let editor_ax = ax_tree(tab).await?;
    ax(&editor_ax, "textbox", "行程名稱")?;
    fill(tab, CHANGED).await?;
    let before = select_last_character(tab).await?;
    check_eq!(
        before["same"],
        true,
        "original textarea identity is captured"
    );
    check_eq!(before["value"], CHANGED, "browser holds the changed draft");
    check_eq!(
        before["range"],
        json!([3, 4]),
        "trusted backward selection in the draft"
    );
    check!(
        before["runtime"].is_object(),
        "Runtime exports the focused editor"
    );
    screen(env, tab, "edit-compact").await?;

    resize(tab, 600, 500).await?;
    ready(
        tab,
        "d.presentation === 'basic' && d.draft === '秋日散步' && d.saved === '週末行程'",
    )
    .await?;
    editor_focus(tab).await?;
    let wide = bounds(tab, EDIT).await?;
    check!(
        contains([0., 0., 600., 500.], wide) && wide[0] > 0. && wide[1] > 0. && wide[2] < 600.,
        "600dp uses the centered Basic panel: {wide:?}"
    );
    let wide_role = named_modal(tab, EDIT, "dialog", "編輯行程").await?;
    check_eq!(
        wide_role["heading"]["id"],
        "dialog-demo-edit-heading",
        "Basic heading ID after breakpoint"
    );
    check_eq!(
        selection(tab).await?,
        before,
        "same textarea, browser backward selection, and Runtime editor across resize"
    );
    screen(env, tab, "edit-wide").await?;

    resize(tab, 599, 500).await?;
    ready(tab, "d.presentation === 'fullscreen'").await?;
    editor_focus(tab).await?;
    check_eq!(
        selection(tab).await?,
        before,
        "the same selection returns to full-screen"
    );
    tab_to(tab, "Tab", "dialog-demo-edit-close").await?;
    tab_to(tab, "Tab", "dialog-demo-edit-action").await?;
    tab.press("Tab").await?;
    editor_focus(tab).await?;
    tab.press("Shift+Tab").await?;
    focused(tab, "dialog-demo-edit-action").await?;
    Ok(
        json!({"viewport_widths":[599,600,599],"full_screen":compact,"basic":wide,"full_screen_ax":full_role,"basic_ax":wide_role,"selection":before,"same_editor":true,"tab_cycle":["editor","close","save","editor","save"]}),
    )
}

async fn transaction(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    route(tab, url, 320, 400).await?;
    open(tab, EDIT, "edit").await?;
    editor_focus(tab).await?;
    tab.press("Escape").await?;
    dismiss(tab, "dialog-demo-edit-open").await?;
    open(tab, EDIT, "edit").await?;
    fill(tab, CHANGED).await?;
    click(tab, "dialog-demo-edit-close").await?;
    ready(
        tab,
        "d.open === 'discard' && d.draft === '秋日散步' && d.saved === '週末行程' && d.saves === 0",
    )
    .await?;
    let role = named_modal(tab, DISCARD, "alertdialog", "捨棄變更？").await?;
    pointer_focus(tab, "dialog-demo-discard-cancel").await?;
    check_eq!(
        bounds(tab, EDIT).await?,
        [0., 0., 320., 400.],
        "compact confirmation covers the full-screen editor"
    );
    let tree = ax_tree(tab).await?;
    ax(&tree, "button", "繼續編輯")?;
    ax(&tree, "button", "捨棄變更")?;
    check!(
        ax(&tree, "textbox", "行程名稱").is_err() && ax(&tree, "button", "儲存").is_err(),
        "nested confirmation hides editor and Save from Chrome AX"
    );
    ready(tab, "d.opacity.discard === 1").await?;
    screen(env, tab, "dirty-confirm").await?;
    tab.press("Enter").await?;
    ready(
        tab,
        "d.open === 'edit' && d.draft === '秋日散步' && d.saved === '週末行程' && d.saves === 0",
    )
    .await?;
    pointer_focus(tab, "dialog-demo-edit-close").await?;

    // The separate keyboard route starts from a real editable selection.
    // Unlike pointer Close, Escape does not move focus before opening the prompt.
    focus_projected(tab, "dialog-demo-edit-close").await?;
    tab.press("Shift+Tab").await?;
    editor_focus(tab).await?;
    let before = select_last_character(tab).await?;
    tab.press("Escape").await?;
    ready(tab, "d.open === 'discard'").await?;
    focused(tab, "dialog-demo-discard-cancel").await?;
    resize(tab, 600, 500).await?;
    tab.wait_for("gallery.control_bounds('dialog-demo-edit').length === 0")
        .await?;
    named_modal(tab, DISCARD, "alertdialog", "捨棄變更？").await?;
    resize(tab, 320, 400).await?;
    tab.wait_for("gallery.control_bounds('dialog-demo-edit').length === 4")
        .await?;
    ready(
        tab,
        "d.open === 'discard' && d.draft === '秋日散步' && d.saves === 0",
    )
    .await?;
    tab.press("Enter").await?;
    ready(
        tab,
        "d.open === 'edit' && d.draft === '秋日散步' && d.saves === 0",
    )
    .await?;
    editor_focus(tab).await?;
    ax(&ax_tree(tab).await?, "textbox", "行程名稱")?;
    check_eq!(
        selection(tab).await?,
        before,
        "Continue after Escape restores the same focused editor and backward selection"
    );
    tab.press("Shift+Tab").await?;
    focused(tab, "dialog-demo-edit-action").await?;
    tab.press("Enter").await?;
    dismiss(tab, "dialog-demo-edit-open").await?;
    ready(
        tab,
        "d.saved === '秋日散步' && d.saves === 1 && d.discards === 0",
    )
    .await?;

    open(tab, EDIT, "edit").await?;
    editor_focus(tab).await?;
    check_eq!(
        tab.eval(&format!("{INPUT}.value")).await?,
        CHANGED,
        "reopening loads accepted text"
    );
    tab.shortcut("a").await?;
    tab.insert_text("待捨棄").await?;
    ready(tab, "d.draft === '待捨棄' && d.saved === '秋日散步'").await?;
    tab.press("Escape").await?;
    ready(tab, "d.open === 'discard'").await?;
    focused(tab, "dialog-demo-discard-cancel").await?;
    tab_to(tab, "Tab", "dialog-demo-discard-confirm").await?;
    tab.press("Enter").await?;
    dismiss(tab, "dialog-demo-edit-open").await?;
    ready(
        tab,
        "d.saved === '秋日散步' && d.draft === d.saved && d.saves === 1 && d.discards === 1",
    )
    .await?;
    activate(tab, "dialog-demo-back").await?;
    ready(tab, "!d.visible").await?;
    focused(tab, SHOW).await?;
    Ok(
        json!({"ax":role,"initial":INITIAL,"continued":CHANGED,"saved":CHANGED,"discarded":"待捨棄","saves":1,"discards":1,"clean_escape_return":true,"close_continue_focus":"dialog-demo-edit-close","escape_continue_focus":EDITOR,"escape_continue_selection":before,"route_focus_restored":true}),
    )
}

const DISCARD_DESCRIPTION: &str = "未儲存的行程變更會遺失。";

type Ink = Vec<[usize; 2]>;

async fn text_paint(tab: &Tab, id: &str) -> Result<([u8; 3], f64)> {
    let node = tab
        .eval(&format!(
            "JSON.parse(window.gallery.export_dom()).dom.nodes.find(n => n.stable_id === {})",
            js(id)
        ))
        .await?;
    let [r, g, b, a]: [u8; 4] = serde_json::from_value(node["style"]["foreground"].clone())?;
    check_eq!(a, 255, "the sampled title/supporting color is opaque");
    let line_height = node["style"]["line_height"]
        .as_f64()
        .context("authored logical line height")?;
    Ok(([r, g, b], line_height * 2.))
}

async fn raster(env: &Env, tab: &Tab, name: &str) -> Result<Raster> {
    screen(env, tab, name).await?;
    Raster::read(
        tab,
        env.artifact(&format!("material-dialog-adaptive-{name}.png")),
    )
    .await
}

fn line_box(rect: Rect, row: u32, pitch: f64) -> Rect {
    let [x, y, width, _] = rect;
    [x, y + f64::from(row) * pitch, width, pitch]
}

fn color_points(image: &Raster, rect: Rect, clip: Rect, rgb: [u8; 3]) -> Result<Ink> {
    let [x, y, width, height] = rect;
    let mut ink = Vec::new();
    // The Gallery runs at verified 2× device scale. Keep each mask relative
    // to its text line to compare the compact view to the unclipped view.
    for row in 0..(height * 2.).round() as usize {
        let py = y + (row as f64 + 0.5) / 2.;
        if py < clip[1] || py >= clip[1] + clip[3] {
            continue;
        }
        for column in 0..(width * 2.).round() as usize {
            let px = x + (column as f64 + 0.5) / 2.;
            if px < clip[0] || px >= clip[0] + clip[2] {
                continue;
            }
            if image
                .sample(px, py)?
                .iter()
                .zip(rgb)
                .all(|(a, b)| a.abs_diff(b) <= 24)
            {
                ink.push([column, row]);
            }
        }
    }
    Ok(ink)
}

fn horizontal_ink(ink: &Ink) -> Result<[usize; 2]> {
    let left = ink
        .iter()
        .map(|p| p[0])
        .min()
        .context("leftmost title ink")?;
    let right = ink
        .iter()
        .map(|p| p[0])
        .max()
        .context("rightmost title ink")?;
    Ok([left, right])
}

async fn discard_description(tab: &Tab) -> Result<Value> {
    let tree = ax_tree(tab).await?;
    let dialog = ax(&tree, "alertdialog", "捨棄變更？")?;
    let relation = tab.eval(&format!(
        "(() => {{const e={}; return e.getAttribute('aria-describedby').split(/\\s+/).map(id => document.getElementById(id)?.textContent).join(' ');}})()",
        projected(DISCARD)
    )).await?;
    check_eq!(
        relation,
        DISCARD_DESCRIPTION,
        "projected description resolves to the complete authored support text"
    );
    check_eq!(
        dialog["description"]["value"],
        DISCARD_DESCRIPTION,
        "Chrome AX retains every word while supporting text is clipped or scrolled"
    );
    Ok(relation)
}

async fn rtl_short(env: &Env, tab: &Tab, url: &str) -> Result<Value> {
    route(tab, url, 320, 400).await?;
    for id in [
        "dialog-demo-theme",
        "dialog-demo-rtl",
        "dialog-demo-large-text",
    ] {
        activate(tab, id).await?;
    }
    until(
        tab,
        "s.dark && s.dialog_demo.rtl && s.dialog_demo.text_scale === 2",
    )
    .await?;
    check_eq!(
        tab.eval("devicePixelRatio").await?,
        2,
        "read physical pixels at DPR 2"
    );
    open(tab, EDIT, "edit").await?;
    ready(tab, "d.presentation === 'fullscreen'").await?;
    editor_focus(tab).await?;
    let viewport = [0., 0., 320., 400.];
    check_eq!(
        bounds(tab, EDIT).await?,
        viewport,
        "compact Full-screen dialog fits exactly"
    );
    let title_id = "dialog-demo-edit-title";
    let title = bounds(tab, title_id).await?;
    let (title_rgb, title_pitch) = text_paint(tab, title_id).await?;
    check_eq!(
        title[3],
        2. * title_pitch,
        "the compact title wraps across exactly two visual lines"
    );
    let edit = raster(env, tab, "rtl-200-edit").await?;
    let mut extents = Vec::new();
    for row in [0, 1] {
        let line = line_box(title, row, title_pitch);
        let ink = color_points(&edit, line, title, title_rgb)?;
        check!(
            ink.len() > 100,
            "each wrapped title line has meaningful glyph ink"
        );
        extents.push(horizontal_ink(&ink)?);
    }
    let [first, second] = [extents[0], extents[1]];
    check!(
        second[0] > first[0] + 24 && first[1].abs_diff(second[1]) <= 6,
        "the shorter line shares the longer line's physical right edge: {extents:?}"
    );
    check!(
        extents
            .iter()
            .all(|line| title[2] * 2. - (line[1] as f64) <= 14.),
        "both title lines paint at logical start on the right: {title:?} {extents:?}"
    );

    fill(tab, CHANGED).await?;
    tab.press("Escape").await?;
    ready(tab, "d.open === 'discard'").await?;
    focused(tab, "dialog-demo-discard-cancel").await?;
    named_modal(tab, DISCARD, "alertdialog", "捨棄變更？").await?;
    let description = discard_description(tab).await?;
    let heading = bounds(tab, "dialog-demo-discard-heading").await?;
    let body = bounds(tab, "dialog-demo-discard-body").await?;
    let cancel = bounds(tab, "dialog-demo-discard-cancel").await?;
    let confirm = bounds(tab, "dialog-demo-discard-confirm").await?;
    let panel = bounds(tab, DISCARD).await?;
    for part in [heading, body, cancel, confirm] {
        check!(
            contains(panel, part),
            "all compact regions stay fully in the panel: {part:?}"
        );
    }
    check!(body[3] > 0. && body[1] + body[3] <= confirm[1] && confirm[1] + confirm[3] <= cancel[1],
        "wheel body stays between the heading and both stacked actions: {body:?}, {cancel:?}, {confirm:?}");
    check!(
        [cancel, confirm].iter().all(|r| r[2] >= 48. && r[3] >= 48.),
        "complete compact action targets"
    );
    let supporting = "dialog-demo-discard-supporting";
    let before = bounds(tab, supporting).await?;
    let (support_rgb, support_pitch) = text_paint(tab, supporting).await?;
    check_eq!(
        before[3],
        2. * support_pitch,
        "supporting text wraps across exactly two lines"
    );
    ready(tab, "d.opacity.discard === 1").await?;
    let first = raster(env, tab, "rtl-200-discard-before").await?;
    let initial = color_points(
        &first,
        line_box(before, 1, support_pitch),
        body,
        support_rgb,
    )?;
    check!(
        initial.is_empty(),
        "the final line starts clipped at 400 dp height"
    );

    let p = point(tab, "dialog-demo-discard-body").await?;
    tab.mouse_move(p.x, p.y).await?;
    tab.wheel(0., 220.).await?;
    tab.wait_for(&format!(
        "window.gallery.control_bounds({})[1] < {}",
        js(supporting),
        before[1] - 8.
    ))
    .await?;
    tab.settle().await?;
    let after = bounds(tab, supporting).await?;
    let last = raster(env, tab, "rtl-200-discard-after").await?;
    let revealed = color_points(&last, line_box(after, 1, support_pitch), body, support_rgb)?;
    check!(
        revealed.len() > 100,
        "trusted wheel reveals meaningful last-line ink in the clipped body"
    );
    for (id, pinned) in [
        ("dialog-demo-discard-heading", heading),
        ("dialog-demo-discard-body", body),
        ("dialog-demo-discard-cancel", cancel),
        ("dialog-demo-discard-confirm", confirm),
    ] {
        check_eq!(
            bounds(tab, id).await?,
            pinned,
            "{id} stays fixed during wheel"
        );
    }
    check_eq!(
        discard_description(tab).await?,
        description,
        "the projected full description is unchanged across wheel"
    );
    focused(tab, "dialog-demo-discard-cancel").await?;

    resize(tab, 320, 520).await?;
    ready(
        tab,
        "d.open === 'discard' && d.draft === '秋日散步' && d.saves === 0",
    )
    .await?;
    let tall_body = bounds(tab, "dialog-demo-discard-body").await?;
    let tall_support = bounds(tab, supporting).await?;
    check!(contains(tall_body, tall_support), "taller same-width viewport exposes the complete supporting paragraph: {tall_body:?}, {tall_support:?}");
    let reference = raster(env, tab, "rtl-200-discard-unclipped").await?;
    let full_tail = color_points(
        &reference,
        line_box(tall_support, 1, support_pitch),
        tall_body,
        support_rgb,
    )?;
    check!(revealed == full_tail, "scroll reveals the complete final line seen in the same-width unclipped reference: {} vs {} stroke pixels", revealed.len(), full_tail.len());
    focused(tab, "dialog-demo-discard-cancel").await?;
    tab.press("Enter").await?;
    ready(
        tab,
        "d.open === 'edit' && d.saves === 0 && d.draft === '秋日散步'",
    )
    .await?;
    editor_focus(tab).await?;
    Ok(
        json!({"viewport":viewport,"text_scale":2,"rtl":true,"title":{"bounds":title,"pitch":title_pitch,"rgb":title_rgb,"line_ink_pixels_x":extents},"discard":{"description":description,"panel":panel,"heading":heading,"body":body,"actions":[cancel,confirm],"support_bounds_before":before,"support_bounds_after":after,"support_bounds_unclipped":tall_support,"unclipped_body":tall_body,"support_rgb":support_rgb,"support_pitch":support_pitch,"last_line_ink_before":initial.len(),"last_line_ink_after":revealed.len(),"unclipped_ink":full_tail.len(),"same_ink_mask":true,"focus_during_wheel":"dialog-demo-discard-cancel","continue_focus":EDITOR}}),
    )
}

pub(super) async fn run(env: &Env, chrome: &Chrome, url: &str) -> Result<()> {
    let tab = chrome.page(960, 844, 2.).await?;
    let mut report = json!({"browser":chrome.version});
    let result: Result<()> = async {
        step("M256", "Basic exposes a named modal and traps Tab, Escape and scrim return focus");
        report["basic"] = basic(env, &tab, url).await.context("M256")?;
        report["adapter"] = tab.eval("(async()=>{const a=await navigator.gpu?.requestAdapter(); if(!a)return null; const {isFallbackAdapter,vendor,architecture}=a.info; return {isFallbackAdapter,vendor,architecture};})()").await?;
        check!(
            report["adapter"]["isFallbackAdapter"].is_boolean(),
            "WebGPU adapter reports fallback status: {}",
            report["adapter"]
        );
        step("M257", "trusted wheel scrolls a short Basic under its pinned heading and complete action targets");
        report["short"] = short(env, &tab, url).await.context("M257")?;
        step("M258", "named Alert requires acknowledgement and blocks outside input and Escape");
        report["alert"] = alert(env, &tab, url).await.context("M258")?;
        step("M259", "599 to 600 dp keeps the named editor, draft and backward selection across presentations");
        report["breakpoint"] = breakpoint(env, &tab, url).await.context("M259")?;
        step("M260", "dirty Close and Escape ask first, Continue restores exact prior focus, and explicit Save or Discard acts once");
        report["transaction"] = transaction(env, &tab, url).await.context("M260")?;
        step("M261", "320 dp dark RTL 200% aligns both title lines and wheels the entire discard description without moving actions");
        report["rtl_short"] = rtl_short(env, &tab, url).await.context("M261")?;
        step("M262", "real Basic and nested Discard opacity frames, immediate modal handback, reversal and Reduce Motion");
        report["motion"] = motion::run(env, &tab, url).await.context("M262")?;
        step("M263", "actual measured FAB container expands, retires, reverses, reduces motion and keeps the adaptive draft");
        report["full_screen_transform"] = transform::run(env, &tab, url).await.context("M263")?;
        check!(tab.errors().is_empty(), "no page errors: {:?}", tab.errors());
        Ok(())
    }.await;
    report["errors"] = json!(tab.errors());
    if let Err(error) = &result {
        report["failure"] = json!(format!("{error:#}"));
        report["ax_at_failure"] = json!(ax_tree(&tab).await.unwrap_or_default());
        report["state_at_failure"] = state(&tab).await.unwrap_or(Value::Null);
        report["dom_at_failure"] = tab
            .eval_json("window.gallery.export_dom()")
            .await
            .unwrap_or(Value::Null);
        report["web_input_at_failure"] = tab.eval(&format!("(() => {{const e={INPUT}; return {{focus:document.activeElement?.outerHTML,value:e?.value,start:e?.selectionStart,end:e?.selectionEnd,direction:e?.selectionDirection}};}})()")).await.unwrap_or(Value::Null);
        let _ = tab
            .screenshot(&env.artifact("material-dialog-adaptive-failure.png"))
            .await;
    }
    env.write_json("browser-material-dialog.json", &report)?;
    result
}

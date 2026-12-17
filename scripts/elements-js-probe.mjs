// Browser behaviour checks for surface-elements.js, driven over the Chrome
// DevTools Protocol with trusted key and mouse input (no npm dependencies).
//
// Usage: node scripts/elements-js-probe.mjs [surface-elements.js] [surface-material.css]
// Set CHROME to the Chrome or Chromium binary (default: the macOS Google Chrome
// app). Exits 1 when a check fails. CI runs it in the browser-e2e job, and
// scripts/check.sh runs it when a Chrome binary is available.
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { spawn } from "node:child_process";
import { tmpdir } from "node:os";
import { join } from "node:path";

const root = new URL("../crates/surface-material-html/assets/", import.meta.url);
const [
  jsPath = new URL("js/surface-elements.js", root),
  cssPath = new URL("css/surface-material.css", root),
] = process.argv.slice(2);
const js = readFileSync(jsPath, "utf8").replace(/^export /gm, "");
const css = readFileSync(cssPath, "utf8");
const port = Number(process.env.CDP_PORT || 9333);
const userDataDir = mkdtempSync(join(tmpdir(), "surface-elements-probe-"));
const chrome = spawn(
  process.env.CHROME || "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  [
    "--headless=new",
    ...(process.env.CHROME_NO_SANDBOX ? ["--no-sandbox"] : []),
    `--remote-debugging-port=${port}`,
    `--user-data-dir=${userDataDir}`,
    "--no-first-run",
    "about:blank",
  ],
  { stdio: "ignore" }
);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let targets;
for (let i = 0; i < 50; i += 1) {
  try {
    targets = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
    if (targets.some((t) => t.type === "page")) break;
  } catch {}
  await sleep(200);
}
const page = targets.find((t) => t.type === "page");
const ws = new WebSocket(page.webSocketDebuggerUrl);
await new Promise((r) => ws.addEventListener("open", r));
let nextId = 1;
const pending = new Map();
ws.addEventListener("message", (e) => {
  const msg = JSON.parse(e.data);
  if (msg.id && pending.has(msg.id)) {
    pending.get(msg.id)(msg);
    pending.delete(msg.id);
  }
});
const send = (method, params = {}) =>
  new Promise((resolve) => {
    const id = nextId++;
    pending.set(id, resolve);
    ws.send(JSON.stringify({ id, method, params }));
  });
await send("Page.bringToFront");
await send("Emulation.setFocusEmulationEnabled", { enabled: true });
const evaluate = async (expression) => {
  const r = await send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
  if (r.result.exceptionDetails) throw new Error(JSON.stringify(r.result.exceptionDetails));
  return r.result.result.value;
};
const KEYS = {
  Tab: { code: "Tab", keyCode: 9 },
  Escape: { code: "Escape", keyCode: 27 },
  ArrowLeft: { code: "ArrowLeft", keyCode: 37 },
  ArrowRight: { code: "ArrowRight", keyCode: 39 },
  PageUp: { code: "PageUp", keyCode: 33 },
  PageDown: { code: "PageDown", keyCode: 34 },
  d: { code: "KeyD", keyCode: 68, text: "d" },
  e: { code: "KeyE", keyCode: 69, text: "e" },
  7: { code: "Digit7", keyCode: 55, text: "7" },
};
const press = async (key) => {
  const k = KEYS[key];
  await send("Input.dispatchKeyEvent", {
    type: k.text ? "keyDown" : "rawKeyDown",
    key,
    code: k.code,
    windowsVirtualKeyCode: k.keyCode,
    text: k.text,
  });
  await send("Input.dispatchKeyEvent", { type: "keyUp", key, code: k.code, windowsVirtualKeyCode: k.keyCode });
  await sleep(30);
};
const clickOn = async (selector) => {
  const box = await evaluate(
    `(() => { const r = document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()`
  );
  for (const type of ["mousePressed", "mouseReleased"]) {
    await send("Input.dispatchMouseEvent", { type, x: box[0], y: box[1], button: "left", clickCount: 1 });
  }
  await sleep(30);
};
const load = async (body) => {
  await send("Page.navigate", { url: "about:blank" });
  await sleep(200);
  await evaluate(`document.open(); document.write(${JSON.stringify(
    `<!doctype html><html><head><style>${css}</style></head><body>${body}</body></html>`
  )}); document.close(); true`);
  await evaluate(`${js}\n;defineSurfaceElements(); true`);
  await sleep(50);
};

const results = [];
const check = (name, ok, detail = "") => {
  results.push(`${ok ? "PASS" : "FAIL"} ${name}${detail ? ` (${detail})` : ""}`);
};

// H5 + H6: search inside a modal dialog.
await load(`
<surface-dialog data-sm-dialog-id="dlg"><dialog class="sm-dialog" id="dlg"><div class="sm-dialog__surface">
<surface-search><div class="sm-search"><input class="sm-search__input" id="q" aria-expanded="false">
<ul role="listbox" id="lb" hidden><li role="option" id="o1">Apple</li><li role="option" id="o2"><button type="button" id="b2">Run</button></li></ul></div></surface-search>
<button id="after">After</button></div></dialog></surface-dialog>`);
await evaluate(`window.runs = 0; document.getElementById('b2').addEventListener('click', () => { window.runs += 1; }); document.getElementById('dlg').showModal(); document.getElementById('q').focus(); true`);
check("H5 search opens on focus", await evaluate(`document.querySelector('.sm-search').classList.contains('sm-search--open')`));
await clickOn("#b2");
check("H6 option button runs once", (await evaluate(`window.runs`)) === 1, `runs=${await evaluate("window.runs")}`);
await evaluate(`document.getElementById('o2').remove(); document.getElementById('q').focus(); true`);
await press("Tab");
check("H5 Tab out closes search", !(await evaluate(`document.querySelector('.sm-search').classList.contains('sm-search--open')`)), `active=${await evaluate("document.activeElement.id")}`);
await press("Escape");
check("H5 Escape then closes the dialog", !(await evaluate(`document.getElementById('dlg').open`)));

// H1 + M4: hidden tooltips stay hidden once defined.
await load(`<surface-tooltip><span class="sm-tooltip sm-tooltip--plain"><span data-sm-tooltip-trigger><button id="tt">i</button></span><span role="tooltip" id="tp" class="sm-tooltip__popup" hidden>Tip</span></span></surface-tooltip>
<surface-tooltip><span class="sm-tooltip sm-tooltip--rich"><span data-sm-tooltip-trigger><button>r</button></span><span role="tooltip" id="rp" class="sm-tooltip__popup" hidden>Rich</span></span></surface-tooltip>`);
check("H1 plain hidden popup is display:none", (await evaluate(`getComputedStyle(document.getElementById('tp')).display`)) === "none");
check("H1 rich hidden popup is display:none", (await evaluate(`getComputedStyle(document.getElementById('rp')).display`)) === "none");
await press("Tab");
check("L3/M4 keyboard focus shows tooltip", (await evaluate(`getComputedStyle(document.getElementById('tp')).display`)) !== "none");
await press("Escape");
check("M4 Escape hides the focused tooltip", (await evaluate(`getComputedStyle(document.getElementById('tp')).display`)) === "none");

// M7: toolbar.
await load(`<surface-toolbar><div role="toolbar"><input type="hidden" name="h"><button id="t1">A</button><input id="t2" type="text" value="abc"><button id="t3">C</button></div></surface-toolbar>`);
check("M7 hidden input is not the tab stop", (await evaluate(`[document.querySelector('input[type=hidden]').getAttribute('tabindex'), document.getElementById('t1').getAttribute('tabindex')].join()`)) === ",0");
await evaluate(`document.getElementById('t2').focus(); document.getElementById('t2').setSelectionRange(2, 2); true`);
await press("ArrowLeft");
check("M7 text input keeps ArrowLeft", (await evaluate(`[document.activeElement.id, document.activeElement.selectionStart].join()`)) === "t2,1");

// M6: time picker single digit.
await load(`<surface-time-picker><div class="sm-time-picker" data-sm-hour="9" data-sm-minute="30">
<input type="time" data-sm-time-native name="t" value="09:30"><input data-sm-time-hour id="hh" value="09"><input data-sm-time-minute id="mm" value="30"><button id="out">x</button></div></surface-time-picker>`);
await evaluate(`const h = document.getElementById('hh'); h.focus(); h.select(); true`);
await press("7");
check("M6 single digit reaches the form value", (await evaluate(`document.querySelector('[data-sm-time-native]').value`)) === "07:30");
await evaluate(`window.changes = 0; document.querySelector('[data-sm-time-native]').addEventListener('change', () => { window.changes += 1; }); document.getElementById('out').focus(); true`);
check("M6 blur commits a change event", (await evaluate(`window.changes`)) === 1);

// L1: menu typeahead starts after the focused item.
await load(`<surface-menu><div class="sm-menu"><span data-sm-menu-trigger><button id="mt">Menu</button></span>
<ul role="menu" id="ml" hidden><li role="menuitem" id="m1" tabindex="-1">Delete</li><li role="menuitem" id="m2" tabindex="-1">Duplicate</li><li role="menuitem" id="m3" tabindex="-1">Edit</li></ul></div></surface-menu>`);
await clickOn("#mt");
await evaluate(`document.getElementById('m1').focus(); true`);
await press("d");
check("L1 'd' from Delete moves to Duplicate", (await evaluate(`document.activeElement.id`)) === "m2");

// H5 (docked date picker) + M5 (min/max rebuildMonth tabindex + Escape) + L7 (gridcell aria-selected, full-date label, lang locale).
await load(`
<surface-dialog data-sm-dialog-id="ddlg"><dialog class="sm-dialog" id="ddlg"><div class="sm-dialog__surface">
<surface-date-picker data-sm-picker-mode="docked" lang="fr"><div class="sm-date-picker sm-date-picker--docked">
<input type="date" data-sm-date-input value="2026-12-15" min="2026-12-10" max="2026-12-20">
<button type="button" id="dtog" data-sm-date-toggle aria-expanded="false">Cal</button>
<div class="sm-date-picker__panel" id="dpan" hidden>
<button type="button" data-sm-date-prev id="dprev">&lt;</button>
<span class="sm-date-picker__month-label" data-sm-year="2026" data-sm-month="12">December 2026</span>
<button type="button" data-sm-date-next id="dnext">&gt;</button>
<table role="grid"><tbody><tr><td role="gridcell" aria-selected="true"><button type="button" class="sm-date-picker__day" data-sm-date="2026-12-15" tabindex="0">15</button></td></tr></tbody></table>
</div></div></surface-date-picker>
<button type="button" id="dafter">After</button>
</div></dialog></surface-dialog>`);
await evaluate(`document.getElementById('ddlg').showModal(); true`);
await clickOn("#dtog");
check("H5 docked date picker opens", await evaluate(`document.querySelector('.sm-date-picker').classList.contains('sm-date-picker--open')`));
await press("PageUp");
check("M5 PageUp to all-disabled month keeps focus inside panel", await evaluate(`document.getElementById('dpan').contains(document.activeElement)`), `active=${await evaluate("document.activeElement.id || document.activeElement.tagName")}`);
check("M5 no disabled day has tabindex=0", (await evaluate(`document.querySelectorAll('.sm-date-picker__day:disabled[tabindex="0"]').length`)) === 0);
check("L7 French locale month title", (await evaluate(`document.querySelector('.sm-date-picker__month-label').textContent.toLowerCase()`)) === "novembre 2026", await evaluate(`document.querySelector('.sm-date-picker__month-label').textContent`));
await clickOn("#dnext");
check("L7 aria-selected is on gridcell not button", await evaluate(`(() => { const b = document.querySelector('[data-sm-date="2026-12-15"]'); return b.getAttribute('aria-selected') === null && b.closest('td').getAttribute('aria-selected') === 'true' && (b.getAttribute('aria-label') || '').includes('2026'); })()`));
await evaluate(`document.getElementById('dafter').focus(); true`);
await sleep(30);
check("H5 focusout closes docked date picker", !(await evaluate(`document.querySelector('.sm-date-picker').classList.contains('sm-date-picker--open')`)));
await press("Escape");
check("H5 Escape closes dialog after docked picker focusout", !(await evaluate(`document.getElementById('ddlg').open`)));

// M1: fine-pointer HTML density heights on checkbox, radio, switch, banner, snackbar, toolbar, table, app-bar, rail, drawer.
await load(`
<div data-sm-density="-3" data-sm-target="pointer">
  <div class="sm-checkbox"><div class="sm-checkbox__row" id="cb">Box</div></div>
  <div class="sm-radio"><div class="sm-radio__row" id="rb">Rad</div></div>
  <div class="sm-switch"><div class="sm-switch__row" id="sw">Sw</div></div>
  <div class="sm-banner" id="bn">Banner</div>
  <div class="sm-snackbar" id="sn">Snack</div>
  <div class="sm-toolbar" id="tb">Bar</div>
  <div class="sm-app-bar" id="ab">App</div>
  <a class="sm-nav-rail__link" id="nr" href="#">R</a>
  <a class="sm-drawer__link" id="nd" href="#">D</a>
</div>`);
check("M1 fine-pointer -3 checkbox/radio/switch shrink below 48px", await evaluate(`(() => { const h = (id) => parseFloat(getComputedStyle(document.getElementById(id)).minBlockSize); return h('cb') === 28 && h('rb') === 28 && h('sw') === 32; })()`));
check("M1 -3 banner/snackbar/toolbar/appbar/rail/drawer match contract", await evaluate(`(() => { const h = (id) => parseFloat(getComputedStyle(document.getElementById(id)).minBlockSize); return h('bn') === 36 && h('sn') === 36 && h('tb') === 40 && h('ab') === 48 && h('nr') === 40 && h('nd') === 36; })()`));

// M7 nested button-group inside toolbar: ArrowRight should only advance once.
await load(`<surface-toolbar><div role="toolbar"><button id="tb-a">A</button>
<surface-button-group data-sm-selection="single"><div class="sm-button-group">
<button class="sm-button-group__item" id="bg-1">1</button>
<button class="sm-button-group__item" id="bg-2">2</button>
<button class="sm-button-group__item" id="bg-3">3</button>
</div></surface-button-group><button id="tb-z">Z</button></div></surface-toolbar>`);
await evaluate(`document.getElementById('bg-1').focus(); true`);
await press("ArrowRight");
check("M7 toolbar honours defaultPrevented from nested button-group", (await evaluate(`document.activeElement.id`)) === "bg-2", `active=${await evaluate("document.activeElement.id")}`);

// L2 + L3: tooltip mouse click does not show; RTL centering aligns popup over trigger.
await load(`<div dir="rtl" style="padding:120px"><button id="before-rtb">b</button><surface-tooltip><span class="sm-tooltip sm-tooltip--plain" id="rtt"><span data-sm-tooltip-trigger><button id="rtb">i</button></span><span role="tooltip" id="rtp" class="sm-tooltip__popup" hidden>Tip</span></span></surface-tooltip></div>`);
await clickOn("#rtb");
check("L3 mouse click focus does not show tooltip", (await evaluate(`getComputedStyle(document.getElementById('rtp')).display`)) === "none");
await evaluate(`document.getElementById('before-rtb').focus(); true`);
await press("Tab");
check("L2 RTL tooltip centered over trigger", await evaluate(`(() => { const tr = document.getElementById('rtb').getBoundingClientRect(); const pr = document.getElementById('rtp').getBoundingClientRect(); return Math.abs((tr.left + tr.right)/2 - (pr.left + pr.right)/2) < 2; })()`));

// L4: scroll field 0 value, no min, float step.
await load(`<surface-scroll-field><div class="sm-scroll-field"><button type="button" id="sf-up" data-sm-scroll-step data-sm-step-dir="1">+</button><input class="sm-scroll-field__input" id="sf-in" value="0" step="0.1"></div></surface-scroll-field>`);
await clickOn("#sf-up");
await clickOn("#sf-up");
await clickOn("#sf-up");
check("L4 scroll-field 0 + 3*0.1 = 0.3 without NaN or float drift", (await evaluate(`document.getElementById('sf-in').value`)) === "0.3", await evaluate(`document.getElementById('sf-in').value`));

// L6: list inner action button does not toggle row selection.
await load(`<surface-list data-sm-selection="multiple"><ul class="sm-list"><li class="sm-list__item" id="li1" tabindex="0" aria-selected="false">Row <button type="button" id="li-act">Act</button></li></ul></surface-list>`);
await clickOn("#li-act");
check("L6 clicking inner list button does not select row", (await evaluate(`document.getElementById('li1').getAttribute('aria-selected')`)) === "false");

// L8: dialog cancel event closes focused open inner overlay first.
await load(`<surface-dialog data-sm-dialog-id="cdlg"><dialog class="sm-dialog" id="cdlg"><div class="sm-dialog__surface">
<surface-menu><div class="sm-menu"><span data-sm-menu-trigger><button id="cmt">M</button></span><ul role="menu" id="cml" hidden><li role="menuitem" id="cm1">One</li></ul></div></surface-menu>
</div></dialog></surface-dialog>`);
await evaluate(`document.getElementById('cdlg').showModal(); true`);
await clickOn("#cmt");
await evaluate(`document.getElementById('cm1').focus(); const ev = new Event('cancel', { cancelable: true }); document.getElementById('cdlg').dispatchEvent(ev); window.cancelPrevented = ev.defaultPrevented; true`);
check("L8 cancel closes focused inner menu and prevents dialog cancel", await evaluate(`window.cancelPrevented && document.getElementById('cml').hidden`));

// L10: button-group single-select clears disabled pre-selected item.
await load(`<surface-button-group data-sm-selection="single"><div class="sm-button-group">
<button type="button" class="sm-button-group__item sm-button-group__item--selected" id="bgd" disabled aria-pressed="true">Old</button>
<button type="button" class="sm-button-group__item" id="bge" aria-pressed="false">New</button>
</div></surface-button-group>`);
await clickOn("#bge");
check("L10 single-select clears disabled pre-selected item", await evaluate(`document.getElementById('bgd').getAttribute('aria-pressed') === 'false' && !document.getElementById('bgd').classList.contains('sm-button-group__item--selected') && document.getElementById('bge').getAttribute('aria-pressed') === 'true'`));

// R1a: search clear-button sibling focused while listbox open inside dialog -> 1st Escape closes listbox, keeps dialog open, focuses input.
await load(`<surface-dialog data-sm-dialog-id="r1s"><dialog class="sm-dialog" id="r1s"><div class="sm-dialog__surface">
<surface-search><div class="sm-search"><input class="sm-search__input" id="r1q" value="a" aria-expanded="false">
<button type="button" id="r1clr" data-sm-search-clear>x</button>
<ul role="listbox" id="r1lb" hidden><li role="option" id="r1o1">Apple</li></ul></div></surface-search>
</div></dialog></surface-dialog>`);
await evaluate(`document.getElementById('r1s').showModal(); document.getElementById('r1q').focus(); true`);
await press("Tab");
check("R1 search Tab to clear keeps listbox open", await evaluate(`document.activeElement.id === 'r1clr' && !document.getElementById('r1lb').hidden`), `active=${await evaluate("document.activeElement.id")}`);
await press("Escape");
check("R1 search clear-button Escape closes listbox only and focuses input", await evaluate(`document.getElementById('r1lb').hidden && !document.querySelector('.sm-search').classList.contains('sm-search--open') && document.getElementById('r1s').open && document.activeElement.id === 'r1q'`), `active=${await evaluate("document.activeElement.id")}`);

// R1b: docked date-picker toggle button focused while panel open inside dialog -> 1st Escape closes picker, keeps dialog open.
await load(`<surface-dialog data-sm-dialog-id="r1d"><dialog class="sm-dialog" id="r1d"><div class="sm-dialog__surface">
<surface-date-picker data-sm-picker-mode="docked"><div class="sm-date-picker sm-date-picker--docked">
<input type="date" data-sm-date-input id="r1din" value="2026-12-15">
<button type="button" id="r1dtog" data-sm-date-toggle aria-expanded="false">Cal</button>
<div class="sm-date-picker__panel" id="r1dpan" hidden><table role="grid"><tbody><tr><td role="gridcell"><button type="button" class="sm-date-picker__day" data-sm-date="2026-12-15" tabindex="0">15</button></td></tr></tbody></table></div>
</div></surface-date-picker></div></dialog></surface-dialog>`);
await evaluate(`document.getElementById('r1d').showModal(); true`);
await clickOn("#r1dtog");
await evaluate(`document.getElementById('r1din').focus(); true`);
await press("Escape");
check("R1 docked date-picker input Escape closes picker only", await evaluate(`document.getElementById('r1dpan').hidden && !document.querySelector('.sm-date-picker').classList.contains('sm-date-picker--open') && document.getElementById('r1d').open`));

// R1c: split-button leading action focused while menu open inside dialog -> 1st Escape closes menu, keeps dialog open.
await load(`<surface-dialog data-sm-dialog-id="r1p"><dialog class="sm-dialog" id="r1p"><div class="sm-dialog__surface">
<surface-split-button><div class="sm-split-button"><button type="button" class="sm-split-button__leading" id="r1lead">Save</button>
<button type="button" id="r1strig" data-sm-split-trigger>v</button>
<ul role="menu" id="r1sm" hidden><li role="menuitem" id="r1si">Save As</li></ul></div></surface-split-button>
</div></dialog></surface-dialog>`);
await evaluate(`document.getElementById('r1p').showModal(); true`);
await clickOn("#r1strig");
await evaluate(`document.getElementById('r1lead').focus(); true`);
await press("Escape");
check("R1 split-button leading Escape closes menu only", await evaluate(`document.getElementById('r1sm').hidden && !document.querySelector('.sm-split-button').classList.contains('sm-split-button--open') && document.getElementById('r1p').open`));

// R2: multi-select .sm-segmented inside toolbar counts as one stop targeting its tabindex="0" segment.
await load(`<surface-toolbar><div role="toolbar"><button id="r2a">A</button>
<surface-segmented-button><div class="sm-segmented" role="group">
<button type="button" class="sm-segmented__item" id="r2s1" tabindex="-1" aria-pressed="false">One</button>
<button type="button" class="sm-segmented__item sm-segmented__item--selected" id="r2s2" tabindex="0" aria-pressed="true">Two</button>
</div></surface-segmented-button><button id="r2b">B</button></div></surface-toolbar>`);
await evaluate(`document.getElementById('r2a').focus(); true`);
await press("ArrowRight");
const r2FromLeft = await evaluate(`document.activeElement.id`);
await evaluate(`document.getElementById('r2b').focus(); true`);
await press("ArrowLeft");
const r2FromRight = await evaluate(`document.activeElement.id`);
check("R2 toolbar treats multi-select .sm-segmented as one stop (r2s2)", r2FromLeft === "r2s2" && r2FromRight === "r2s2", `left=${r2FromLeft},right=${r2FromRight}`);

// #446: computed-style parity of the HTML slider, wavy progress and time input
// with the Canvas components and the tokens, in light and dark.
const SLIDER_SIZES = [
  ["extra-small", 16, 44, 8],
  ["small", 24, 44, 8],
  ["medium", 40, 52, 12],
  ["large", 56, 68, 16],
  ["extra-large", 96, 108, 28],
];
const resolveColor = (prop) =>
  `(() => { const e = document.createElement("i"); e.style.color = "var(${prop})"; document.body.append(e); const c = getComputedStyle(e).color; e.remove(); return c; })()`;
for (const scheme of ["light", "dark"]) {
  await send("Emulation.setEmulatedMedia", {
    features: [
      { name: "prefers-color-scheme", value: scheme },
      { name: "prefers-reduced-motion", value: "no-preference" },
    ],
  });
  await load(
    SLIDER_SIZES.map(
      ([size]) =>
        `<surface-slider><div class="sm-slider sm-slider--${size}" id="p446-${size}"><label class="sm-slider__label" for="s-${size}">V</label><div class="sm-slider__control"><div class="sm-slider__track-wrap"><input id="s-${size}" class="sm-slider__input" type="range" min="0" max="100" value="40"></div></div></div></surface-slider>`
    ).join("") +
      `<div id="wl" class="sm-progress sm-progress--linear sm-progress--wavy sm-progress--determinate" role="progressbar" aria-label="x" aria-valuenow="60"><progress class="sm-progress__native" max="100" value="60"></progress></div>
<div id="wi" class="sm-progress sm-progress--linear sm-progress--wavy sm-progress--indeterminate" role="progressbar" aria-label="x"><progress class="sm-progress__native" max="100"></progress><span class="sm-progress__bar"></span></div>
<surface-time-picker><div class="sm-time-picker sm-time-picker--input" id="tp"><div class="sm-time-picker__segments"><div class="sm-time-picker__field"><input class="sm-time-picker__segment" id="tseg" value="10"></div></div><input class="sm-time-picker__native" id="tnat" type="time" value="10:30"></div></surface-time-picker>`
  );
  const primary = await evaluate(resolveColor("--md-sys-color-primary"));
  const secondaryContainer = await evaluate(resolveColor("--md-sys-color-secondary-container"));
  for (const [size, track, handle, radius] of SLIDER_SIZES) {
    // Chrome does not resolve computed style for the slider's UA pseudo-elements,
    // so check the resolved tokens the pseudo rules read, plus the input box.
    const got = await evaluate(`(() => { const i = document.querySelector("#s-${size}");
      const r = getComputedStyle(document.querySelector("#p446-${size}"));
      const c = getComputedStyle(i);
      return { track: r.getPropertyValue("--sm-slider-track-h").trim(), handle: r.getPropertyValue("--sm-slider-handle-px").trim(),
        radius: r.getPropertyValue("--sm-slider-radius").trim(), box: c.height, appearance: c.appearance, accent: c.accentColor }; })()`);
    check(
      `P446 ${scheme} slider ${size} track/handle/radius match Canvas`,
      got.track === `${track}px` && got.handle === `${handle}px` && got.radius === `${radius}px` && got.box === `${handle}px` && got.appearance === "none",
      JSON.stringify(got)
    );
    check(`P446 ${scheme} slider ${size} uses primary`, got.accent === primary, `${got.accent} vs ${primary}`);
  }
  const wl = await evaluate(`(() => { const s = getComputedStyle(document.querySelector("#wl")); return { h: s.height, mask: s.maskImage || s.webkitMaskImage, bg: s.backgroundColor }; })()`);
  check(`P446 ${scheme} wavy linear is 10px with a wave mask`, wl.h === "10px" && /radial-gradient/.test(wl.mask), JSON.stringify(wl));
  check(`P446 ${scheme} wavy linear track uses secondary-container`, wl.bg === secondaryContainer, `${wl.bg} vs ${secondaryContainer}`);
  const anim = await evaluate(`getComputedStyle(document.querySelector("#wi")).animationName`);
  check(`P446 ${scheme} wavy indeterminate wave moves`, anim !== "none", anim);
  const tp = await evaluate(`(() => { const s = getComputedStyle(document.querySelector("#tseg")); const n = getComputedStyle(document.querySelector("#tnat"));
    const d = document.createElement("i"); d.style.fontSize = "var(--md-sys-typescale-display-medium-size)"; document.body.append(d); const ds = getComputedStyle(d).fontSize; d.remove();
    return { h: s.height, minH: s.minHeight, nh: n.minHeight, fs: s.fontSize, ds }; })()`);
  check(
    `P446 ${scheme} time input is 72px with Display Medium`,
    tp.minH === "72px" && tp.nh === "72px" && tp.fs === tp.ds,
    JSON.stringify(tp)
  );
}
await send("Emulation.setEmulatedMedia", {
  features: [{ name: "prefers-reduced-motion", value: "reduce" }],
});
await load(`<div id="wi" class="sm-progress sm-progress--linear sm-progress--wavy sm-progress--indeterminate" role="progressbar" aria-label="x"><progress class="sm-progress__native" max="100"></progress><span class="sm-progress__bar"></span></div>`);
check(
  "P446 wavy indeterminate is static with reduced motion",
  (await evaluate(`getComputedStyle(document.querySelector("#wi")).animationName`)) === "none" &&
    (await evaluate(`getComputedStyle(document.querySelector("#wi .sm-progress__bar")).animationName`)) === "none"
);
await send("Emulation.setEmulatedMedia", { features: [] });

console.log(results.join("\n"));
ws.close();
const closed = new Promise((r) => chrome.once("exit", r));
chrome.kill();
await Promise.race([closed, sleep(1000)]);
try { rmSync(userDataDir, { recursive: true, force: true }); } catch {}
process.exit(results.some((r) => r.startsWith("FAIL")) ? 1 : 0);

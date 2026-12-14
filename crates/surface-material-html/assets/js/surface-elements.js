// Surface Material Light-DOM Custom Elements (zero-dependency ES module).
// Strict CSP-safe: no dynamic code evaluation, no HTML string injection, no inline styles.
// Works progressively on top of server-rendered semantic HTML without Shadow DOM.

/**
 * Shared registry of Surface Light-DOM custom element constructors.
 *
 * @type {Map<string, CustomElementConstructor>}
 */
export const SURFACE_ELEMENT_REGISTRY = new Map();

/**
 * Base Light-DOM custom element with automatic AbortController teardown.
 */
export class SurfaceElement extends HTMLElement {
  constructor() {
    super();
    /** @type {AbortController | null} */
    this._abort = null;
  }

  connectedCallback() {
    this._teardown();
    this._abort = new AbortController();
    this.mount(this._abort.signal);
  }

  disconnectedCallback() {
    this._teardown();
    this.unmount();
  }

  /**
   * Override in subclasses to bind Light-DOM listeners with `signal`.
   * @param {AbortSignal} _signal
   */
  mount(_signal) {}

  /** Override in subclasses for optional cleanup beyond AbortSignal listeners. */
  unmount() {}

  _teardown() {
    if (this._abort) {
      this._abort.abort();
      this._abort = null;
    }
  }
}

/**
 * Register a Light-DOM custom element idempotently.
 * Safe to call in SSR/non-DOM environments and safe across duplicate imports.
 *
 * @param {string} tagName
 * @param {CustomElementConstructor} ElementClass
 */
export function registerSurfaceElement(tagName, ElementClass) {
  SURFACE_ELEMENT_REGISTRY.set(tagName, ElementClass);
  if (typeof customElements !== "undefined" && !customElements.get(tagName)) {
    customElements.define(tagName, ElementClass);
  }
}

const INTERACTIVE_SELECTOR =
  "a[href], button, input, select, textarea, summary, label, [tabindex]:not([tabindex='-1'])";

const FOCUSABLE_SELECTOR =
  "a[href], button:not(:disabled), input:not(:disabled), select:not(:disabled), textarea:not(:disabled), [tabindex]:not([tabindex='-1'])";

/**
 * Count extended grapheme clusters, matching Rust `unicode-segmentation`.
 * @param {string} text
 * @returns {number}
 */
function countGraphemes(text) {
  if (!text) return 0;
  if (typeof Intl !== "undefined" && typeof Intl.Segmenter === "function") {
    const segmenter = new Intl.Segmenter(undefined, { granularity: "grapheme" });
    let count = 0;
    for (const _ of segmenter.segment(text)) {
      count += 1;
    }
    return count;
  }
  return Array.from(text).length;
}

/**
 * Escape a string for safe inclusion inside a CSS attribute value selector.
 * @param {string} value
 * @returns {string}
 */
function escapeAttrValue(value) {
  if (typeof CSS !== "undefined" && typeof CSS.escape === "function") {
    return CSS.escape(value);
  }
  return value.replace(/["\\]/g, "\\$&");
}

/**
 * `<surface-button>`: Light-DOM enhancement for `.sm-button`.
 * Adds pointer/keyboard press feedback class toggles without inline styles.
 */
export class SurfaceButtonElement extends SurfaceElement {
  mount(signal) {
    const control = this.querySelector(".sm-button");
    if (!control) return;

    const isDisabled = () =>
      control.hasAttribute("disabled") ||
      control.getAttribute("aria-disabled") === "true";

    const pressOn = () => {
      if (!isDisabled()) {
        control.classList.add("sm-button--pressing");
      }
    };
    const pressOff = () => {
      control.classList.remove("sm-button--pressing");
    };

    control.addEventListener("pointerdown", pressOn, { signal });
    control.addEventListener("pointerup", pressOff, { signal });
    control.addEventListener("pointercancel", pressOff, { signal });
    control.addEventListener("pointerleave", pressOff, { signal });
    control.addEventListener("blur", pressOff, { signal });

    control.addEventListener(
      "keydown",
      (event) => {
        if (isDisabled()) return;
        const isButton = control.tagName === "BUTTON";
        if (event.key === "Enter" || (isButton && event.key === " ")) {
          pressOn();
        }
      },
      { signal }
    );

    control.addEventListener(
      "keyup",
      (event) => {
        if (event.key === "Enter" || event.key === " ") {
          pressOff();
        }
      },
      { signal }
    );
  }
}

/**
 * `<surface-text-field>`: Light-DOM enhancement for `.sm-text-field`.
 * - Live grapheme counter sync for `[data-sm-counter]`
 * - Auto-grow `<textarea>` fallback via `rows` when `field-sizing: content` is unavailable
 * - Face click delegation to focus the inner input
 */
export class SurfaceTextFieldElement extends SurfaceElement {
  mount(signal) {
    const root = this.querySelector(".sm-text-field");
    const input = this.querySelector(".sm-text-field__input");
    if (!root || !input) return;

    const counter = this.querySelector("[data-sm-counter]");
    const face = this.querySelector(".sm-text-field__face");
    const isGrow =
      root.classList.contains("sm-text-field--grow") &&
      input.tagName === "TEXTAREA";
    const supportsFieldSizing =
      typeof CSS !== "undefined" &&
      typeof CSS.supports === "function" &&
      CSS.supports("field-sizing", "content");

    const syncCounter = () => {
      if (!counter) return;
      const maxAttr = counter.getAttribute("data-sm-counter");
      const max = maxAttr ? Number.parseInt(maxAttr, 10) : Number.NaN;
      if (!Number.isFinite(max) || max <= 0) return;
      const count = countGraphemes(input.value);
      counter.textContent = `${count}/${max}`;
      const exceeded = !input.disabled && count > max;
      counter.classList.toggle("sm-text-field__count--error", exceeded);
      root.classList.toggle("sm-text-field--over-limit", exceeded);
    };

    const syncGrowRows = () => {
      if (!isGrow || supportsFieldSizing) return;
      const lines = input.value ? input.value.split("\n").length : 1;
      input.rows = Math.max(1, lines);
    };

    input.addEventListener(
      "input",
      () => {
        syncCounter();
        syncGrowRows();
      },
      { signal }
    );

    if (face) {
      face.addEventListener(
        "click",
        (event) => {
          if (input.disabled) return;
          const target = event.target;
          if (target instanceof Element && target.closest(INTERACTIVE_SELECTOR)) {
            return;
          }
          input.focus();
        },
        { signal }
      );
    }

    syncGrowRows();
  }
}

/**
 * `<surface-card>`: Light-DOM enhancement for `.sm-card`.
 * Delegates pointer press state and keyboard activation on interactive cards
 * without interfering with nested controls or text selection.
 */
export class SurfaceCardElement extends SurfaceElement {
  mount(signal) {
    const card = this.querySelector(".sm-card");
    if (!card) return;

    const isPress = card.classList.contains("sm-card--press");
    const isLink = card.classList.contains("sm-card--link");
    if (!isPress && !isLink) return;

    const target = isLink ? card.querySelector(".sm-card__target") : card;
    if (!target) return;

    const isDisabled = () =>
      card.classList.contains("sm-card--disabled") ||
      target.hasAttribute("disabled") ||
      target.getAttribute("aria-disabled") === "true";

    const pressOn = (event) => {
      if (isDisabled()) return;
      if (isLink && event.target instanceof Element) {
        const interactive = event.target.closest(INTERACTIVE_SELECTOR);
        if (interactive && interactive !== target) return;
      }
      card.classList.add("sm-card--pressing");
    };
    const pressOff = () => {
      card.classList.remove("sm-card--pressing");
    };

    card.addEventListener("pointerdown", pressOn, { signal });
    card.addEventListener("pointerup", pressOff, { signal });
    card.addEventListener("pointercancel", pressOff, { signal });
    card.addEventListener("pointerleave", pressOff, { signal });
    card.addEventListener("blur", pressOff, { signal });

    card.addEventListener(
      "keydown",
      (event) => {
        if (isDisabled()) return;
        if (event.target !== card && event.target !== target) return;
        if (event.key === "Enter" || (isPress && event.key === " ")) {
          card.classList.add("sm-card--pressing");
        }
      },
      { signal }
    );

    card.addEventListener(
      "keyup",
      (event) => {
        if (event.key === "Enter" || event.key === " ") {
          pressOff();
        }
      },
      { signal }
    );
  }
}

/**
 * `<surface-checkbox>`: Light-DOM enhancement for `.sm-checkbox`.
 * Synchronizes the IDL `indeterminate` property from `data-sm-indeterminate="true"`
 * and clears mixed state once the user toggles the checkbox.
 */
export class SurfaceCheckboxElement extends SurfaceElement {
  mount(signal) {
    const root = this.querySelector(".sm-checkbox");
    const input = this.querySelector("input.sm-checkbox__input");
    if (!root || !input) return;

    if (input.getAttribute("data-sm-indeterminate") === "true") {
      input.indeterminate = true;
    }

    input.addEventListener(
      "change",
      () => {
        input.indeterminate = false;
        input.removeAttribute("data-sm-indeterminate");
        if (input.getAttribute("aria-checked") === "mixed") {
          input.removeAttribute("aria-checked");
        }
        root.classList.remove("sm-checkbox--indeterminate");
      },
      { signal }
    );
  }
}

/**
 * `<surface-dialog>`: Light-DOM enhancement for native `<dialog class="sm-dialog">`.
 * Handles `[data-sm-dialog-open="<id>"]` triggers, `[data-sm-dialog-close]` buttons,
 * backdrop click dismissal, Escape key handling, and focus restoration on close.
 */
export class SurfaceDialogElement extends SurfaceElement {
  constructor() {
    super();
    /** @type {HTMLElement | null} */
    this._returnFocus = null;
  }

  mount(signal) {
    const dialog = this.querySelector("dialog.sm-dialog");
    if (!dialog) return;

    const dialogId = this.getAttribute("data-sm-dialog-id") || dialog.id;
    const surface = dialog.querySelector(".sm-dialog__surface");

    const openDialog = (trigger) => {
      this._returnFocus = trigger instanceof HTMLElement ? trigger : null;
      if (dialog.hasAttribute("open")) return;
      if (typeof dialog.showModal === "function") {
        dialog.showModal();
      } else {
        dialog.setAttribute("open", "");
      }
    };

    const closeDialog = (returnValue) => {
      if (!dialog.hasAttribute("open")) return;
      if (typeof dialog.close === "function") {
        dialog.close(returnValue);
      } else {
        dialog.removeAttribute("open");
        dialog.dispatchEvent(new Event("close"));
      }
    };

    if (dialogId) {
      document.addEventListener(
        "click",
        (event) => {
          const target = event.target;
          if (!(target instanceof Element)) return;
          const opener = target.closest(`[data-sm-dialog-open="${escapeAttrValue(dialogId)}"]`);
          if (!opener) return;
          if (
            opener.hasAttribute("disabled") ||
            opener.getAttribute("aria-disabled") === "true"
          ) {
            return;
          }
          event.preventDefault();
          openDialog(opener);
        },
        { signal }
      );
    }

    this.addEventListener(
      "click",
      (event) => {
        const target = event.target;
        if (!(target instanceof Element)) return;

        const closer = target.closest("[data-sm-dialog-close]");
        if (closer && this.contains(closer)) {
          event.preventDefault();
          const val = closer.getAttribute("data-sm-dialog-close") || "dismiss";
          closeDialog(val);
          return;
        }

        if (
          event.target === dialog &&
          dialog.getAttribute("data-sm-close-on-backdrop") !== "false"
        ) {
          if (surface) {
            const rect = surface.getBoundingClientRect();
            const inside =
              event.clientX >= rect.left &&
              event.clientX <= rect.right &&
              event.clientY >= rect.top &&
              event.clientY <= rect.bottom;
            if (inside) return;
          }
          closeDialog("backdrop");
        }
      },
      { signal }
    );

    dialog.addEventListener(
      "keydown",
      (event) => {
        if (event.key === "Escape" && dialog.hasAttribute("open")) {
          closeDialog("escape");
        }
      },
      { signal }
    );

    dialog.addEventListener(
      "close",
      () => {
        if (this._returnFocus && this._returnFocus.isConnected) {
          this._returnFocus.focus();
        }
        this._returnFocus = null;
      },
      { signal }
    );
  }
}

/**
 * `<surface-menu>`: Light-DOM enhancement for `.sm-menu`.
 * Handles trigger toggle (`aria-expanded`), outside-click & Escape dismissal,
 * and ArrowUp / ArrowDown / Home / End keyboard navigation across `[role="menuitem"]`.
 */
export class SurfaceMenuElement extends SurfaceElement {
  mount(signal) {
    const root = this.querySelector(".sm-menu");
    const triggerWrap = this.querySelector("[data-sm-menu-trigger]");
    const list = this.querySelector('[role="menu"]');
    if (!root || !triggerWrap || !list) return;

    const triggerControl =
      triggerWrap.querySelector("button, a[href], [tabindex]") || triggerWrap;

    if (list.id) {
      triggerControl.setAttribute("aria-controls", list.id);
    }
    triggerControl.setAttribute("aria-haspopup", "menu");

    const isOpen = () => !list.hidden;

    const enabledItems = () =>
      Array.from(list.querySelectorAll('[role="menuitem"]')).filter(
        (el) =>
          !el.hasAttribute("disabled") &&
          el.getAttribute("aria-disabled") !== "true"
      );

    const setOpen = (next, focusIndex) => {
      list.hidden = !next;
      root.classList.toggle("sm-menu--open", next);
      triggerControl.setAttribute("aria-expanded", next ? "true" : "false");
      if (next && typeof focusIndex === "number") {
        const items = enabledItems();
        if (items.length > 0) {
          const clamped = ((focusIndex % items.length) + items.length) % items.length;
          items[clamped].focus();
        }
      }
    };

    triggerControl.setAttribute("aria-expanded", isOpen() ? "true" : "false");

    triggerWrap.addEventListener(
      "click",
      (event) => {
        if (
          triggerControl.hasAttribute("disabled") ||
          triggerControl.getAttribute("aria-disabled") === "true"
        ) {
          return;
        }
        event.preventDefault();
        if (isOpen()) {
          setOpen(false);
        } else {
          setOpen(true, 0);
        }
      },
      { signal }
    );

    triggerWrap.addEventListener(
      "keydown",
      (event) => {
        if (event.key === "ArrowDown") {
          event.preventDefault();
          setOpen(true, 0);
        } else if (event.key === "ArrowUp") {
          event.preventDefault();
          const items = enabledItems();
          setOpen(true, Math.max(0, items.length - 1));
        } else if (event.key === "Escape" && isOpen()) {
          event.preventDefault();
          setOpen(false);
        }
      },
      { signal }
    );

    list.addEventListener(
      "keydown",
      (event) => {
        const items = enabledItems();
        if (items.length === 0) return;
        const currentIndex = items.indexOf(document.activeElement);

        if (event.key === "ArrowDown") {
          event.preventDefault();
          const next = currentIndex < 0 ? 0 : (currentIndex + 1) % items.length;
          items[next].focus();
        } else if (event.key === "ArrowUp") {
          event.preventDefault();
          const prev =
            currentIndex < 0
              ? items.length - 1
              : (currentIndex - 1 + items.length) % items.length;
          items[prev].focus();
        } else if (event.key === "Home") {
          event.preventDefault();
          items[0].focus();
        } else if (event.key === "End") {
          event.preventDefault();
          items[items.length - 1].focus();
        } else if (event.key === "Escape") {
          event.preventDefault();
          setOpen(false);
          if (triggerControl instanceof HTMLElement) {
            triggerControl.focus();
          }
        } else if (event.key === "Tab") {
          setOpen(false);
        }
      },
      { signal }
    );

    list.addEventListener(
      "click",
      (event) => {
        const target = event.target;
        if (!(target instanceof Element)) return;
        const item = target.closest('[role="menuitem"]');
        if (!item) return;
        if (
          item.hasAttribute("disabled") ||
          item.getAttribute("aria-disabled") === "true"
        ) {
          event.preventDefault();
          return;
        }
        setOpen(false);
      },
      { signal }
    );

    document.addEventListener(
      "click",
      (event) => {
        if (!isOpen()) return;
        const target = event.target;
        if (target instanceof Node && !this.contains(target)) {
          setOpen(false);
        }
      },
      { signal }
    );
  }
}

/**
 * `<surface-tabs>`: Light-DOM enhancement for `.sm-tabs`.
 * Handles tab click and ArrowLeft / ArrowRight / Home / End switching, updating
 * `aria-selected`, `tabindex`, and panel `hidden` state without requiring WASM.
 */
export class SurfaceTabsElement extends SurfaceElement {
  mount(signal) {
    const root = this.querySelector(".sm-tabs");
    const tablist = this.querySelector('[role="tablist"]');
    if (!root || !tablist) return;

    const allTabs = () => Array.from(tablist.querySelectorAll('[role="tab"]'));
    const enabledTabs = () => allTabs().filter((tab) => !tab.hasAttribute("disabled"));

    const activateTab = (targetTab, shouldFocus) => {
      if (targetTab.hasAttribute("disabled")) return;
      const tabs = allTabs();
      for (const tab of tabs) {
        const selected = tab === targetTab;
        tab.setAttribute("aria-selected", selected ? "true" : "false");
        tab.setAttribute("tabindex", selected ? "0" : "-1");
        tab.classList.toggle("sm-tabs__tab--active", selected);

        const panelId = tab.getAttribute("aria-controls");
        if (panelId) {
          const panel = document.getElementById(panelId);
          if (panel) {
            panel.hidden = !selected;
          }
        }
      }
      if (shouldFocus && targetTab instanceof HTMLElement) {
        targetTab.focus();
      }
      root.dispatchEvent(new Event("change", { bubbles: true }));
    };

    tablist.addEventListener(
      "click",
      (event) => {
        const target = event.target;
        if (!(target instanceof Element)) return;
        const tab = target.closest('[role="tab"]');
        if (!tab || !tablist.contains(tab)) return;
        activateTab(tab, false);
      },
      { signal }
    );

    tablist.addEventListener(
      "keydown",
      (event) => {
        const tabs = enabledTabs();
        if (tabs.length === 0) return;
        const target = event.target;
        if (!(target instanceof Element)) return;
        const currentTab = target.closest('[role="tab"]');
        if (!currentTab) return;
        const currentIndex = tabs.indexOf(currentTab);
        if (currentIndex < 0) return;

        const isRtl =
          typeof getComputedStyle === "function" &&
          getComputedStyle(tablist).direction === "rtl";

        let nextIndex = -1;
        if (event.key === "ArrowRight") {
          nextIndex = isRtl
            ? (currentIndex - 1 + tabs.length) % tabs.length
            : (currentIndex + 1) % tabs.length;
        } else if (event.key === "ArrowLeft") {
          nextIndex = isRtl
            ? (currentIndex + 1) % tabs.length
            : (currentIndex - 1 + tabs.length) % tabs.length;
        } else if (event.key === "Home") {
          nextIndex = 0;
        } else if (event.key === "End") {
          nextIndex = tabs.length - 1;
        }

        if (nextIndex >= 0) {
          event.preventDefault();
          activateTab(tabs[nextIndex], true);
        }
      },
      { signal }
    );
  }
}

/**
 * `<surface-table>`: Light-DOM enhancement for `.sm-table`.
 * Synchronizes `[data-sm-select-all]` checkbox with row selection checkboxes
 * and keeps row `aria-selected` / `.sm-table__row--selected` classes in sync.
 */
export class SurfaceTableElement extends SurfaceElement {
  mount(signal) {
    const selectAllMarker = this.querySelector("[data-sm-select-all]");
    if (!selectAllMarker) return;

    const selectAll =
      selectAllMarker instanceof HTMLInputElement &&
      selectAllMarker.type === "checkbox"
        ? selectAllMarker
        : selectAllMarker.querySelector('input[type="checkbox"]');
    if (!selectAll) return;

    const rowCheckboxes = () =>
      Array.from(
        this.querySelectorAll(
          'tbody [data-sm-row-select] input[type="checkbox"]:not(:disabled)'
        )
      );

    const syncRowVisual = (checkbox) => {
      const row = checkbox.closest("tr");
      if (!row) return;
      row.classList.toggle("sm-table__row--selected", checkbox.checked);
      row.setAttribute("aria-selected", checkbox.checked ? "true" : "false");
    };

    const syncSelectAll = () => {
      const boxes = rowCheckboxes();
      if (boxes.length === 0) {
        selectAll.checked = false;
        selectAll.indeterminate = false;
        return;
      }
      const checkedCount = boxes.filter((cb) => cb.checked).length;
      selectAll.checked = checkedCount === boxes.length;
      selectAll.indeterminate = checkedCount > 0 && checkedCount < boxes.length;
    };

    selectAll.addEventListener(
      "change",
      () => {
        const next = selectAll.checked;
        selectAll.indeterminate = false;
        for (const cb of rowCheckboxes()) {
          if (cb.checked !== next) {
            cb.checked = next;
            syncRowVisual(cb);
            cb.dispatchEvent(new Event("change", { bubbles: true }));
          } else {
            syncRowVisual(cb);
          }
        }
      },
      { signal }
    );

    this.addEventListener(
      "change",
      (event) => {
        const target = event.target;
        if (
          !(target instanceof HTMLInputElement) ||
          target.type !== "checkbox" ||
          target === selectAll
        ) {
          return;
        }
        if (!target.closest("[data-sm-row-select]")) return;
        syncRowVisual(target);
        syncSelectAll();
      },
      { signal }
    );

    syncSelectAll();
  }
}

/**
 * `<surface-drawer>`: Light-DOM enhancement for `.sm-drawer`.
 * Handles `[data-sm-drawer-toggle="<id>"]`, `[data-sm-drawer-close]` (including
 * scrim backdrop), Escape dismissal, and focus management.
 */
export class SurfaceDrawerElement extends SurfaceElement {
  constructor() {
    super();
    /** @type {HTMLElement | null} */
    this._returnFocus = null;
  }

  mount(signal) {
    const drawer = this.querySelector(".sm-drawer");
    const panel = this.querySelector(".sm-drawer__panel");
    if (!drawer || !panel) return;

    const drawerId = this.getAttribute("data-sm-drawer-id") || drawer.id;
    const isModal = drawer.classList.contains("sm-drawer--modal");

    const isOpen = () => drawer.classList.contains("sm-drawer--open");

    const syncToggleAttrs = (open) => {
      if (!drawerId) return;
      const toggles = document.querySelectorAll(
        `[data-sm-drawer-toggle="${escapeAttrValue(drawerId)}"]`
      );
      for (const toggle of toggles) {
        toggle.setAttribute("aria-expanded", open ? "true" : "false");
        toggle.setAttribute("aria-controls", drawerId);
      }
    };

    const setOpen = (next, trigger) => {
      const wasOpen = isOpen();
      drawer.classList.toggle("sm-drawer--open", next);
      drawer.setAttribute("data-sm-open", next ? "true" : "false");
      syncToggleAttrs(next);

      if (next && !wasOpen) {
        this._returnFocus = trigger instanceof HTMLElement ? trigger : null;
        if (isModal) {
          const firstFocusable = panel.querySelector(FOCUSABLE_SELECTOR);
          if (firstFocusable instanceof HTMLElement) {
            firstFocusable.focus();
          }
        }
      } else if (!next && wasOpen) {
        if (this._returnFocus && this._returnFocus.isConnected) {
          this._returnFocus.focus();
        }
        this._returnFocus = null;
      }
    };

    syncToggleAttrs(isOpen());

    if (drawerId) {
      document.addEventListener(
        "click",
        (event) => {
          const target = event.target;
          if (!(target instanceof Element)) return;
          const toggle = target.closest(
            `[data-sm-drawer-toggle="${escapeAttrValue(drawerId)}"]`
          );
          if (!toggle) return;
          event.preventDefault();
          setOpen(!isOpen(), toggle);
        },
        { signal }
      );
    }

    this.addEventListener(
      "click",
      (event) => {
        const target = event.target;
        if (!(target instanceof Element)) return;
        const closer = target.closest("[data-sm-drawer-close]");
        if (closer && this.contains(closer)) {
          event.preventDefault();
          setOpen(false, null);
        }
      },
      { signal }
    );

    document.addEventListener(
      "keydown",
      (event) => {
        if (event.key === "Escape" && isOpen() && isModal) {
          event.preventDefault();
          setOpen(false, null);
        }
      },
      { signal }
    );
  }
}

/**
 * `<surface-snackbar>`: Light-DOM enhancement for `.sm-snackbar`.
 * Handles `[data-sm-snackbar-dismiss]` clicks and optional `data-sm-timeout-ms`
 * auto-dismiss (pausing on hover/focus).
 */
export class SurfaceSnackbarElement extends SurfaceElement {
  constructor() {
    super();
    /** @type {ReturnType<typeof setTimeout> | null} */
    this._timer = null;
  }

  mount(signal) {
    const snackbar = this.querySelector(".sm-snackbar");
    if (!snackbar) return;

    const clearTimer = () => {
      if (this._timer !== null) {
        clearTimeout(this._timer);
        this._timer = null;
      }
    };

    const dismiss = () => {
      clearTimer();
      if (snackbar.hidden) return;
      snackbar.hidden = true;
      snackbar.classList.remove("sm-snackbar--open");
      snackbar.dispatchEvent(new Event("close"));
    };

    const startTimer = () => {
      clearTimer();
      if (snackbar.hidden) return;
      const raw = snackbar.getAttribute("data-sm-timeout-ms");
      const ms = raw ? Number.parseInt(raw, 10) : Number.NaN;
      if (!Number.isFinite(ms) || ms <= 0) return;
      this._timer = setTimeout(dismiss, ms);
    };

    this.addEventListener(
      "click",
      (event) => {
        const target = event.target;
        if (!(target instanceof Element)) return;
        const closer = target.closest("[data-sm-snackbar-dismiss]");
        if (closer && this.contains(closer)) {
          event.preventDefault();
          dismiss();
        }
      },
      { signal }
    );

    snackbar.addEventListener("pointerenter", clearTimer, { signal });
    snackbar.addEventListener("focusin", clearTimer, { signal });
    snackbar.addEventListener("pointerleave", startTimer, { signal });
    snackbar.addEventListener("focusout", startTimer, { signal });

    startTimer();
  }

  unmount() {
    if (this._timer !== null) {
      clearTimeout(this._timer);
      this._timer = null;
    }
  }
}

/**
 * Define all registered Surface custom elements in the browser registry.
 */
export function defineSurfaceElements() {
  registerSurfaceElement("surface-button", SurfaceButtonElement);
  registerSurfaceElement("surface-text-field", SurfaceTextFieldElement);
  registerSurfaceElement("surface-card", SurfaceCardElement);
  registerSurfaceElement("surface-checkbox", SurfaceCheckboxElement);
  registerSurfaceElement("surface-dialog", SurfaceDialogElement);
  registerSurfaceElement("surface-menu", SurfaceMenuElement);
  registerSurfaceElement("surface-tabs", SurfaceTabsElement);
  registerSurfaceElement("surface-table", SurfaceTableElement);
  registerSurfaceElement("surface-drawer", SurfaceDrawerElement);
  registerSurfaceElement("surface-snackbar", SurfaceSnackbarElement);
}

// Auto-define when loaded in a browser module graph.
defineSurfaceElements();

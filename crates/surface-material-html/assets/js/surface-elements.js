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

const OPEN_INNER_OVERLAY_SELECTOR =
  ".sm-menu--open, .sm-split-button--open, .sm-fab-menu--open, .sm-tooltip--open, .sm-search--open, .sm-date-picker--open";

const TYPEAHEAD_TIMEOUT_MS = 500;
const VIEWPORT_SAFE_INSET = 8;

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
 * @param {Element} el
 * @returns {boolean}
 */
function isDisabledEl(el) {
  return (
    el.hasAttribute("disabled") || el.getAttribute("aria-disabled") === "true"
  );
}

/**
 * @param {Element} el
 * @returns {boolean}
 */
function isRtl(el) {
  return (
    typeof getComputedStyle === "function" &&
    getComputedStyle(el).direction === "rtl"
  );
}

/**
 * @returns {boolean}
 */
function prefersReducedMotion() {
  return (
    typeof matchMedia === "function" &&
    matchMedia("(prefers-reduced-motion: reduce)").matches
  );
}

/**
 * @returns {boolean}
 */
function supportsHover() {
  return (
    typeof matchMedia !== "function" || matchMedia("(hover: hover)").matches
  );
}

/**
 * Whether `el` has keyboard (`:focus-visible`) focus. Browsers without the
 * selector count every focus as visible.
 * @param {EventTarget | null} el
 * @returns {boolean}
 */
function isFocusVisible(el) {
  if (!(el instanceof Element)) return false;
  try {
    return el.matches(":focus-visible");
  } catch (_error) {
    return true;
  }
}

/**
 * Whether `el` edits text, so arrow, Home and End keys move its caret.
 * @param {Element} el
 * @returns {boolean}
 */
function isTextEntry(el) {
  if (el instanceof HTMLElement && el.isContentEditable) return true;
  if (el.tagName === "TEXTAREA") return true;
  if (el.tagName !== "INPUT") return false;
  const type = (el.getAttribute("type") || "text").toLowerCase();
  return ![
    "button",
    "checkbox",
    "color",
    "file",
    "hidden",
    "image",
    "radio",
    "reset",
    "submit",
  ].includes(type);
}

/**
 * Check if an inner anchored overlay that holds focus is open inside a modal
 * container (used for Escape layer isolation).
 *
 * Only an overlay that contains `document.activeElement` counts. An overlay
 * that stayed open after focus left it cannot receive the Escape key, so it
 * must not stop the outer layer from closing.
 * @param {Element} container
 * @returns {boolean}
 */
function hasOpenInnerOverlay(container) {
  return findFocusedInnerOverlay(container) !== null;
}

/**
 * @param {Element} container
 * @returns {Element | null}
 */
function findFocusedInnerOverlay(container) {
  const active = typeof document !== "undefined" ? document.activeElement : null;
  if (!active) return null;
  for (const overlay of container.querySelectorAll(OPEN_INNER_OVERLAY_SELECTOR)) {
    if (overlay.contains(active)) return overlay;
  }
  return null;
}

/**
 * A close request (`cancel` event without a key, such as the Android back
 * gesture) on a modal: close the focused inner overlay first by sending it
 * the Escape key its own handler listens for.
 * @param {Element} container
 * @param {Event} event
 */
function closeInnerOverlayOnCancel(container, event) {
  if (!hasOpenInnerOverlay(container)) return;
  event.preventDefault();
  const active = document.activeElement;
  if (active) {
    active.dispatchEvent(
      new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true })
    );
  }
}

/**
 * Close an overlay when focus leaves its host element.
 * @param {Element} host
 * @param {() => void} close
 * @param {AbortSignal} signal
 */
function closeOnFocusOut(host, close, signal) {
  // A press inside the host can blur to `<body>` (a non-focusable option)
  // before its click lands. Keep the overlay open until that click is done.
  let pressInside = false;
  host.addEventListener(
    "pointerdown",
    () => {
      pressInside = true;
    },
    { signal, capture: true }
  );
  const endPress = () => {
    setTimeout(() => {
      pressInside = false;
    }, 0);
  };
  document.addEventListener("pointerup", endPress, { signal, capture: true });
  document.addEventListener("pointercancel", endPress, { signal, capture: true });
  host.addEventListener(
    "focusout",
    (event) => {
      if (pressInside) return;
      const next = /** @type {FocusEvent} */ (event).relatedTarget;
      if (next instanceof Node) {
        if (!host.contains(next)) close();
        return;
      }
      // No related target: focus left the document, or the focused node was
      // removed while its content rebuilt. Decide once focus has settled.
      setTimeout(() => {
        if (!pressInside && !host.contains(document.activeElement)) close();
      }, 0);
    },
    { signal }
  );
}

/**
 * Enforce roving tabindex across a list of composite widget items.
 * @param {HTMLElement[]} items
 * @param {number} activeIndex
 * @param {boolean} shouldFocus
 */
function applyRovingTabindex(items, activeIndex, shouldFocus) {
  if (items.length === 0) return;
  const clamped = ((activeIndex % items.length) + items.length) % items.length;
  for (let i = 0; i < items.length; i += 1) {
    items[i].setAttribute("tabindex", i === clamped ? "0" : "-1");
  }
  if (shouldFocus && items[clamped] instanceof HTMLElement) {
    items[clamped].focus();
  }
}

/**
 * Create a 500ms prefix typeahead matcher for menu-like widgets.
 * @param {() => HTMLElement[]} getItems
 * @param {(item: HTMLElement) => string} getLabel
 * @param {(items: HTMLElement[], index: number) => void} onMatch
 */
function createTypeahead(getItems, getLabel, onMatch) {
  let buffer = "";
  /** @type {ReturnType<typeof setTimeout> | null} */
  let timer = null;

  const reset = () => {
    buffer = "";
    if (timer !== null) {
      clearTimeout(timer);
      timer = null;
    }
  };

  /**
   * @param {KeyboardEvent} event
   * @returns {boolean} true when consumed by typeahead
   */
  const handleKey = (event) => {
    if (event.ctrlKey || event.metaKey || event.altKey) return false;
    const key = event.key;
    if (key.length !== 1) return false;
    if (key === " " && buffer.length === 0) return false;

    const items = getItems();
    if (items.length === 0) return false;

    const ch = key.toLowerCase();
    const isRepeat = buffer.length === 1 && buffer === ch;
    const nextBuffer = isRepeat ? ch : buffer + ch;
    buffer = nextBuffer;

    if (timer !== null) clearTimeout(timer);
    timer = setTimeout(reset, TYPEAHEAD_TIMEOUT_MS);

    const activeIdx = items.indexOf(/** @type {HTMLElement} */ (document.activeElement));
    // A single character searches from the next item (WAI-ARIA APG, and the
    // Canvas `MenuTypeahead`); a longer prefix keeps the current item.
    const startIdx =
      nextBuffer.length === 1
        ? (activeIdx + 1) % items.length
        : Math.max(0, activeIdx);

    for (let offset = 0; offset < items.length; offset += 1) {
      const idx = (startIdx + offset) % items.length;
      const label = getLabel(items[idx]).trim().toLowerCase();
      if (label.startsWith(nextBuffer)) {
        event.preventDefault();
        onMatch(items, idx);
        return true;
      }
    }

    if (nextBuffer.length > 1) {
      // Fallback to matching just the newly typed character.
      buffer = ch;
      for (let offset = 1; offset <= items.length; offset += 1) {
        const idx = (Math.max(0, activeIdx) + offset) % items.length;
        const label = getLabel(items[idx]).trim().toLowerCase();
        if (label.startsWith(ch)) {
          event.preventDefault();
          onMatch(items, idx);
          return true;
        }
      }
    }
    return false;
  };

  return { handleKey, reset };
}

/**
 * Compute viewport collision flip using `data-sm-placement` and `data-sm-align`
 * attributes only (zero inline styles).
 * @param {Element} anchorEl
 * @param {Element} popupEl
 * @param {Element} rootEl
 * @param {"below" | "above"} preferredVertical
 * @param {"start" | "end"} preferredAlign
 */
function applyViewportFlip(
  anchorEl,
  popupEl,
  rootEl,
  preferredVertical,
  preferredAlign
) {
  if (typeof window === "undefined") return;
  const anchorRect = anchorEl.getBoundingClientRect();
  const popupRect = popupEl.getBoundingClientRect();
  const vw = window.innerWidth || 0;
  const vh = window.innerHeight || 0;
  if (vw === 0 || vh === 0) return;

  const spaceBelow = vh - anchorRect.bottom - VIEWPORT_SAFE_INSET;
  const spaceAbove = anchorRect.top - VIEWPORT_SAFE_INSET;
  let vertical = preferredVertical;
  if (vertical === "below" && popupRect.height > spaceBelow && spaceAbove > spaceBelow) {
    vertical = "above";
  } else if (vertical === "above" && popupRect.height > spaceAbove && spaceBelow > spaceAbove) {
    vertical = "below";
  }

  const rtl = isRtl(rootEl);
  let align = preferredAlign;
  const spaceFromStart = rtl
    ? anchorRect.right - VIEWPORT_SAFE_INSET
    : vw - anchorRect.left - VIEWPORT_SAFE_INSET;
  const spaceFromEnd = rtl
    ? vw - anchorRect.left - VIEWPORT_SAFE_INSET
    : anchorRect.right - VIEWPORT_SAFE_INSET;
  if (align === "start" && popupRect.width > spaceFromStart && spaceFromEnd > spaceFromStart) {
    align = "end";
  } else if (align === "end" && popupRect.width > spaceFromEnd && spaceFromStart > spaceFromEnd) {
    align = "start";
  }

  const combined =
    vertical === "above"
      ? align === "end"
        ? "top-end"
        : "top-start"
      : align === "end"
        ? "bottom-end"
        : "bottom-start";
  rootEl.setAttribute("data-sm-placement", combined);
  rootEl.setAttribute("data-sm-align", align);
}

/**
 * Shared controller for anchored menus (`<surface-menu>`, `<surface-split-button>`, `<surface-fab-menu>`).
 * @param {{
 *   host: HTMLElement,
 *   root: Element,
 *   trigger: HTMLElement,
 *   list: HTMLElement,
 *   openClass: string,
 *   preferredVertical: "below" | "above",
 *   preferredAlign: "start" | "end",
 *   onOpenChange?: (open: boolean) => void,
 *   signal: AbortSignal,
 * }} cfg
 */
function attachMenuController(cfg) {
  const {
    host,
    root,
    trigger,
    list,
    openClass,
    preferredVertical,
    preferredAlign,
    onOpenChange,
    signal,
  } = cfg;

  if (list.id) {
    trigger.setAttribute("aria-controls", list.id);
  }
  trigger.setAttribute("aria-haspopup", "menu");

  const isOpen = () => !list.hidden;
  const enabledItems = () =>
    /** @type {HTMLElement[]} */ (
      Array.from(
        list.querySelectorAll(
          '[role="menuitem"], [role="menuitemradio"], [role="menuitemcheckbox"]'
        )
      ).filter((el) => !isDisabledEl(el))
    );

  const typeahead = createTypeahead(
    enabledItems,
    (el) => el.textContent || "",
    (items, idx) => applyRovingTabindex(items, idx, true)
  );

  const setOpen = (next, focusIndex, restoreFocus) => {
    list.hidden = !next;
    root.classList.toggle(openClass, next);
    trigger.setAttribute("aria-expanded", next ? "true" : "false");
    if (typeof onOpenChange === "function") {
      onOpenChange(next);
    }

    if (next) {
      applyViewportFlip(trigger, list, root, preferredVertical, preferredAlign);
      const items = enabledItems();
      if (items.length > 0) {
        const targetIdx = typeof focusIndex === "number" ? focusIndex : 0;
        applyRovingTabindex(items, targetIdx, typeof focusIndex === "number");
      }
    } else {
      typeahead.reset();
      if (restoreFocus && trigger.isConnected) {
        trigger.focus();
      }
    }
  };

  trigger.setAttribute("aria-expanded", isOpen() ? "true" : "false");
  const initialItems = enabledItems();
  if (initialItems.length > 0) {
    applyRovingTabindex(initialItems, 0, false);
  }

  trigger.addEventListener(
    "click",
    (event) => {
      if (isDisabledEl(trigger)) return;
      event.preventDefault();
      if (isOpen()) {
        setOpen(false, undefined, true);
      } else {
        setOpen(true, 0, false);
      }
    },
    { signal }
  );

  trigger.addEventListener(
    "keydown",
    (event) => {
      if (isDisabledEl(trigger)) return;
      if (event.key === "ArrowDown") {
        event.preventDefault();
        setOpen(true, 0, false);
      } else if (event.key === "ArrowUp") {
        event.preventDefault();
        const items = enabledItems();
        setOpen(true, Math.max(0, items.length - 1), false);
      }
    },
    { signal }
  );

  // Handle Escape on `root` so any focused descendant inside the open menu
  // container (trigger, list, split-button leading action, etc.) closes the
  // menu first and isolates Escape from enclosing modals.
  root.addEventListener(
    "keydown",
    (event) => {
      if (event.key === "Escape" && isOpen() && !event.defaultPrevented) {
        event.preventDefault();
        event.stopPropagation();
        setOpen(false, undefined, true);
      }
    },
    { signal }
  );

  list.addEventListener(
    "keydown",
    (event) => {
      if (event.key === "Tab") {
        setOpen(false, undefined, false);
        return;
      }

      const items = enabledItems();
      if (items.length === 0) return;
      const currentIndex = items.indexOf(/** @type {HTMLElement} */ (document.activeElement));

      if (event.key === "ArrowDown") {
        event.preventDefault();
        const next = currentIndex < 0 ? 0 : (currentIndex + 1) % items.length;
        applyRovingTabindex(items, next, true);
      } else if (event.key === "ArrowUp") {
        event.preventDefault();
        const prev =
          currentIndex < 0
            ? items.length - 1
            : (currentIndex - 1 + items.length) % items.length;
        applyRovingTabindex(items, prev, true);
      } else if (event.key === "Home") {
        event.preventDefault();
        applyRovingTabindex(items, 0, true);
      } else if (event.key === "End") {
        event.preventDefault();
        applyRovingTabindex(items, items.length - 1, true);
      } else {
        typeahead.handleKey(event);
      }
    },
    { signal }
  );

  list.addEventListener(
    "click",
    (event) => {
      const target = event.target;
      if (!(target instanceof Element)) return;
      const item = target.closest(
        '[role="menuitem"], [role="menuitemradio"], [role="menuitemcheckbox"]'
      );
      if (!item) return;
      if (isDisabledEl(item)) {
        event.preventDefault();
        return;
      }
      const role = item.getAttribute("role");
      if (role === "menuitemcheckbox") {
        const checked = item.getAttribute("aria-checked") === "true";
        item.setAttribute("aria-checked", checked ? "false" : "true");
        return;
      }
      setOpen(false, undefined, true);
    },
    { signal }
  );

  document.addEventListener(
    "click",
    (event) => {
      if (!isOpen()) return;
      const target = event.target;
      if (target instanceof Node && !host.contains(target)) {
        setOpen(false, undefined, false);
      }
    },
    { signal }
  );

  signal.addEventListener("abort", () => typeahead.reset());
  return { setOpen, isOpen };
}

/**
 * Trap Tab focus within a modal panel element.
 * @param {Element} panel
 * @param {KeyboardEvent} event
 */
function trapFocusInPanel(panel, event) {
  if (event.key !== "Tab") return;
  const focusables = /** @type {HTMLElement[]} */ (
    Array.from(panel.querySelectorAll(FOCUSABLE_SELECTOR)).filter(
      (el) => el instanceof HTMLElement && !el.hidden
    )
  );
  if (focusables.length === 0) return;
  const first = focusables[0];
  const last = focusables[focusables.length - 1];
  if (event.shiftKey && document.activeElement === first) {
    event.preventDefault();
    last.focus();
  } else if (!event.shiftKey && document.activeElement === last) {
    event.preventDefault();
    first.focus();
  }
}

// ---------------------------------------------------------------------------
// Core 10 Custom Elements
// ---------------------------------------------------------------------------

/**
 * `<surface-button>`: Light-DOM enhancement for `.sm-button`.
 * Adds pointer/keyboard press feedback class toggles for Expressive corner morph.
 */
export class SurfaceButtonElement extends SurfaceElement {
  mount(signal) {
    const control = this.querySelector(".sm-button");
    if (!control) return;

    const pressOn = () => {
      if (!isDisabledEl(control)) {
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
        if (isDisabledEl(control)) return;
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
      card.classList.contains("sm-card--disabled") || isDisabledEl(target);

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
 * Includes Escape layer isolation so inner open menus/tooltips/popups close first.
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
          const opener = target.closest(
            `[data-sm-dialog-open="${escapeAttrValue(dialogId)}"]`
          );
          if (!opener || isDisabledEl(opener)) return;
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
      "cancel",
      (event) => closeInnerOverlayOnCancel(dialog, event),
      { signal }
    );

    dialog.addEventListener(
      "keydown",
      (event) => {
        if (event.key === "Escape" && dialog.hasAttribute("open")) {
          if (event.defaultPrevented || hasOpenInnerOverlay(dialog)) {
            return;
          }
          event.preventDefault();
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
 * Roving tabindex, 500ms typeahead, viewport collision flip, Escape isolation,
 * outside-click dismiss, and mandatory focus restoration to trigger.
 */
export class SurfaceMenuElement extends SurfaceElement {
  mount(signal) {
    const root = this.querySelector(".sm-menu");
    const triggerWrap = this.querySelector("[data-sm-menu-trigger]");
    const list = /** @type {HTMLElement | null} */ (
      this.querySelector('[role="menu"]')
    );
    if (!root || !triggerWrap || !list) return;

    const triggerControl = /** @type {HTMLElement} */ (
      triggerWrap.querySelector("button, a[href], [tabindex]") || triggerWrap
    );
    const preferredVertical =
      root.classList.contains("sm-menu--top-start") ||
      root.classList.contains("sm-menu--top-end")
        ? "above"
        : "below";
    const preferredAlign =
      root.classList.contains("sm-menu--bottom-end") ||
      root.classList.contains("sm-menu--top-end")
        ? "end"
        : "start";

    attachMenuController({
      host: this,
      root,
      trigger: triggerControl,
      list,
      openClass: "sm-menu--open",
      preferredVertical,
      preferredAlign,
      signal,
    });
  }
}

/**
 * `<surface-tabs>`: Light-DOM enhancement for `.sm-tabs`.
 */
export class SurfaceTabsElement extends SurfaceElement {
  mount(signal) {
    const root = this.querySelector(".sm-tabs");
    const tablist = this.querySelector('[role="tablist"]');
    if (!root || !tablist) return;

    const allTabs = () => Array.from(tablist.querySelectorAll('[role="tab"]'));
    const enabledTabs = () => allTabs().filter((tab) => !isDisabledEl(tab));

    const activateTab = (targetTab, shouldFocus) => {
      if (isDisabledEl(targetTab)) return;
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

        const rtl = isRtl(tablist);
        let nextIndex = -1;
        if (event.key === "ArrowRight") {
          nextIndex = rtl
            ? (currentIndex - 1 + tabs.length) % tabs.length
            : (currentIndex + 1) % tabs.length;
        } else if (event.key === "ArrowLeft") {
          nextIndex = rtl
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
 * Includes modal focus trap, Escape layer isolation, and focus restoration.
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

    panel.addEventListener(
      "keydown",
      (event) => {
        if (isOpen() && isModal) {
          trapFocusInPanel(panel, event);
        }
      },
      { signal }
    );

    document.addEventListener(
      "keydown",
      (event) => {
        if (event.key === "Escape" && isOpen() && isModal) {
          if (event.defaultPrevented || hasOpenInnerOverlay(drawer)) {
            return;
          }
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

// ---------------------------------------------------------------------------
// Extended 15 Custom Elements (40-family MD3 Parity)
// ---------------------------------------------------------------------------

/**
 * `<surface-icon-button>`: Press corner morph and client-managed toggle sync.
 */
export class SurfaceIconButtonElement extends SurfaceElement {
  mount(signal) {
    const control = this.querySelector(".sm-icon-button");
    if (!control) return;

    const pressOn = () => {
      if (!isDisabledEl(control)) {
        control.classList.add("sm-icon-button--pressing");
      }
    };
    const pressOff = () => {
      control.classList.remove("sm-icon-button--pressing");
    };

    control.addEventListener("pointerdown", pressOn, { signal });
    control.addEventListener("pointerup", pressOff, { signal });
    control.addEventListener("pointercancel", pressOff, { signal });
    control.addEventListener("pointerleave", pressOff, { signal });
    control.addEventListener("blur", pressOff, { signal });

    control.addEventListener(
      "keydown",
      (event) => {
        if (isDisabledEl(control)) return;
        if (event.key === "Enter" || (control.tagName === "BUTTON" && event.key === " ")) {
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

    if (
      control.getAttribute("data-sm-toggle") === "client" &&
      control.hasAttribute("aria-pressed")
    ) {
      control.addEventListener(
        "click",
        () => {
          if (isDisabledEl(control)) return;
          const next = control.getAttribute("aria-pressed") !== "true";
          control.setAttribute("aria-pressed", next ? "true" : "false");
          control.classList.toggle("sm-icon-button--selected", next);
          const unSel = control.querySelector(".sm-icon-button__icon-slot--unselected");
          const sel = control.querySelector(".sm-icon-button__icon-slot--selected");
          if (unSel instanceof HTMLElement) unSel.hidden = next;
          if (sel instanceof HTMLElement) sel.hidden = !next;
          control.dispatchEvent(new Event("change", { bubbles: true }));
        },
        { signal }
      );
    }
  }
}

/**
 * `<surface-segmented-button>`: Roving tabindex, RTL arrows, single/multi selection.
 */
export class SurfaceSegmentedButtonElement extends SurfaceElement {
  mount(signal) {
    const root = this.querySelector(".sm-segmented");
    if (!root) return;

    const isMulti = this.getAttribute("data-sm-selection") === "multiple";
    const showCheck = this.getAttribute("data-sm-show-check") !== "false";

    const allItems = () =>
      /** @type {HTMLElement[]} */ (
        Array.from(root.querySelectorAll(".sm-segmented__item"))
      );
    const enabledItems = () => allItems().filter((el) => !isDisabledEl(el));

    const syncItemVisual = (item, selected) => {
      item.classList.toggle("sm-segmented__item--selected", selected);
      if (isMulti) {
        item.setAttribute("aria-pressed", selected ? "true" : "false");
      } else {
        item.setAttribute("aria-checked", selected ? "true" : "false");
      }
      const checkWrap = item.querySelector(".sm-segmented__check-wrap");
      const iconWrap = item.querySelector(".sm-segmented__icon-wrap");
      const hasLabel = item.querySelector(".sm-segmented__label") !== null;
      if (checkWrap instanceof HTMLElement) {
        checkWrap.hidden = !(showCheck && selected);
      }
      if (iconWrap instanceof HTMLElement && hasLabel && showCheck) {
        iconWrap.hidden = selected;
      }
    };

    const selectItem = (target, shouldFocus) => {
      if (isDisabledEl(target)) return;
      const items = allItems();
      if (isMulti) {
        const next = target.getAttribute("aria-pressed") !== "true";
        syncItemVisual(target, next);
      } else {
        for (const item of items) {
          syncItemVisual(item, item === target);
        }
      }
      const enabled = enabledItems();
      const idx = enabled.indexOf(target);
      if (idx >= 0) {
        applyRovingTabindex(enabled, idx, shouldFocus);
      }
      root.dispatchEvent(new Event("change", { bubbles: true }));
    };

    root.addEventListener(
      "click",
      (event) => {
        const target = event.target;
        if (!(target instanceof Element)) return;
        const item = target.closest(".sm-segmented__item");
        if (!(item instanceof HTMLElement) || !root.contains(item)) return;
        selectItem(item, false);
      },
      { signal }
    );

    root.addEventListener(
      "keydown",
      (event) => {
        const items = enabledItems();
        if (items.length === 0) return;
        const target = event.target;
        if (!(target instanceof Element)) return;
        const current = target.closest(".sm-segmented__item");
        if (!(current instanceof HTMLElement)) return;
        const currentIndex = items.indexOf(current);
        if (currentIndex < 0) return;

        const rtl = isRtl(root);
        let nextIndex = -1;
        if (event.key === "ArrowRight") {
          nextIndex = rtl
            ? (currentIndex - 1 + items.length) % items.length
            : (currentIndex + 1) % items.length;
        } else if (event.key === "ArrowLeft") {
          nextIndex = rtl
            ? (currentIndex + 1) % items.length
            : (currentIndex - 1 + items.length) % items.length;
        } else if (event.key === "Home") {
          nextIndex = 0;
        } else if (event.key === "End") {
          nextIndex = items.length - 1;
        }

        if (nextIndex >= 0) {
          event.preventDefault();
          if (!isMulti) {
            selectItem(items[nextIndex], true);
          } else {
            applyRovingTabindex(items, nextIndex, true);
          }
        }
      },
      { signal }
    );
  }
}

/**
 * `<surface-button-group>`: Roving tabindex, connected press morph, optional selection.
 */
export class SurfaceButtonGroupElement extends SurfaceElement {
  mount(signal) {
    const root = this.querySelector(".sm-button-group");
    if (!root) return;

    const selection = this.getAttribute("data-sm-selection") || "none";
    const enabledItems = () =>
      /** @type {HTMLElement[]} */ (
        Array.from(root.querySelectorAll(".sm-button-group__item")).filter(
          (el) => !isDisabledEl(el)
        )
      );

    root.addEventListener(
      "pointerdown",
      (event) => {
        const item = event.target instanceof Element
          ? event.target.closest(".sm-button-group__item")
          : null;
        if (item && !isDisabledEl(item)) {
          item.classList.add("sm-button-group__item--pressing");
        }
      },
      { signal }
    );

    const clearPress = () => {
      for (const el of root.querySelectorAll(".sm-button-group__item--pressing")) {
        el.classList.remove("sm-button-group__item--pressing");
      }
    };
    root.addEventListener("pointerup", clearPress, { signal });
    root.addEventListener("pointercancel", clearPress, { signal });
    root.addEventListener("pointerleave", clearPress, { signal });

    root.addEventListener(
      "click",
      (event) => {
        const target = event.target;
        if (!(target instanceof Element)) return;
        const item = target.closest(".sm-button-group__item");
        if (!(item instanceof HTMLElement) || isDisabledEl(item)) return;

        const enabled = enabledItems();
        const idx = enabled.indexOf(item);
        if (idx >= 0) applyRovingTabindex(enabled, idx, false);

        if (selection === "single") {
          // Clear every item, including a disabled one that SSR pre-selected,
          // so single-select never shows two selections.
          for (const el of root.querySelectorAll(".sm-button-group__item")) {
            const sel = el === item;
            el.classList.toggle("sm-button-group__item--selected", sel);
            el.setAttribute("aria-pressed", sel ? "true" : "false");
          }
          root.dispatchEvent(new Event("change", { bubbles: true }));
        } else if (selection === "multiple") {
          const next = item.getAttribute("aria-pressed") !== "true";
          item.classList.toggle("sm-button-group__item--selected", next);
          item.setAttribute("aria-pressed", next ? "true" : "false");
          root.dispatchEvent(new Event("change", { bubbles: true }));
        }
      },
      { signal }
    );

    root.addEventListener(
      "keydown",
      (event) => {
        const items = enabledItems();
        if (items.length === 0) return;
        const current = event.target instanceof Element
          ? event.target.closest(".sm-button-group__item")
          : null;
        if (!(current instanceof HTMLElement)) return;
        const idx = items.indexOf(current);
        if (idx < 0) return;

        const rtl = isRtl(root);
        let next = -1;
        if (event.key === "ArrowRight") {
          next = rtl
            ? (idx - 1 + items.length) % items.length
            : (idx + 1) % items.length;
        } else if (event.key === "ArrowLeft") {
          next = rtl
            ? (idx + 1) % items.length
            : (idx - 1 + items.length) % items.length;
        } else if (event.key === "Home") {
          next = 0;
        } else if (event.key === "End") {
          next = items.length - 1;
        }

        if (next >= 0) {
          event.preventDefault();
          applyRovingTabindex(items, next, true);
        }
      },
      { signal }
    );
  }
}

/**
 * `<surface-split-button>`: Trailing disclosure menu with full MD3 Menu UX.
 */
export class SurfaceSplitButtonElement extends SurfaceElement {
  mount(signal) {
    const root = this.querySelector(".sm-split-button");
    const trigger = /** @type {HTMLElement | null} */ (
      this.querySelector("[data-sm-split-trigger]")
    );
    const list = /** @type {HTMLElement | null} */ (
      this.querySelector('[role="menu"]')
    );
    if (!root || !trigger || !list) return;

    const placement = root.getAttribute("data-sm-placement") || "bottom-end";
    const preferredVertical = placement.startsWith("top") ? "above" : "below";
    const preferredAlign = placement.endsWith("start") ? "start" : "end";

    attachMenuController({
      host: this,
      root,
      trigger,
      list,
      openClass: "sm-split-button--open",
      preferredVertical,
      preferredAlign,
      signal,
    });
  }
}

/**
 * `<surface-fab-menu>`: Expandable FAB speed-dial menu with icon/label swap,
 * roving tabindex, 500ms typeahead, viewport flip, and Escape focus restoration.
 */
export class SurfaceFabMenuElement extends SurfaceElement {
  mount(signal) {
    const root = this.querySelector(".sm-fab-menu");
    const trigger = /** @type {HTMLElement | null} */ (
      this.querySelector("[data-sm-fab-toggle]")
    );
    const list = /** @type {HTMLElement | null} */ (
      this.querySelector('[role="menu"]')
    );
    if (!root || !trigger || !list) return;

    const openIcon = trigger.querySelector(".sm-fab-menu__icon-open");
    const closeIcon = trigger.querySelector(".sm-fab-menu__icon-close");
    const openLabel = trigger.getAttribute("data-sm-open-label") || "Open menu";
    const closeLabel = trigger.getAttribute("data-sm-close-label") || "Close menu";

    attachMenuController({
      host: this,
      root,
      trigger,
      list,
      openClass: "sm-fab-menu--open",
      preferredVertical: "above",
      preferredAlign: "end",
      onOpenChange: (open) => {
        if (openIcon instanceof HTMLElement) openIcon.hidden = open;
        if (closeIcon instanceof HTMLElement) closeIcon.hidden = !open;
        trigger.setAttribute("aria-label", open ? closeLabel : openLabel);
      },
      signal,
    });
  }
}

let sliderUid = 0;

/**
 * `<surface-slider>`: Syncs floating `<output>` bubble and discrete stops.
 */
export class SurfaceSliderElement extends SurfaceElement {
  mount(signal) {
    const root = this.querySelector(".sm-slider");
    const input = /** @type {HTMLInputElement | null} */ (
      this.querySelector("input.sm-slider__input")
    );
    if (!root || !input) return;

    const bubble = this.querySelector(".sm-slider__bubble");
    const stops = Array.from(this.querySelectorAll("[data-sm-stop-value]"));

    // The fill goes through a constructable stylesheet, not an inline style, so
    // a strict style-src CSP allows it.
    const scope = root.getRootNode();
    const canAdopt =
      typeof CSSStyleSheet === "function" &&
      "replaceSync" in CSSStyleSheet.prototype &&
      scope && Array.isArray(scope.adoptedStyleSheets);
    const uid = `s${++sliderUid}`;
    const fillSheet = canAdopt ? new CSSStyleSheet() : null;
    if (fillSheet) {
      root.setAttribute("data-sm-slider-uid", uid);
      scope.adoptedStyleSheets = [...scope.adoptedStyleSheets, fillSheet];
      signal.addEventListener(
        "abort",
        () => {
          scope.adoptedStyleSheets = scope.adoptedStyleSheets.filter((x) => x !== fillSheet);
        },
        { once: true }
      );
    }
    const setFill = (pct) => {
      const clamped = Math.min(100, Math.max(0, pct));
      if (fillSheet) {
        fillSheet.replaceSync(`[data-sm-slider-uid="${uid}"]{--sm-slider-fill:${clamped}%}`);
      }
    };

    const sync = () => {
      if (bubble) {
        bubble.textContent = input.value;
      }
      const num = Number.parseFloat(input.value);
      const lo = Number.parseFloat(input.min || "0");
      const hi = Number.parseFloat(input.max || "100");
      if (Number.isFinite(num) && hi > lo) {
        setFill(((num - lo) / (hi - lo)) * 100);
      }
      for (const stop of stops) {
        const sv = Number.parseFloat(stop.getAttribute("data-sm-stop-value") || "0");
        stop.classList.toggle("sm-slider__stop--active", Number.isFinite(num) && sv <= num);
      }
    };

    input.addEventListener("input", sync, { signal });
    input.addEventListener(
      "pointerdown",
      () => root.classList.add("sm-slider--active"),
      { signal }
    );
    const deactivate = () => root.classList.remove("sm-slider--active");
    input.addEventListener("pointerup", deactivate, { signal });
    input.addEventListener("pointercancel", deactivate, { signal });
    input.addEventListener("blur", deactivate, { signal });
    sync();
  }
}

/**
 * `<surface-scroll-field>`: Step buttons, wheel selection, and looping sync.
 */
export class SurfaceScrollFieldElement extends SurfaceElement {
  mount(signal) {
    const root = this.querySelector(".sm-scroll-field");
    if (!root) return;

    const input = /** @type {HTMLInputElement | null} */ (
      root.querySelector("input.sm-scroll-field__input")
    );
    const select = /** @type {HTMLSelectElement | null} */ (
      root.querySelector("select.sm-scroll-field__select")
    );
    const wheel = root.querySelector(".sm-scroll-field__wheel");
    const looping = root.getAttribute("data-sm-looping") === "true";

    const syncWheel = (val) => {
      if (!wheel) return;
      for (const opt of wheel.querySelectorAll(".sm-scroll-field__option")) {
        const active = opt.getAttribute("data-sm-scroll-value") === String(val);
        opt.classList.toggle("sm-scroll-field__option--active", active);
      }
    };

    const stepBy = (delta) => {
      if (input && !input.disabled) {
        const min = Number.parseFloat(input.min);
        const max = Number.parseFloat(input.max);
        const hasMin = Number.isFinite(min);
        const hasMax = Number.isFinite(max);
        const rawStep = Number.parseFloat(input.step);
        const step = Number.isFinite(rawStep) && rawStep > 0 ? rawStep : 1;
        const parsed = Number.parseFloat(input.value);
        // 0 is a value, not a missing one. Without a value, start at min or 0.
        const cur = Number.isFinite(parsed) ? parsed : hasMin ? min : 0;
        // Round to the step's decimals so 0.1 steps do not drift.
        const decimals = (String(step).split(".")[1] || "").length;
        let next = Number((cur + delta * step).toFixed(decimals));
        if (hasMax && next > max) next = looping && hasMin ? min : max;
        if (hasMin && next < min) next = looping && hasMax ? max : min;
        input.value = String(next);
        input.setAttribute("aria-valuenow", String(next));
        syncWheel(next);
        input.dispatchEvent(new Event("change", { bubbles: true }));
      } else if (select && !select.disabled && select.options.length > 0) {
        const len = select.options.length;
        let next = select.selectedIndex + delta;
        if (next >= len) next = looping ? 0 : len - 1;
        if (next < 0) next = looping ? len - 1 : 0;
        select.selectedIndex = next;
        syncWheel(select.value);
        select.dispatchEvent(new Event("change", { bubbles: true }));
      }
    };

    root.addEventListener(
      "click",
      (event) => {
        const target = event.target;
        if (!(target instanceof Element)) return;
        const stepBtn = target.closest("[data-sm-scroll-step]");
        if (stepBtn && !isDisabledEl(stepBtn)) {
          const dir = Number.parseInt(stepBtn.getAttribute("data-sm-step-dir") || "0", 10);
          if (dir !== 0) stepBy(dir);
          return;
        }
        const opt = target.closest(".sm-scroll-field__option");
        if (opt) {
          const val = opt.getAttribute("data-sm-scroll-value");
          if (val !== null) {
            if (input && !input.disabled) {
              input.value = val;
              input.setAttribute("aria-valuenow", val);
              syncWheel(val);
              input.dispatchEvent(new Event("change", { bubbles: true }));
            } else if (select && !select.disabled) {
              select.value = val;
              syncWheel(val);
              select.dispatchEvent(new Event("change", { bubbles: true }));
            }
          }
        }
      },
      { signal }
    );

    if (input) {
      input.addEventListener(
        "change",
        () => {
          input.setAttribute("aria-valuenow", input.value);
          syncWheel(input.value);
        },
        { signal }
      );
    }
    if (select) {
      select.addEventListener("change", () => syncWheel(select.value), { signal });
    }
  }
}

/**
 * `<surface-search>`: WAI-ARIA combobox filtering, active descendant navigation,
 * clear button, and two-stage Escape layer isolation.
 */
export class SurfaceSearchElement extends SurfaceElement {
  mount(signal) {
    const root = this.querySelector(".sm-search");
    const input = /** @type {HTMLInputElement | null} */ (
      this.querySelector(".sm-search__input")
    );
    if (!root || !input) return;

    const clearBtn = /** @type {HTMLElement | null} */ (
      this.querySelector("[data-sm-search-clear]")
    );
    const list = /** @type {HTMLElement | null} */ (
      this.querySelector('[role="listbox"]')
    );
    let activeIdx = -1;
    let suppressOpenOnFocus = false;

    const visibleOptions = () =>
      list
        ? /** @type {HTMLElement[]} */ (
            Array.from(list.querySelectorAll('[role="option"]')).filter(
              (el) => el instanceof HTMLElement && !el.hidden
            )
          )
        : [];

    const setListOpen = (open) => {
      if (!list) return;
      const opts = visibleOptions();
      const shouldOpen = open && opts.length > 0;
      list.hidden = !shouldOpen;
      root.classList.toggle("sm-search--open", shouldOpen);
      input.setAttribute("aria-expanded", shouldOpen ? "true" : "false");
      if (!shouldOpen) {
        activeIdx = -1;
        input.removeAttribute("aria-activedescendant");
        for (const el of list.querySelectorAll(".sm-search__option--active")) {
          el.classList.remove("sm-search__option--active");
          el.setAttribute("aria-selected", "false");
        }
      }
    };

    const setActive = (idx) => {
      const opts = visibleOptions();
      if (opts.length === 0) return;
      activeIdx = ((idx % opts.length) + opts.length) % opts.length;
      for (let i = 0; i < opts.length; i += 1) {
        const isAct = i === activeIdx;
        opts[i].classList.toggle("sm-search__option--active", isAct);
        opts[i].setAttribute("aria-selected", isAct ? "true" : "false");
      }
      const activeEl = opts[activeIdx];
      if (activeEl.id) {
        input.setAttribute("aria-activedescendant", activeEl.id);
      }
    };

    const syncClear = () => {
      if (clearBtn) {
        clearBtn.hidden = input.value.length === 0;
      }
    };

    const filterOptions = () => {
      if (!list) return;
      const q = input.value.trim().toLowerCase();
      for (const opt of list.querySelectorAll('[role="option"]')) {
        if (!(opt instanceof HTMLElement)) continue;
        const text = (
          (opt.getAttribute("data-sm-search-value") || "") +
          " " +
          (opt.textContent || "")
        ).toLowerCase();
        opt.hidden = q.length > 0 && !text.includes(q);
      }
      activeIdx = -1;
      input.removeAttribute("aria-activedescendant");
    };

    const activateOption = (opt) => {
      const link = opt.querySelector("a[href]");
      if (link instanceof HTMLElement) {
        link.click();
        setListOpen(false);
        return;
      }
      const btn = opt.querySelector("button");
      if (btn instanceof HTMLElement) {
        btn.click();
        setListOpen(false);
        return;
      }
      const val = opt.getAttribute("data-sm-search-value") || opt.textContent || "";
      input.value = val.trim();
      syncClear();
      setListOpen(false);
      input.dispatchEvent(new Event("change", { bubbles: true }));
      input.focus();
    };

    input.addEventListener(
      "input",
      () => {
        syncClear();
        filterOptions();
        setListOpen(true);
      },
      { signal }
    );

    input.addEventListener(
      "focus",
      () => {
        if (suppressOpenOnFocus) return;
        if (list) {
          filterOptions();
          setListOpen(true);
        }
      },
      { signal }
    );

    input.addEventListener(
      "keydown",
      (event) => {
        if (event.key === "ArrowDown" && list) {
          event.preventDefault();
          if (list.hidden) setListOpen(true);
          setActive(activeIdx < 0 ? 0 : activeIdx + 1);
        } else if (event.key === "ArrowUp" && list) {
          event.preventDefault();
          if (list.hidden) setListOpen(true);
          const opts = visibleOptions();
          setActive(activeIdx < 0 ? opts.length - 1 : activeIdx - 1);
        } else if (event.key === "Enter" && list && !list.hidden && activeIdx >= 0) {
          const opts = visibleOptions();
          if (opts[activeIdx]) {
            event.preventDefault();
            activateOption(opts[activeIdx]);
          }
        } else if (event.key === "Escape") {
          if ((!list || list.hidden) && input.value.length > 0) {
            event.preventDefault();
            event.stopPropagation();
            input.value = "";
            syncClear();
            filterOptions();
            input.dispatchEvent(new Event("input", { bubbles: true }));
          }
        }
      },
      { signal }
    );

    // Handle open-listbox Escape on `root` so pressing Escape while focus is
    // on a sibling inside `.sm-search--open` (such as the clear button) closes
    // the listbox, restores focus to `input`, and isolates outer modals.
    root.addEventListener(
      "keydown",
      (event) => {
        if (event.key === "Escape" && list && !list.hidden && !event.defaultPrevented) {
          event.preventDefault();
          event.stopPropagation();
          if (document.activeElement !== input) {
            suppressOpenOnFocus = true;
            input.focus();
            suppressOpenOnFocus = false;
          }
          setListOpen(false);
        }
      },
      { signal }
    );

    if (list) {
      list.addEventListener(
        "click",
        (event) => {
          const target = event.target instanceof Element ? event.target : null;
          const opt = target ? target.closest('[role="option"]') : null;
          if (!(opt instanceof HTMLElement)) return;
          // The user clicked the option's own link or button: its native
          // activation already runs. Calling `.click()` again would run a
          // command or submit twice.
          const native = target ? target.closest("a[href], button") : null;
          if (native && opt.contains(native)) {
            setListOpen(false);
            return;
          }
          activateOption(opt);
        },
        { signal }
      );
    }

    // Tabbing out leaves no stale `.sm-search--open` behind, so an outer
    // dialog, sheet or drawer still closes on Escape.
    closeOnFocusOut(this, () => setListOpen(false), signal);

    if (clearBtn) {
      clearBtn.addEventListener(
        "click",
        () => {
          input.value = "";
          syncClear();
          filterOptions();
          setListOpen(false);
          input.dispatchEvent(new Event("input", { bubbles: true }));
          input.dispatchEvent(new Event("change", { bubbles: true }));
          input.focus();
        },
        { signal }
      );
    }

    document.addEventListener(
      "click",
      (event) => {
        if (list && !list.hidden && event.target instanceof Node && !this.contains(event.target)) {
          setListOpen(false);
        }
      },
      { signal }
    );

    syncClear();
  }
}

/**
 * `<surface-sheet>`: Bottom & Side sheet controller with modal focus trap,
 * Escape layer isolation, backdrop close, and focus restoration.
 */
export class SurfaceSheetElement extends SurfaceElement {
  constructor() {
    super();
    /** @type {HTMLElement | null} */
    this._returnFocus = null;
  }

  mount(signal) {
    const sheet = this.querySelector(".sm-sheet");
    if (!sheet) return;

    const sheetId = this.getAttribute("data-sm-sheet-id") || sheet.id;
    const isModal = sheet.tagName === "DIALOG";
    const surface = sheet.querySelector(".sm-sheet__surface");

    const openSheet = (trigger) => {
      this._returnFocus = trigger instanceof HTMLElement ? trigger : null;
      if (isModal) {
        const dlg = /** @type {HTMLDialogElement} */ (sheet);
        if (dlg.hasAttribute("open")) return;
        sheet.classList.add("sm-sheet--open");
        if (typeof dlg.showModal === "function") {
          dlg.showModal();
        } else {
          dlg.setAttribute("open", "");
        }
      } else {
        if (sheet instanceof HTMLElement) sheet.hidden = false;
        sheet.classList.add("sm-sheet--open");
        sheet.setAttribute("data-sm-open", "true");
      }
    };

    const closeSheet = (reason) => {
      if (isModal) {
        const dlg = /** @type {HTMLDialogElement} */ (sheet);
        if (!dlg.hasAttribute("open")) return;
        sheet.classList.remove("sm-sheet--open");
        if (typeof dlg.close === "function") {
          dlg.close(reason);
        } else {
          dlg.removeAttribute("open");
          dlg.dispatchEvent(new Event("close"));
        }
      } else {
        sheet.classList.remove("sm-sheet--open");
        sheet.setAttribute("data-sm-open", "false");
        if (sheet instanceof HTMLElement) sheet.hidden = true;
        sheet.dispatchEvent(new Event("close"));
        if (this._returnFocus && this._returnFocus.isConnected) {
          this._returnFocus.focus();
        }
        this._returnFocus = null;
      }
    };

    if (sheetId) {
      document.addEventListener(
        "click",
        (event) => {
          const target = event.target;
          if (!(target instanceof Element)) return;
          const opener = target.closest(
            `[data-sm-sheet-open="${escapeAttrValue(sheetId)}"]`
          );
          if (!opener || isDisabledEl(opener)) return;
          event.preventDefault();
          openSheet(opener);
        },
        { signal }
      );
    }

    this.addEventListener(
      "click",
      (event) => {
        const target = event.target;
        if (!(target instanceof Element)) return;
        const closer = target.closest("[data-sm-sheet-close]");
        if (closer && this.contains(closer)) {
          event.preventDefault();
          closeSheet("dismiss");
          return;
        }
        if (
          isModal &&
          event.target === sheet &&
          sheet.getAttribute("data-sm-close-on-backdrop") !== "false"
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
          closeSheet("backdrop");
        }
      },
      { signal }
    );

    if (isModal) {
      sheet.addEventListener(
        "cancel",
        (event) => closeInnerOverlayOnCancel(sheet, event),
        { signal }
      );
      sheet.addEventListener(
        "keydown",
        (event) => {
          if (event.key === "Escape" && sheet.hasAttribute("open")) {
            if (event.defaultPrevented || hasOpenInnerOverlay(sheet)) return;
            event.preventDefault();
            closeSheet("escape");
          }
        },
        { signal }
      );
      sheet.addEventListener(
        "close",
        () => {
          sheet.classList.remove("sm-sheet--open");
          if (this._returnFocus && this._returnFocus.isConnected) {
            this._returnFocus.focus();
          }
          this._returnFocus = null;
        },
        { signal }
      );
    }
  }
}

/**
 * `<surface-carousel>`: Roving tabindex across slides, RTL arrows, scroll-snap nav.
 */
export class SurfaceCarouselElement extends SurfaceElement {
  mount(signal) {
    const root = this.querySelector(".sm-carousel");
    const track = this.querySelector(".sm-carousel__track");
    if (!root || !track) return;

    const prevBtn = /** @type {HTMLButtonElement | null} */ (
      root.querySelector("[data-sm-carousel-prev]")
    );
    const nextBtn = /** @type {HTMLButtonElement | null} */ (
      root.querySelector("[data-sm-carousel-next]")
    );
    const slides = () =>
      /** @type {HTMLElement[]} */ (
        Array.from(track.querySelectorAll(".sm-carousel__item"))
      );
    let activeIdx = 0;

    const syncButtons = () => {
      const items = slides();
      if (prevBtn) prevBtn.disabled = activeIdx <= 0;
      if (nextBtn) nextBtn.disabled = activeIdx >= items.length - 1;
    };

    const goTo = (idx, shouldFocus) => {
      const items = slides();
      if (items.length === 0) return;
      activeIdx = Math.max(0, Math.min(items.length - 1, idx));
      applyRovingTabindex(items, activeIdx, shouldFocus);
      const target = items[activeIdx];
      if (typeof target.scrollIntoView === "function") {
        target.scrollIntoView({
          behavior: prefersReducedMotion() ? "auto" : "smooth",
          inline: "start",
          block: "nearest",
        });
      }
      syncButtons();
    };

    if (prevBtn) {
      prevBtn.addEventListener("click", () => goTo(activeIdx - 1, false), { signal });
    }
    if (nextBtn) {
      nextBtn.addEventListener("click", () => goTo(activeIdx + 1, false), { signal });
    }

    // A manual scroll or swipe moves the active slide too, so the buttons
    // step from where the user is, not from a stale index.
    /** @type {ReturnType<typeof setTimeout> | null} */
    let scrollTimer = null;
    const syncFromScroll = () => {
      scrollTimer = null;
      const items = slides();
      if (items.length === 0) return;
      const rtl = isRtl(track);
      const trackRect = track.getBoundingClientRect();
      let nearest = activeIdx;
      let best = Number.POSITIVE_INFINITY;
      for (let i = 0; i < items.length; i += 1) {
        const rect = items[i].getBoundingClientRect();
        const distance = rtl
          ? Math.abs(trackRect.right - rect.right)
          : Math.abs(rect.left - trackRect.left);
        if (distance < best) {
          best = distance;
          nearest = i;
        }
      }
      if (nearest !== activeIdx) {
        activeIdx = nearest;
        applyRovingTabindex(items, activeIdx, false);
        syncButtons();
      }
    };
    track.addEventListener(
      "scroll",
      () => {
        if (scrollTimer !== null) clearTimeout(scrollTimer);
        scrollTimer = setTimeout(syncFromScroll, 120);
      },
      { signal, passive: true }
    );
    signal.addEventListener("abort", () => {
      if (scrollTimer !== null) clearTimeout(scrollTimer);
    });

    track.addEventListener(
      "keydown",
      (event) => {
        const items = slides();
        if (items.length === 0) return;
        const rtl = isRtl(track);
        if (event.key === "ArrowRight") {
          event.preventDefault();
          goTo(rtl ? activeIdx - 1 : activeIdx + 1, true);
        } else if (event.key === "ArrowLeft") {
          event.preventDefault();
          goTo(rtl ? activeIdx + 1 : activeIdx - 1, true);
        } else if (event.key === "Home") {
          event.preventDefault();
          goTo(0, true);
        } else if (event.key === "End") {
          event.preventDefault();
          goTo(items.length - 1, true);
        } else if (event.key === "PageDown") {
          event.preventDefault();
          goTo(activeIdx + 2, true);
        } else if (event.key === "PageUp") {
          event.preventDefault();
          goTo(activeIdx - 2, true);
        }
      },
      { signal }
    );

    syncButtons();
  }
}

/**
 * `<surface-list>`: Roving tabindex, selection toggle, and disclosure expansion.
 */
export class SurfaceListElement extends SurfaceElement {
  mount(signal) {
    const ul = this.querySelector(".sm-list");
    if (!ul) return;

    const selection = this.getAttribute("data-sm-selection") || "none";
    const focusableRows = () =>
      /** @type {HTMLElement[]} */ (
        Array.from(
          ul.querySelectorAll(
            '.sm-list__item[tabindex], .sm-list__action[tabindex]'
          )
        ).filter((el) => !isDisabledEl(el))
      );

    const toggleSelect = (li) => {
      if (selection === "none" || li.classList.contains("sm-list__item--disabled")) {
        return;
      }
      if (selection === "single") {
        for (const item of ul.querySelectorAll(".sm-list__item")) {
          const sel = item === li;
          item.classList.toggle("sm-list__item--selected", sel);
          item.setAttribute("aria-selected", sel ? "true" : "false");
        }
      } else {
        const next = li.getAttribute("aria-selected") !== "true";
        li.classList.toggle("sm-list__item--selected", next);
        li.setAttribute("aria-selected", next ? "true" : "false");
      }
      ul.dispatchEvent(new Event("change", { bubbles: true }));
    };

    ul.addEventListener(
      "click",
      (event) => {
        const target = event.target;
        if (!(target instanceof Element)) return;
        const li = target.closest(".sm-list__item");
        if (li && ul.contains(li)) {
          // A click on an inner action control (button, link, checkbox,
          // disclosure) runs that control only, not the row selection.
          const interactive = target.closest(INTERACTIVE_SELECTOR);
          if (interactive && interactive !== li && li.contains(interactive)) {
            return;
          }
          toggleSelect(li);
        }
      },
      { signal }
    );

    ul.addEventListener(
      "keydown",
      (event) => {
        const rows = focusableRows();
        if (rows.length === 0) return;
        const current = /** @type {HTMLElement | null} */ (
          event.target instanceof Element
            ? event.target.closest(".sm-list__item[tabindex], .sm-list__action[tabindex]")
            : null
        );
        if (!current) return;
        const idx = rows.indexOf(current);
        if (idx < 0) return;

        if (event.key === "ArrowDown") {
          event.preventDefault();
          applyRovingTabindex(rows, Math.min(rows.length - 1, idx + 1), true);
        } else if (event.key === "ArrowUp") {
          event.preventDefault();
          applyRovingTabindex(rows, Math.max(0, idx - 1), true);
        } else if (event.key === "Home") {
          event.preventDefault();
          applyRovingTabindex(rows, 0, true);
        } else if (event.key === "End") {
          event.preventDefault();
          applyRovingTabindex(rows, rows.length - 1, true);
        } else if (
          (event.key === "Enter" || event.key === " ") &&
          selection !== "none" &&
          current.classList.contains("sm-list__item")
        ) {
          event.preventDefault();
          toggleSelect(current);
        } else if (event.key === "ArrowRight" || event.key === "ArrowLeft") {
          const li = current.closest(".sm-list__item");
          const details = li ? li.querySelector("details.sm-list__disclosure") : null;
          if (details instanceof HTMLDetailsElement) {
            event.preventDefault();
            details.open = event.key === "ArrowRight";
          }
        }
      },
      { signal }
    );
  }
}

/**
 * `<surface-tooltip>`: Hover delay (500ms, hover: hover), immediate focus-visible,
 * hoverable Rich tooltip, viewport flip, and isolated Escape dismissal.
 */
export class SurfaceTooltipElement extends SurfaceElement {
  constructor() {
    super();
    /** @type {ReturnType<typeof setTimeout> | null} */
    this._showTimer = null;
    /** @type {ReturnType<typeof setTimeout> | null} */
    this._hideTimer = null;
  }

  mount(signal) {
    const root = this.querySelector(".sm-tooltip");
    const trigger = this.querySelector("[data-sm-tooltip-trigger]");
    const popup = /** @type {HTMLElement | null} */ (
      this.querySelector('[role="tooltip"]')
    );
    if (!root || !trigger || !popup) return;

    const preferred = root.getAttribute("data-sm-placement") || "top";
    const isRich = root.classList.contains("sm-tooltip--rich");

    // Link aria-describedby directly onto inner focusable control when present.
    const innerControl = trigger.querySelector(FOCUSABLE_SELECTOR);
    if (innerControl && popup.id) {
      const existing = innerControl.getAttribute("aria-describedby") || "";
      if (!existing.split(/\s+/).includes(popup.id)) {
        innerControl.setAttribute(
          "aria-describedby",
          existing ? `${existing} ${popup.id}` : popup.id
        );
      }
    }

    const clearTimers = () => {
      if (this._showTimer !== null) {
        clearTimeout(this._showTimer);
        this._showTimer = null;
      }
      if (this._hideTimer !== null) {
        clearTimeout(this._hideTimer);
        this._hideTimer = null;
      }
    };

    const flipPlacement = () => {
      if (typeof window === "undefined") return;
      const trigRect = trigger.getBoundingClientRect();
      const popRect = popup.getBoundingClientRect();
      const vw = window.innerWidth || 0;
      const vh = window.innerHeight || 0;
      if (vw === 0 || vh === 0) return;

      let next = preferred;
      // `start` and `end` are logical: in RTL, start is the right side.
      const rtl = isRtl(root);
      const spaceStart = rtl ? vw - trigRect.right : trigRect.left;
      const spaceEnd = rtl ? trigRect.left : vw - trigRect.right;
      if (next === "top" && trigRect.top - popRect.height < VIEWPORT_SAFE_INSET) {
        next = "bottom";
      } else if (
        next === "bottom" &&
        trigRect.bottom + popRect.height > vh - VIEWPORT_SAFE_INSET
      ) {
        next = "top";
      } else if (next === "start" && spaceStart - popRect.width < VIEWPORT_SAFE_INSET) {
        next = "end";
      } else if (next === "end" && spaceEnd - popRect.width < VIEWPORT_SAFE_INSET) {
        next = "start";
      }
      root.setAttribute("data-sm-placement", next);
    };

    const show = () => {
      clearTimers();
      popup.hidden = false;
      root.classList.add("sm-tooltip--open");
      flipPlacement();
    };

    const hide = () => {
      clearTimers();
      popup.hidden = true;
      root.classList.remove("sm-tooltip--open");
    };

    const scheduleShow = () => {
      if (!supportsHover()) return;
      clearTimers();
      this._showTimer = setTimeout(show, 500);
    };

    const scheduleHide = () => {
      clearTimers();
      this._hideTimer = setTimeout(hide, isRich ? 150 : 50);
    };

    trigger.addEventListener("pointerenter", scheduleShow, { signal });
    trigger.addEventListener("pointerleave", scheduleHide, { signal });
    // Show on keyboard focus only. A mouse or touch press also focuses the
    // control, and must not open the tooltip.
    trigger.addEventListener(
      "focusin",
      (event) => {
        if (isFocusVisible(event.target)) show();
      },
      { signal }
    );
    trigger.addEventListener("focusout", scheduleHide, { signal });

    if (isRich) {
      popup.addEventListener("pointerenter", clearTimers, { signal });
      popup.addEventListener("pointerleave", scheduleHide, { signal });
      popup.addEventListener("focusin", clearTimers, { signal });
      popup.addEventListener("focusout", scheduleHide, { signal });
    }

    // Capture phase: a visible tooltip takes the first Escape, before an
    // outer dialog, sheet or drawer sees it (WCAG 1.4.13 dismissable).
    document.addEventListener(
      "keydown",
      (event) => {
        if (event.key === "Escape" && !popup.hidden && !event.defaultPrevented) {
          event.preventDefault();
          event.stopPropagation();
          hide();
        }
      },
      { signal, capture: true }
    );
  }

  unmount() {
    if (this._showTimer !== null) clearTimeout(this._showTimer);
    if (this._hideTimer !== null) clearTimeout(this._hideTimer);
    this._showTimer = null;
    this._hideTimer = null;
  }
}

/**
 * `<surface-toolbar>`: WAI-ARIA Toolbar roving tabindex navigation.
 */
export class SurfaceToolbarElement extends SurfaceElement {
  mount(signal) {
    const bar = this.querySelector('[role="toolbar"]');
    if (!bar) return;

    const isVertical = bar.getAttribute("aria-orientation") === "vertical";
    const CONTROL_SELECTOR = "button, a[href], input, select, textarea";
    // A nested composite (segmented button, button group, radio group, tab
    // list) keeps its own arrow keys and counts as one toolbar stop.
    const COMPOSITE_SELECTOR =
      '.sm-segmented, .sm-button-group, [role="radiogroup"], [role="tablist"], [role="listbox"]';
    const isHidden = (el) =>
      (el instanceof HTMLInputElement && el.type === "hidden") ||
      el.closest("[hidden]") !== null;
    const compositeOf = (el) => {
      const composite = el.parentElement ? el.parentElement.closest(COMPOSITE_SELECTOR) : null;
      return composite && bar.contains(composite) && composite !== bar ? composite : null;
    };
    /** @type {WeakMap<Element, HTMLElement>} */
    const lastCompositeStop = new WeakMap();
    const controls = () => {
      /** @type {HTMLElement[]} */
      const stops = [];
      /** @type {Set<Element>} */
      const seen = new Set();
      const all = /** @type {HTMLElement[]} */ (
        Array.from(bar.querySelectorAll(CONTROL_SELECTOR)).filter(
          (el) => !isDisabledEl(el) && !isHidden(el) && !el.closest('[role="menu"]')
        )
      );
      for (const el of all) {
        const composite = compositeOf(el);
        if (!composite) {
          stops.push(el);
          continue;
        }
        if (seen.has(composite)) continue;
        seen.add(composite);
        const members = all.filter((m) => compositeOf(m) === composite);
        const saved = lastCompositeStop.get(composite);
        const stop =
          members.find((m) => m.getAttribute("tabindex") === "0") ||
          (saved && members.includes(saved) ? saved : null) ||
          members.find(
            (m) =>
              m.getAttribute("aria-checked") === "true" ||
              m.getAttribute("aria-pressed") === "true" ||
              m.getAttribute("aria-selected") === "true"
          ) ||
          members[0];
        lastCompositeStop.set(composite, stop);
        stops.push(stop);
      }
      return stops;
    };

    const init = controls();
    if (init.length > 0) {
      applyRovingTabindex(init, 0, false);
    }

    bar.addEventListener(
      "focusin",
      (event) => {
        const target = event.target instanceof Element ? event.target : null;
        const current = /** @type {HTMLElement | null} */ (
          target ? target.closest(CONTROL_SELECTOR) : null
        );
        if (!current) return;
        const composite = compositeOf(current);
        if (composite) {
          lastCompositeStop.set(composite, current);
        }
      },
      { signal }
    );

    bar.addEventListener(
      "keydown",
      (event) => {
        // A nested control already handled the key.
        if (event.defaultPrevented) return;
        if (event.target instanceof Element && event.target.closest('[role="menu"]')) {
          return;
        }
        const target = event.target instanceof Element ? event.target : null;
        const current = /** @type {HTMLElement | null} */ (
          target ? target.closest(CONTROL_SELECTOR) : null
        );
        if (!current) return;
        // Text entry keeps its caret keys.
        if (isTextEntry(current)) return;
        const items = controls();
        if (items.length === 0) return;
        const composite = compositeOf(current);
        const idx = composite
          ? items.findIndex((el) => compositeOf(el) === composite)
          : items.indexOf(current);
        if (idx < 0) return;

        const rtl = isRtl(bar);
        let next = -1;
        if (isVertical) {
          if (event.key === "ArrowDown") next = (idx + 1) % items.length;
          else if (event.key === "ArrowUp") next = (idx - 1 + items.length) % items.length;
        } else {
          if (event.key === "ArrowRight") {
            next = rtl
              ? (idx - 1 + items.length) % items.length
              : (idx + 1) % items.length;
          } else if (event.key === "ArrowLeft") {
            next = rtl
              ? (idx + 1) % items.length
              : (idx - 1 + items.length) % items.length;
          }
        }
        if (event.key === "Home") next = 0;
        else if (event.key === "End") next = items.length - 1;

        if (next >= 0) {
          event.preventDefault();
          applyRovingTabindex(items, next, true);
        }
      },
      { signal }
    );
  }
}

/**
 * `<surface-date-picker>`: 2D calendar grid keyboard navigation (±1d, ±7d,
 * Home/End, PageUp/PageDown month/year), single & range selection, docked
 * viewport flip, modal focus trap, Escape isolation & focus restoration.
 */
export class SurfaceDatePickerElement extends SurfaceElement {
  mount(signal) {
    const root = this.querySelector(".sm-date-picker");
    const toggle = /** @type {HTMLElement | null} */ (
      this.querySelector("[data-sm-date-toggle]")
    );
    const panel = /** @type {HTMLElement | null} */ (
      this.querySelector(".sm-date-picker__panel, .sm-date-picker__dialog")
    );
    if (!root || !toggle || !panel) return;

    const mode = this.getAttribute("data-sm-picker-mode") || "docked";
    const isModal = panel.tagName === "DIALOG";
    const singleInput = /** @type {HTMLInputElement | null} */ (
      this.querySelector("[data-sm-date-input]")
    );
    const startInput = /** @type {HTMLInputElement | null} */ (
      this.querySelector("[data-sm-date-start]")
    );
    const endInput = /** @type {HTMLInputElement | null} */ (
      this.querySelector("[data-sm-date-end]")
    );
    const grid = panel.querySelector('[role="grid"]');
    const monthLabel = panel.querySelector(".sm-date-picker__month-label");
    const firstDay = Number.parseInt(this.getAttribute("data-sm-first-day") || "0", 10) || 0;

    const MONTH_NAMES = [
      "January", "February", "March", "April", "May", "June",
      "July", "August", "September", "October", "November", "December",
    ];
    const WEEKDAY_NAMES = [
      "Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday",
    ];
    // With an explicit `lang` on the picker or an ancestor, month titles and
    // day names follow that locale. Without one they stay English, the same
    // as the server-rendered grid.
    const langHost = this.closest("[lang]");
    const locale = langHost ? langHost.getAttribute("lang") || "" : "";
    const makeFormat = (options) => {
      if (!locale || typeof Intl === "undefined") return null;
      try {
        return new Intl.DateTimeFormat(locale, { ...options, timeZone: "UTC" });
      } catch (_error) {
        return null;
      }
    };
    const titleFormat = makeFormat({ month: "long", year: "numeric" });
    const dayFormat = makeFormat({
      weekday: "long",
      month: "long",
      day: "numeric",
      year: "numeric",
    });
    const monthTitle = (y, m) =>
      titleFormat
        ? titleFormat.format(new Date(Date.UTC(y, m - 1, 1)))
        : `${MONTH_NAMES[m - 1]} ${y}`;
    const dayName = (y, m, d) => {
      const date = new Date(Date.UTC(y, m - 1, d));
      return dayFormat
        ? dayFormat.format(date)
        : `${WEEKDAY_NAMES[date.getUTCDay()]}, ${MONTH_NAMES[m - 1]} ${d}, ${y}`;
    };

    let viewYear = Number.parseInt(monthLabel?.getAttribute("data-sm-year") || "2026", 10);
    let viewMonth = Number.parseInt(monthLabel?.getAttribute("data-sm-month") || "12", 10);
    let awaitingEnd = false;

    const isOpen = () => (isModal ? panel.hasAttribute("open") : !panel.hidden);

    const enabledDays = () =>
      /** @type {HTMLButtonElement[]} */ (
        Array.from(panel.querySelectorAll(".sm-date-picker__day:not(:disabled)"))
      );

    const formatIso = (y, m, d) =>
      `${String(y).padStart(4, "0")}-${String(m).padStart(2, "0")}-${String(d).padStart(2, "0")}`;

    const rebuildMonth = (focusDayNumber) => {
      if (!grid) return;
      const tbody = grid.querySelector("tbody");
      if (!tbody) return;

      const title = monthTitle(viewYear, viewMonth);
      if (monthLabel) {
        monthLabel.textContent = title;
        monthLabel.setAttribute("data-sm-year", String(viewYear));
        monthLabel.setAttribute("data-sm-month", String(viewMonth));
      }
      grid.setAttribute("aria-label", title);

      while (tbody.firstChild) {
        tbody.removeChild(tbody.firstChild);
      }

      const daysInMonth = new Date(Date.UTC(viewYear, viewMonth, 0)).getUTCDate();
      const firstWd = new Date(Date.UTC(viewYear, viewMonth - 1, 1)).getUTCDay();
      const blanks = (firstWd + 7 - firstDay) % 7;
      const minVal = (singleInput || startInput)?.min || "";
      const maxVal = (singleInput || endInput)?.max || "";
      const selStart = mode === "range" ? startInput?.value || "" : singleInput?.value || "";
      const selEnd = mode === "range" ? endInput?.value || "" : "";

      const rows = Math.ceil((blanks + daysInMonth) / 7);
      let d = 1;
      const isOut = (day) => {
        const iso = formatIso(viewYear, viewMonth, day);
        return Boolean((minVal && iso < minVal) || (maxVal && iso > maxVal));
      };
      // The tab stop must be an enabled day, the same fallback as SSR: the
      // requested day, else the nearest enabled day, else none.
      let targetDay = Math.max(1, Math.min(daysInMonth, focusDayNumber || 1));
      if (isOut(targetDay)) {
        let best = 0;
        for (let day = 1; day <= daysInMonth; day += 1) {
          if (!isOut(day) && (best === 0 || Math.abs(day - targetDay) < Math.abs(best - targetDay))) {
            best = day;
          }
        }
        targetDay = best;
      }

      for (let r = 0; r < rows; r += 1) {
        const tr = document.createElement("tr");
        for (let c = 0; c < 7; c += 1) {
          const td = document.createElement("td");
          const cellIdx = r * 7 + c;
          if (cellIdx < blanks || d > daysInMonth) {
            td.className = "sm-date-picker__cell sm-date-picker__cell--empty";
          } else {
            td.className = "sm-date-picker__cell";
            td.setAttribute("role", "gridcell");
            const iso = formatIso(viewYear, viewMonth, d);
            const btn = document.createElement("button");
            btn.type = "button";
            btn.className = "sm-date-picker__day";
            btn.setAttribute("data-sm-date", iso);
            btn.setAttribute("aria-label", dayName(viewYear, viewMonth, d));
            btn.textContent = String(d);

            const isSel = iso === selStart || (selEnd && iso === selEnd);
            const inRange = selStart && selEnd && iso > selStart && iso < selEnd;
            if (isSel) btn.classList.add("sm-date-picker__day--selected");
            else if (inRange) btn.classList.add("sm-date-picker__day--in-range");
            td.setAttribute("aria-selected", isSel ? "true" : "false");

            if (isOut(d)) btn.disabled = true;
            btn.setAttribute("tabindex", d === targetDay ? "0" : "-1");

            td.appendChild(btn);
            d += 1;
          }
          tr.appendChild(td);
        }
        tbody.appendChild(tr);
      }

      if (typeof focusDayNumber === "number") {
        const focusBtn = tbody.querySelector('.sm-date-picker__day[tabindex="0"]:not(:disabled)');
        if (focusBtn instanceof HTMLElement) {
          focusBtn.focus();
        } else {
          // Every day of this month is out of range. Keep focus inside the
          // panel (on a month button) so Escape and Tab still work.
          const nav = panel.querySelector(
            "[data-sm-date-prev]:not(:disabled), [data-sm-date-next]:not(:disabled)"
          );
          if (nav instanceof HTMLElement) nav.focus();
        }
      }
    };

    const shiftMonth = (deltaMonths, focusDay) => {
      const total = viewYear * 12 + (viewMonth - 1) + deltaMonths;
      viewYear = Math.floor(total / 12);
      viewMonth = ((total % 12) + 12) % 12 + 1;
      rebuildMonth(focusDay);
    };

    const setOpen = (next, restoreFocus) => {
      if (isModal) {
        const dlg = /** @type {HTMLDialogElement} */ (panel);
        if (next && !dlg.hasAttribute("open")) {
          root.classList.add("sm-date-picker--open");
          if (typeof dlg.showModal === "function") dlg.showModal();
          else dlg.setAttribute("open", "");
        } else if (!next && dlg.hasAttribute("open")) {
          root.classList.remove("sm-date-picker--open");
          if (typeof dlg.close === "function") dlg.close("dismiss");
          else dlg.removeAttribute("open");
        }
      } else {
        panel.hidden = !next;
        root.classList.toggle("sm-date-picker--open", next);
        if (next) {
          applyViewportFlip(toggle, panel, root, "below", "start");
        }
      }
      toggle.setAttribute("aria-expanded", next ? "true" : "false");
      if (next) {
        const target =
          panel.querySelector('.sm-date-picker__day[tabindex="0"]:not(:disabled)') ||
          enabledDays()[0];
        if (target instanceof HTMLElement) target.focus();
      } else if (restoreFocus && toggle.isConnected) {
        toggle.focus();
      }
    };

    toggle.addEventListener(
      "click",
      (event) => {
        if (isDisabledEl(toggle)) return;
        event.preventDefault();
        setOpen(!isOpen(), true);
      },
      { signal }
    );

    panel.addEventListener(
      "click",
      (event) => {
        const target = event.target;
        if (!(target instanceof Element)) return;
        if (target.closest("[data-sm-date-prev]")) {
          shiftMonth(-1);
          return;
        }
        if (target.closest("[data-sm-date-next]")) {
          shiftMonth(1);
          return;
        }
        if (target.closest("[data-sm-date-close]")) {
          setOpen(false, true);
          return;
        }
        const dayBtn = target.closest(".sm-date-picker__day");
        if (dayBtn instanceof HTMLButtonElement && !dayBtn.disabled) {
          const iso = dayBtn.getAttribute("data-sm-date");
          if (!iso) return;
          if (mode === "range" && startInput && endInput) {
            if (!awaitingEnd || !startInput.value || iso < startInput.value) {
              startInput.value = iso;
              endInput.value = "";
              awaitingEnd = true;
              rebuildMonth(Number.parseInt(iso.slice(8, 10), 10));
            } else {
              endInput.value = iso;
              awaitingEnd = false;
              endInput.dispatchEvent(new Event("change", { bubbles: true }));
              rebuildMonth(Number.parseInt(iso.slice(8, 10), 10));
              setOpen(false, true);
            }
          } else if (singleInput) {
            singleInput.value = iso;
            singleInput.dispatchEvent(new Event("change", { bubbles: true }));
            rebuildMonth(Number.parseInt(iso.slice(8, 10), 10));
            setOpen(false, true);
          }
        }
      },
      { signal }
    );

    // Handle Escape on `root` so any focused control inside `.sm-date-picker--open`
    // (day button, month nav, toggle button, or date input) closes the picker
    // first and isolates enclosing dialogs/sheets/drawers.
    root.addEventListener(
      "keydown",
      (event) => {
        if (event.key === "Escape" && isOpen() && !event.defaultPrevented) {
          event.preventDefault();
          event.stopPropagation();
          setOpen(false, true);
        }
      },
      { signal }
    );

    panel.addEventListener(
      "keydown",
      (event) => {
        const dayBtn = event.target instanceof Element
          ? event.target.closest(".sm-date-picker__day")
          : null;
        if (!(dayBtn instanceof HTMLButtonElement)) return;
        const iso = dayBtn.getAttribute("data-sm-date");
        if (!iso) return;
        const curDay = Number.parseInt(iso.slice(8, 10), 10);
        const rtl = isRtl(panel);

        if (event.key === "ArrowRight") {
          event.preventDefault();
          moveDay(curDay + (rtl ? -1 : 1));
        } else if (event.key === "ArrowLeft") {
          event.preventDefault();
          moveDay(curDay + (rtl ? 1 : -1));
        } else if (event.key === "ArrowDown") {
          event.preventDefault();
          moveDay(curDay + 7);
        } else if (event.key === "ArrowUp") {
          event.preventDefault();
          moveDay(curDay - 7);
        } else if (event.key === "Home") {
          event.preventDefault();
          const cell = dayBtn.closest("td");
          const row = cell?.closest("tr");
          const firstInRow = row?.querySelector(".sm-date-picker__day:not(:disabled)");
          if (firstInRow instanceof HTMLButtonElement) {
            const days = enabledDays();
            applyRovingTabindex(days, days.indexOf(firstInRow), true);
          }
        } else if (event.key === "End") {
          event.preventDefault();
          const row = dayBtn.closest("tr");
          const rowDays = row
            ? Array.from(row.querySelectorAll(".sm-date-picker__day:not(:disabled)"))
            : [];
          const lastInRow = rowDays[rowDays.length - 1];
          if (lastInRow instanceof HTMLButtonElement) {
            const days = enabledDays();
            applyRovingTabindex(days, days.indexOf(lastInRow), true);
          }
        } else if (event.key === "PageDown") {
          event.preventDefault();
          shiftMonth(event.shiftKey ? 12 : 1, curDay);
        } else if (event.key === "PageUp") {
          event.preventDefault();
          shiftMonth(event.shiftKey ? -12 : -1, curDay);
        }
      },
      { signal }
    );

    const moveDay = (targetDay) => {
      const daysInMonth = new Date(Date.UTC(viewYear, viewMonth, 0)).getUTCDate();
      if (targetDay < 1) {
        const prevDays = new Date(Date.UTC(viewYear, viewMonth - 1, 0)).getUTCDate();
        shiftMonth(-1, Math.max(1, prevDays + targetDay));
        return;
      }
      if (targetDay > daysInMonth) {
        shiftMonth(1, targetDay - daysInMonth);
        return;
      }
      const nextIso = formatIso(viewYear, viewMonth, targetDay);
      const nextBtn = panel.querySelector(
        `.sm-date-picker__day[data-sm-date="${escapeAttrValue(nextIso)}"]:not(:disabled)`
      );
      if (nextBtn instanceof HTMLButtonElement) {
        const days = enabledDays();
        applyRovingTabindex(days, days.indexOf(nextBtn), true);
      }
    };

    if (!isModal) {
      // Tabbing out of the docked picker closes it, so no stale
      // `.sm-date-picker--open` blocks an outer layer's Escape.
      closeOnFocusOut(
        this,
        () => {
          if (isOpen()) setOpen(false, false);
        },
        signal
      );
    }

    document.addEventListener(
      "click",
      (event) => {
        if (!isModal && isOpen() && event.target instanceof Node && !this.contains(event.target)) {
          setOpen(false, false);
        }
      },
      { signal }
    );
  }
}

/**
 * `<surface-time-picker>`: Spinbutton stepping, unit switching, auto-advance,
 * dial selection, and bidirectional sync with native `<input type="time">`.
 */
export class SurfaceTimePickerElement extends SurfaceElement {
  mount(signal) {
    const root = this.querySelector(".sm-time-picker");
    const nativeInput = /** @type {HTMLInputElement | null} */ (
      this.querySelector("[data-sm-time-native]")
    );
    const hourInput = /** @type {HTMLInputElement | null} */ (
      this.querySelector("[data-sm-time-hour]")
    );
    const minuteInput = /** @type {HTMLInputElement | null} */ (
      this.querySelector("[data-sm-time-minute]")
    );
    if (!root || !nativeInput || !hourInput || !minuteInput) return;

    const is12h = root.getAttribute("data-sm-time-format") === "12h";
    const dial = root.querySelector(".sm-time-picker__dial");

    let hour24 = Number.parseInt(root.getAttribute("data-sm-hour") || "9", 10) || 0;
    let minute = Number.parseInt(root.getAttribute("data-sm-minute") || "0", 10) || 0;

    const pad2 = (n) => String(n).padStart(2, "0");

    const syncAll = (emitChange) => {
      const isPm = hour24 >= 12;
      const dispHour = is12h ? (hour24 % 12 === 0 ? 12 : hour24 % 12) : hour24;
      hourInput.value = pad2(dispHour);
      hourInput.setAttribute("aria-valuenow", String(dispHour));
      minuteInput.value = pad2(minute);
      minuteInput.setAttribute("aria-valuenow", String(minute));
      nativeInput.value = `${pad2(hour24)}:${pad2(minute)}`;
      root.setAttribute("data-sm-hour", String(hour24));
      root.setAttribute("data-sm-minute", String(minute));

      for (const btn of root.querySelectorAll("[data-sm-time-period]")) {
        const period = btn.getAttribute("data-sm-time-period");
        const active = (period === "pm") === isPm;
        btn.classList.toggle("sm-time-picker__period-btn--active", active);
        btn.setAttribute("aria-pressed", active ? "true" : "false");
      }

      if (dial) {
        const step = dispHour % 12;
        dial.setAttribute("data-sm-dial-step", String(step));
        for (const mark of dial.querySelectorAll("[data-sm-dial-value]")) {
          const val = Number.parseInt(mark.getAttribute("data-sm-dial-value") || "0", 10);
          const active = val % 12 === step;
          mark.classList.toggle("sm-time-picker__dial-mark--active", active);
          mark.setAttribute("aria-selected", active ? "true" : "false");
        }
      }

      if (emitChange) {
        committed = nativeInput.value;
        nativeInput.dispatchEvent(new Event("change", { bubbles: true }));
      }
    };

    // The value the form would submit, kept current on every keystroke.
    let committed = nativeInput.value;
    const syncNative = () => {
      nativeInput.value = `${pad2(hour24)}:${pad2(minute)}`;
    };

    hourInput.addEventListener(
      "keydown",
      (event) => {
        if (event.key === "ArrowUp") {
          event.preventDefault();
          hour24 = (hour24 + 1) % 24;
          syncAll(true);
        } else if (event.key === "ArrowDown") {
          event.preventDefault();
          hour24 = (hour24 + 23) % 24;
          syncAll(true);
        } else if (event.key === "ArrowRight") {
          event.preventDefault();
          minuteInput.focus();
        }
      },
      { signal }
    );

    minuteInput.addEventListener(
      "keydown",
      (event) => {
        if (event.key === "ArrowUp") {
          event.preventDefault();
          minute = (minute + 1) % 60;
          syncAll(true);
        } else if (event.key === "ArrowDown") {
          event.preventDefault();
          minute = (minute + 59) % 60;
          syncAll(true);
        } else if (event.key === "ArrowLeft") {
          event.preventDefault();
          hourInput.focus();
        }
      },
      { signal }
    );

    hourInput.addEventListener(
      "input",
      () => {
        const digits = hourInput.value.replace(/\D/g, "");
        const parsed = Number.parseInt(digits, 10);
        if (Number.isFinite(parsed)) {
          if (is12h) {
            const clamped = Math.max(1, Math.min(12, parsed));
            const isPm = hour24 >= 12;
            hour24 = (clamped % 12) + (isPm ? 12 : 0);
          } else {
            hour24 = Math.max(0, Math.min(23, parsed));
          }
          syncNative();
          if (digits.length >= 2) {
            syncAll(true);
            minuteInput.focus();
          }
        }
      },
      { signal }
    );

    minuteInput.addEventListener(
      "input",
      () => {
        const digits = minuteInput.value.replace(/\D/g, "");
        const parsed = Number.parseInt(digits, 10);
        if (Number.isFinite(parsed)) {
          minute = Math.max(0, Math.min(59, parsed));
          syncNative();
          if (digits.length >= 2) {
            syncAll(true);
          }
        }
      },
      { signal }
    );

    // A single typed digit is a complete edit too. Commit it when the field
    // changes or loses focus, so the named `<input type="time">` submits it.
    for (const field of [hourInput, minuteInput]) {
      const commit = () => {
        const before = committed;
        syncAll(false);
        if (nativeInput.value !== before) {
          committed = nativeInput.value;
          nativeInput.dispatchEvent(new Event("change", { bubbles: true }));
        }
      };
      field.addEventListener("change", commit, { signal });
      field.addEventListener("blur", commit, { signal });
    }

    nativeInput.addEventListener(
      "change",
      () => {
        const parts = nativeInput.value.split(":");
        if (parts.length >= 2) {
          const h = Number.parseInt(parts[0], 10);
          const m = Number.parseInt(parts[1], 10);
          if (Number.isFinite(h) && h >= 0 && h <= 23 && Number.isFinite(m) && m >= 0 && m <= 59) {
            hour24 = h;
            minute = m;
            committed = nativeInput.value;
            syncAll(false);
          }
        }
      },
      { signal }
    );

    root.addEventListener(
      "click",
      (event) => {
        const target = event.target;
        if (!(target instanceof Element)) return;
        const periodBtn = target.closest("[data-sm-time-period]");
        if (periodBtn && !isDisabledEl(periodBtn)) {
          const wantPm = periodBtn.getAttribute("data-sm-time-period") === "pm";
          if (wantPm && hour24 < 12) hour24 += 12;
          else if (!wantPm && hour24 >= 12) hour24 -= 12;
          syncAll(true);
          return;
        }
        const dialMark = target.closest("[data-sm-dial-value]");
        if (dialMark && !isDisabledEl(dialMark)) {
          const v = Number.parseInt(dialMark.getAttribute("data-sm-dial-value") || "12", 10);
          const isPm = hour24 >= 12;
          hour24 = (v % 12) + (isPm ? 12 : 0);
          syncAll(true);
        }
      },
      { signal }
    );
  }
}

/**
 * Define all 25 registered Surface Light-DOM custom elements in the browser registry.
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
  registerSurfaceElement("surface-icon-button", SurfaceIconButtonElement);
  registerSurfaceElement("surface-segmented-button", SurfaceSegmentedButtonElement);
  registerSurfaceElement("surface-button-group", SurfaceButtonGroupElement);
  registerSurfaceElement("surface-split-button", SurfaceSplitButtonElement);
  registerSurfaceElement("surface-fab-menu", SurfaceFabMenuElement);
  registerSurfaceElement("surface-slider", SurfaceSliderElement);
  registerSurfaceElement("surface-scroll-field", SurfaceScrollFieldElement);
  registerSurfaceElement("surface-search", SurfaceSearchElement);
  registerSurfaceElement("surface-sheet", SurfaceSheetElement);
  registerSurfaceElement("surface-carousel", SurfaceCarouselElement);
  registerSurfaceElement("surface-list", SurfaceListElement);
  registerSurfaceElement("surface-tooltip", SurfaceTooltipElement);
  registerSurfaceElement("surface-toolbar", SurfaceToolbarElement);
  registerSurfaceElement("surface-date-picker", SurfaceDatePickerElement);
  registerSurfaceElement("surface-time-picker", SurfaceTimePickerElement);
}

// Auto-define when loaded in a browser module graph.
defineSurfaceElements();

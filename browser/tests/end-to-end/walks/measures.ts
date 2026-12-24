// What a walk measures of a screen as it stands (UXQ-1.5, UXQ-1.7, UXQ-1.8). Each function runs in
// the page and gives one line for each part that misses the rule, so it uses nothing of this
// module but its arguments.

/** The parts of the page that leave the window, cover another, are cut or scroll a second way. */
export function misplaced(): string[] {
  const found: string[] = [];
  const width = document.documentElement.clientWidth;

  /** What a person would call `element`. */
  const nameOf = (element: Element): string => {
    const component = element.getAttribute("data-component") ?? element.getAttribute("role");
    const text = (element.getAttribute("aria-label") ?? element.textContent ?? "").trim();
    return `<${element.localName}${component === null ? "" : ` ${component}`}> "${text.replaceAll(/\s+/gu, " ").slice(0, 40)}"`;
  };

  /** Whether only a screen reader reads `element`: it, or what holds it, is clipped to nothing. */
  const isClipped = (element: Element | null): boolean =>
    element !== null &&
    (getComputedStyle(element).clipPath === "inset(50%)" || isClipped(element.parentElement));

  /** Whether a person sees `element`. */
  const isSeen = (element: Element): boolean =>
    element.checkVisibility({ opacityProperty: true, visibilityProperty: true }) &&
    element.closest("[data-leaving]") === null &&
    !isClipped(element);

  /** The layer `element` is drawn in: what stays while the page scrolls, or what is over it. */
  const layerOf = (element: Element): Element | null => {
    for (let each: Element | null = element; each !== null; each = each.parentElement) {
      const { position } = getComputedStyle(each);
      if (position === "fixed" || position === "sticky" || each.matches(".ceyx-layer, [popover]")) {
        return each;
      }
    }
    return null;
  };

  /** What scrolls sideways around `element` because its rule says so: the tabs of NAV-21.9. */
  const scrollerOf = (element: Element): Element | null => element.closest(".ceyx-tabs");

  if (document.documentElement.scrollWidth > width) {
    found.push(`the page scrolls sideways: ${String(document.documentElement.scrollWidth)} px`);
  }

  /** What is seen of `box`, of `element`: a part scrolled out of what holds it is over nothing. */
  const seenOf = (element: Element, box: DOMRect): DOMRect => {
    let [top, bottom] = [box.top, box.bottom];
    for (let each = element.parentElement; each !== null; each = each.parentElement) {
      const { overflowY, position } = getComputedStyle(each);
      if (overflowY === "auto" || overflowY === "scroll") {
        const holder = each.getBoundingClientRect();
        [top, bottom] = [Math.max(top, holder.top), Math.min(bottom, holder.bottom)];
      }
      if (position === "fixed") {
        break;
      }
    }
    return new DOMRect(box.x, top, box.width, Math.max(0, bottom - top));
  };

  interface Part {
    readonly element: Element;
    readonly box: DOMRect;
    readonly seen: DOMRect;
    readonly layer: Element | null;
  }
  const parts: Part[] = [];
  const controls = "button, a[href], input, select, textarea, [role='treeitem'], [role='option']";
  for (const element of document.body.querySelectorAll(controls)) {
    const box = element.getBoundingClientRect();
    if (isSeen(element) && box.width > 1 && box.height > 1) {
      parts.push({ element, box, seen: seenOf(element, box), layer: layerOf(element) });
    }
  }
  const texts = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  for (let node = texts.nextNode(); node !== null; node = texts.nextNode()) {
    const element = node.parentElement;
    if (element !== null && (node.textContent ?? "").trim() !== "" && isSeen(element)) {
      const range = document.createRange();
      range.selectNodeContents(node);
      const box = range.getBoundingClientRect();
      // What an ellipsis takes away is not drawn, and its element says where the text ends.
      const own = element.getBoundingClientRect();
      const { textOverflow, webkitLineClamp } = getComputedStyle(element);
      const isShortened = textOverflow === "ellipsis" || webkitLineClamp !== "none";
      const drawn = isShortened
        ? new DOMRect(own.x, own.y, Math.min(own.width, box.width), own.height)
        : box;
      if (drawn.width > 1 && drawn.height > 1) {
        parts.push({
          element,
          box: drawn,
          seen: seenOf(element, drawn),
          layer: layerOf(element),
        });
      }
    }
  }

  for (const { element, box } of parts) {
    if ((box.right > width + 1 || box.left < -1) && scrollerOf(element) === null) {
      found.push(`${nameOf(element)} leaves the window: ${String(Math.round(box.right))} px`);
    }
  }

  parts.forEach((one, index) => {
    for (const other of parts.slice(index + 1)) {
      const isInside = one.element.contains(other.element) || other.element.contains(one.element);
      const across =
        Math.min(one.seen.right, other.seen.right) - Math.max(one.seen.left, other.seen.left);
      const down =
        Math.min(one.seen.bottom, other.seen.bottom) - Math.max(one.seen.top, other.seen.top);
      if (!isInside && one.layer === other.layer && across > 1 && down > 1) {
        found.push(`${nameOf(one.element)} is over ${nameOf(other.element)}`);
      }
    }
  });

  for (const element of document.body.querySelectorAll("*")) {
    if (!(element instanceof HTMLElement) || !isSeen(element)) {
      continue;
    }
    const style = getComputedStyle(element);
    const isCutAcross = element.scrollWidth > element.clientWidth + 1;
    const isCutDown = element.scrollHeight > element.clientHeight + 1;
    const holdsText = [...element.childNodes].some(
      (node) => node.nodeType === Node.TEXT_NODE && (node.textContent ?? "").trim() !== "",
    );
    const isShortened = style.textOverflow === "ellipsis" || style.webkitLineClamp !== "none";
    if (holdsText && !isShortened) {
      const [across, down] = [style.overflowX !== "visible", style.overflowY !== "visible"];
      if ((isCutAcross && across) || (isCutDown && down)) {
        found.push(`${nameOf(element)} is cut`);
      }
    }
    const scrollsAcross = ["auto", "scroll"].includes(style.overflowX) && isCutAcross;
    if (scrollsAcross && scrollerOf(element) === null) {
      found.push(`${nameOf(element)} scrolls sideways`);
    }
  }
  return [...new Set(found)];
}

/** The computed colors, sizes of text, spaces, radii and durations that are no design token. */
export function unknownValues(): string[] {
  const found: string[] = [];
  if (matchMedia("(forced-colors: active)").matches) {
    return found;
  }
  const probe = document.body.appendChild(document.createElement("span"));
  const root = getComputedStyle(document.documentElement);
  const names = new Set<string>();
  const written = new Set<string>();
  for (const sheet of [...document.styleSheets, ...document.adoptedStyleSheets]) {
    for (const rule of sheet.cssRules) {
      if (rule instanceof CSSStyleRule) {
        for (const name of [...rule.style].filter((each) => each.startsWith("--"))) {
          names.add(name);
          // The colors of every theme are tokens: a picture of the dark one is drawn in the light.
          if (name.startsWith("--color-")) {
            written.add(rule.style.getPropertyValue(name));
          }
        }
      }
    }
  }

  /** What `property` computes to for each token whose name starts with `start`. */
  const tokens = (start: string, property: "color" | "width" | "transitionDuration") => {
    const values = new Set<string>();
    for (const name of [...names].filter((each) => each.startsWith(start))) {
      probe.style.cssText = `position: absolute; transition: none`;
      probe.style[property] = root.getPropertyValue(name);
      values.add(getComputedStyle(probe)[property]);
    }
    return values;
  };
  const colors = tokens("--color-", "color").add("rgba(0, 0, 0, 0)");
  for (const color of written) {
    probe.style.color = color;
    colors.add(getComputedStyle(probe).color);
  }
  const sizes = new Set([...tokens("--font-size-", "width")].filter((size) => size.endsWith("px")));
  /** The CSS px of the token `name`. */
  const px = (name: string): number => Number.parseFloat(root.getPropertyValue(name));
  /** Whether the corner of `element` has the center of that of something around it. */
  const isConcentric = (element: Element, radius: number): boolean => {
    const { left } = element.getBoundingClientRect();
    for (let around = element.parentElement; around !== null; around = around.parentElement) {
      const gap = left - around.getBoundingClientRect().left;
      const outer = Number.parseFloat(getComputedStyle(around).borderTopLeftRadius);
      if (gap > 0 && Math.abs(outer - gap - radius) < 0.1) {
        return true;
      }
    }
    return false;
  };
  // A corner around another, or inside it, follows it at the width of the border between them.
  const strokes = [...tokens("--stroke-", "width")].map(Number.parseFloat);
  const rounded = [...tokens("--radius-", "width")].map(Number.parseFloat);
  const radii = new Set([
    ...rounded.flatMap((radius) =>
      [0, ...strokes, ...strokes.map((stroke) => -stroke)].map(
        (stroke) => `${String(radius + stroke)}px`,
      ),
    ),
    "0px",
    "50%",
    // The card of the choices of Sign-in, `radius.panel` and `space.8` (REL-6.1).
    `${String(px("--radius-panel") + px("--space-8"))}px`,
  ]);
  const spaces = new Set([...tokens("--space-", "width"), "0px", "normal", "auto"]);
  const durations = tokens("--duration-", "transitionDuration").add("0s");
  probe.remove();

  /** Keeps `value` of `property` of `element` when no token has it. */
  const check = (element: Element, property: string, value: string, known: Set<string>): void => {
    if (!known.has(value)) {
      const component = element.closest("[data-component]")?.getAttribute("data-component") ?? "";
      const classes = [...element.classList].filter((name) => !name.startsWith("s-")).join(".");
      found.push(`${component} <${element.localName} .${classes}> has ${property} ${value}`);
    }
  };

  for (const element of document.body.querySelectorAll("*")) {
    if (!element.checkVisibility({ visibilityProperty: true }) || element.closest(".ceyx-hidden")) {
      continue;
    }
    const style = getComputedStyle(element);
    check(element, "background-color", style.backgroundColor, colors);
    for (const side of ["Top", "Right", "Bottom", "Left"] as const) {
      if (style[`border${side}Width`] !== "0px") {
        check(element, "border-color", style[`border${side}Color`], colors);
      }
    }
    const isRead = [...element.childNodes].some(
      (node) => node.nodeType === Node.TEXT_NODE && (node.textContent ?? "").trim() !== "",
    );
    if (isRead) {
      check(element, "color", style.color, colors);
      check(element, "font-size", style.fontSize, sizes);
    }
    if (!isConcentric(element, Number.parseFloat(style.borderTopLeftRadius))) {
      check(element, "border-radius", style.borderTopLeftRadius, radii);
    }
    check(element, "gap", style.columnGap, spaces);
    check(element, "gap", style.rowGap, spaces);
    for (const duration of style.transitionDuration.split(", ")) {
      check(element, "transition-duration", duration, durations);
    }
  }
  return [...new Set(found)];
}

/** How many Primary Buttons the open dialog shows, or the screen when none is open (UXQ-1.8). */
export function primaryButtons(): number {
  const isSeen = (element: Element): boolean =>
    element.checkVisibility({ visibilityProperty: true }) &&
    element.closest("[data-leaving]") === null;
  const dialogs = [...document.querySelectorAll("[role='dialog'], [role='alertdialog']")];
  const place = dialogs.filter(isSeen).at(-1) ?? document.body;
  return [...place.querySelectorAll("[data-emphasis='primary']")].filter(isSeen).length;
}

/** A control as a person reads it: its icon, if any, and its text or its name. */
export interface ReadControl {
  /** The name of its icon; none when it has none. */
  readonly icon: string | undefined;
  /** Its text, or its accessible name when it shows none. */
  readonly text: string;
}

/**
 * The controls that do an act or lead to a place, as a person reads them now (UXQ-1.7). The arrow of
 * a control that opens says that it opens and not what it does, and the text of a Select is the
 * value it holds.
 */
export function readControls(): ReadControl[] {
  const acts = "button:not([role='combobox']), a[href], [role='menuitem']";
  return [...document.body.querySelectorAll(acts)]
    .filter(
      (element) =>
        element.checkVisibility({ visibilityProperty: true }) &&
        element.getAttribute("aria-busy") !== "true" &&
        element.closest("[data-leaving]") === null,
    )
    .map((element) => ({
      icon:
        element
          .querySelector("[data-icon]:not([data-icon^='chevron'])")
          ?.getAttribute("data-icon") ?? undefined,
      text: (element.getAttribute("aria-label") ?? element.textContent ?? "")
        .trim()
        .replaceAll(/\s+/gu, " "),
    }));
}

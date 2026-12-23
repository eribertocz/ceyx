// What a walk records in the page from its first drawing to its last: each part that jumped
// (UXQ-1.2) and each movement of something else than `transform` and `opacity` (UXQ-1.4). The
// function runs in the page before any script of it, so it uses nothing of this module.

/** What the recorder of a page found. */
export interface Recorded {
  /** Each part that moved outside the 500 ms after a press, with where it was and where it is. */
  readonly jumps: string[];
  /** Each movement of a property that costs a layout or a drawing. */
  readonly movements: string[];
}

/** Records in `globalThis.recorded` what moves on the page. */
export function record(): void {
  const recorded: Recorded = { jumps: [], movements: [] };
  Object.assign(globalThis, { recorded });

  /** What a person would call `node`: its component, its classes and the start of its text. */
  const nameOf = (node: Node | null): string => {
    const element = node instanceof Element ? node : (node?.parentElement ?? null);
    if (element === null) {
      return "a part that left";
    }
    const component = element.getAttribute("data-component") ?? element.getAttribute("data-part");
    const text = (element.textContent ?? "").trim().replaceAll(/\s+/gu, " ").slice(0, 40);
    const classes = [...element.classList].filter((name) => !name.startsWith("s-")).join(".");
    return `<${element.localName}${component === null ? "" : ` ${component}`} .${classes}> "${text}"`;
  };

  /** `rectangle` as a person reads it. */
  const placeOf = ({ x, y, width, height }: DOMRectReadOnly): string =>
    `${[x, y].map(Math.round).join(",")} ${[width, height].map(Math.round).join("×")}`;

  interface Shift extends PerformanceEntry {
    readonly hadRecentInput: boolean;
    readonly sources: readonly {
      readonly node: Node | null;
      readonly previousRect: DOMRectReadOnly;
      readonly currentRect: DOMRectReadOnly;
    }[];
  }

  // Only Chromium reports the layout shift; elsewhere nothing is observed (UXQ-1.2).
  if (PerformanceObserver.supportedEntryTypes.includes("layout-shift")) {
    new PerformanceObserver((list) => {
      for (const shift of list.getEntries() as Shift[]) {
        if (!shift.hadRecentInput) {
          for (const { node, previousRect, currentRect } of shift.sources) {
            recorded.jumps.push(
              `${nameOf(node)} from ${placeOf(previousRect)} to ${placeOf(currentRect)}`,
            );
          }
        }
      }
    }).observe({ type: "layout-shift", buffered: true });
  }

  /** The properties that move without a layout; `display` only waits for the end of a way back. */
  const cheap = ["transform", "opacity", "scale", "translate", "rotate", "display"];

  /** Keeps `property` of `target` when moving it costs a layout or a drawing. */
  const moved = (target: Element | null, property: string): void => {
    if (!cheap.includes(property)) {
      recorded.movements.push(`${nameOf(target)} moves ${property}`);
    }
  };

  /** Keeps what the frames of `animation` move. */
  const animated = (target: Element | null, animation: Animation): void => {
    const { effect } = animation;
    const frames = effect instanceof KeyframeEffect ? effect.getKeyframes() : [];
    const told = ["offset", "computedOffset", "easing", "composite"];
    for (const property of new Set(frames.flatMap((frame) => Object.keys(frame)))) {
      if (!told.includes(property)) {
        moved(target, property);
      }
    }
  };

  addEventListener("transitionrun", ({ target, propertyName }) => {
    moved(target as Element, propertyName);
  });
  addEventListener("animationstart", ({ target }) => {
    for (const animation of (target as Element).getAnimations()) {
      if (animation instanceof CSSAnimation) {
        animated(target as Element, animation);
      }
    }
  });
  const animate = Element.prototype.animate;
  Element.prototype.animate = function (...given) {
    const animation = animate.apply(this, given);
    animated(this, animation);
    return animation;
  };
}

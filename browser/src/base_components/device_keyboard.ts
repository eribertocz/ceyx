/**
 * The keyboard of the device (DSG-10.4): a phone draws it over the page, which stays as high as it was,
 * and only the visual viewport of the browser says what is left in sight. A dialog stands whole in what
 * is left, and a field of a screen is scrolled out from under it. Without such a keyboard nothing here
 * moves anything, nor does a page a person makes larger with two fingers.
 */
import { slideFrom } from "./movement";
import { onceDrawnAndResized } from "./resized";

/** What the browser says of the part of the page in sight. */
export type InSight = Pick<VisualViewport, "height" | "offsetTop" | "scale">;

/** What of a window is out of sight over and under the part that is left, in CSS px. */
export interface OutOfSight {
  readonly above: number;
  readonly below: number;
}

/** Nothing out of sight. */
const NOTHING: OutOfSight = { above: 0, below: 0 };

/** The room between a field of a screen and the keyboard, in CSS px. */
const APART = 8;

/** What a keyboard leaves out of sight of a window `height` high; nothing when there is none. */
export function besideKeyboard(height: number, sight: InSight): OutOfSight {
  // A page made larger has less in sight too, and its scale says so.
  if (height - sight.height * sight.scale <= 1) {
    return NOTHING;
  }
  return {
    above: Math.max(0, Math.round(sight.offsetTop)),
    below: Math.max(0, Math.round(height - sight.offsetTop - sight.height)),
  };
}

/** Runs `act` whenever what is in sight changes, until the returned function is called. */
function whenSightChanges(act: () => void): () => void {
  const sight = globalThis.visualViewport;
  sight?.addEventListener("resize", act);
  sight?.addEventListener("scroll", act);
  return () => {
    sight?.removeEventListener("resize", act);
    sight?.removeEventListener("scroll", act);
  };
}

/** The field of `holder` that has the focus, with its label. */
function fieldIn(holder: Element): Element | undefined {
  const focused = document.activeElement;
  return focused !== null && focused !== holder && holder.contains(focused)
    ? (focused.closest("[data-component]") ?? focused)
    : undefined;
}

/** Scrolls `body`, of a dialog, until its field with the focus is in sight. */
function showField(body: HTMLElement): void {
  const field = fieldIn(body)?.getBoundingClientRect();
  if (field === undefined) {
    return;
  }
  const { top, bottom } = body.getBoundingClientRect();
  if (field.top < top || field.height > bottom - top) {
    body.scrollTop += field.top - top;
  } else if (field.bottom > bottom) {
    body.scrollTop += field.bottom - bottom;
  }
}

/**
 * The dialog that holds `body` stands in what the keyboard leaves of the window, and slides there and
 * back (UXQ-5.1). Where so little is left that its field would not be in sight, its Buttons stand
 * beside its body (`data-low`). What the body holds may be laid out again in the new place, or change
 * while the person types: its field stays in sight then too.
 */
export function standOverKeyboard(body: HTMLElement): { destroy: () => void } {
  const content = body.closest<HTMLElement>(".ceyx-dialog");
  const positioner = body.closest<HTMLElement>(".ceyx-dialog-positioner");
  const sight = globalThis.visualViewport;
  if (content === null || positioner === null || sight === null || sight === undefined) {
    return { destroy: () => undefined };
  }
  let now = NOTHING;
  let unfollow = (): void => undefined;
  const stand = (slides: boolean): void => {
    const height = positioner.offsetHeight + now.above + now.below;
    const next = besideKeyboard(height, sight);
    if (next.above === now.above && next.below === now.below) {
      return;
    }
    const old = content.getBoundingClientRect().top;
    now = next;
    const isOver = next !== NOTHING;
    positioner.toggleAttribute("data-over-keyboard", isOver);
    positioner.style.insetBlock = isOver ? `${String(next.above)}px ${String(next.below)}px` : "";
    positioner.removeAttribute("data-low");
    const field = fieldIn(body);
    const isLow =
      content.scrollHeight > content.clientHeight ||
      (field !== undefined && body.clientHeight < field.getBoundingClientRect().height);
    positioner.toggleAttribute("data-low", isOver && isLow);
    showField(body);
    unfollow();
    if (isOver) {
      unfollow = onceDrawnAndResized([body, ...body.children], () => {
        showField(body);
      });
    }
    if (slides) {
      slideFrom([{ element: content, old }], "top");
    }
  };
  stand(false);
  const stop = whenSightChanges(() => {
    stand(true);
  });
  return {
    destroy: () => {
      stop();
      unfollow();
    },
  };
}

/**
 * Keeps the field of the screen that has the focus over the keyboard: the page scrolls, with the
 * room for it while the keyboard is there. The returned function stops it.
 */
export function keepFieldOverKeyboard(): () => void {
  const { body } = document;
  const show = (): void => {
    const sight = globalThis.visualViewport;
    const field = fieldIn(body);
    if (sight === null || sight === undefined) {
      return;
    }
    const { below } = besideKeyboard(innerHeight, sight);
    if (below === 0 || field === undefined || field.closest(".ceyx-dialog") !== null) {
      body.style.paddingBlockEnd = "";
      return;
    }
    const under = field.getBoundingClientRect().bottom + APART - (sight.offsetTop + sight.height);
    if (under > 0) {
      body.style.paddingBlockEnd = `${String(below)}px`;
      scrollBy({ top: under, behavior: "instant" });
    }
  };
  const stop = whenSightChanges(show);
  return () => {
    stop();
    body.style.paddingBlockEnd = "";
  };
}

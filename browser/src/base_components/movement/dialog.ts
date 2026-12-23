/**
 * The movement of a dialog (UXQ-5.1): it rises 8 px and grows from 0.98 with its opacity while the
 * scrim fades; under 640 px it comes up from the lower edge. It closes the same way back, as a
 * picture of itself, so that the act and the focus wait for nothing; closed in the middle of its
 * opening, or opened again in the middle of its closing, it goes on from where it is (UXQ-5.2).
 */
import { EASING_ENTER, EASING_EXIT, OPEN_DURATION, RISE, TOUCH_DURATION } from "../timing";
import { GHOST_ATTRIBUTE, ghostOf, removeAfter } from "./ghost";
import { play, type MovementState } from "./play";

/** The parts of a dialog that move. */
interface Parts {
  /** What places the dialog in the window. */
  readonly positioner: HTMLElement;
  /** The dialog. */
  readonly content: HTMLElement;
  /** What is behind it, once it is in the page: it may come after the dialog. */
  scrim?: HTMLElement;
}

/** The parts of the dialog that holds `inside`. */
function partsOf(inside: HTMLElement): Parts | undefined {
  const content = inside.closest<HTMLElement>(".ceyx-dialog");
  const positioner = inside.closest<HTMLElement>(".ceyx-dialog-positioner");
  if (content === null || positioner === null) {
    return undefined;
  }
  return { positioner, content };
}

/** Fades in what is behind the dialog of `parts`, from `start`, when it is in the page. */
function fadeScrim(parts: Parts, start: number): boolean {
  const before = parts.positioner.previousElementSibling;
  if (!(before instanceof HTMLElement) || !before.classList.contains("ceyx-dialog-backdrop")) {
    return false;
  }
  parts.scrim = before;
  const way = { duration: OPEN_DURATION, easing: EASING_ENTER };
  play(before, { from: { opacity: start }, to: { opacity: 1 }, ...way });
  return true;
}

/** The state of a dialog that is `open` of the way open, from 0 to 1; a sheet when `isSheet`. */
function stateAt(open: number, isSheet: boolean): MovementState {
  const left = 1 - open;
  if (isSheet) {
    return { opacity: 1, transform: `translateY(${String(left * 100)}%)` };
  }
  const scale = String(1 - left * 0.02);
  return { opacity: open, transform: `translateY(${String(left * RISE)}px) scale(${scale})` };
}

/** How far `movement` went, from 0 to 1, its easing included; 1 once it ended. */
function progressOf(movement: Animation | undefined): number {
  return movement?.effect?.getComputedTiming().progress ?? 1;
}

/** The places the parts of a dialog were scrolled to, by their order in it. */
type Scrolls = Map<number, number>;

/** Shows the picture of `parts`, going away from `open` of the way open. */
function leave(parts: Parts, open: number, isSheet: boolean, scrolls: Scrolls): void {
  const page = parts.positioner.ownerDocument.body;
  const pictures = [parts.scrim, parts.positioner].map((part) =>
    part === undefined ? undefined : page.appendChild(ghostOf(part)),
  );
  const [scrim, positioner] = pictures;
  const content = positioner?.querySelector<HTMLElement>(".ceyx-dialog") ?? undefined;
  if (positioner === undefined || content === undefined) {
    return;
  }
  const drawn = content.querySelectorAll("*");
  scrolls.forEach((top, index) => {
    drawn[index]?.scrollTo(0, top);
  });
  const way = { duration: TOUCH_DURATION, easing: EASING_EXIT };
  const closed = stateAt(0, isSheet);
  removeAfter(positioner, play(content, { from: stateAt(open, isSheet), to: closed, ...way }));
  if (scrim !== undefined) {
    removeAfter(scrim, play(scrim, { from: { opacity: open }, to: { opacity: 0 }, ...way }));
  }
}

/** How far open the picture of a dialog that is still going away is; it leaves its place. */
function takenFromPicture(page: HTMLElement): number {
  const pictures = [...page.querySelectorAll<HTMLElement>(`body > [${GHOST_ATTRIBUTE}]`)];
  const moving = pictures.flatMap((picture) => picture.getAnimations({ subtree: true }));
  const open = moving.length === 0 ? 0 : 1 - progressOf(moving[0]);
  for (const picture of pictures) {
    picture.remove();
  }
  return open;
}

/**
 * The movement of the dialog that holds `inside`, a part of it that is there while it is open. A
 * sheet is one whose positioner has `data-sheet`.
 */
export function dialogMovement(inside: HTMLElement): { destroy: () => void } {
  const parts = partsOf(inside);
  if (parts === undefined || typeof inside.animate !== "function") {
    return { destroy: () => undefined };
  }
  const isSheet = (): boolean => parts.positioner.hasAttribute("data-sheet");
  const start = takenFromPicture(parts.content.ownerDocument.body);
  const opening = play(parts.content, {
    from: stateAt(start, isSheet()),
    to: stateAt(1, isSheet()),
    duration: OPEN_DURATION,
    easing: EASING_ENTER,
  });
  if (!fadeScrim(parts, start)) {
    queueMicrotask(() => {
      fadeScrim(parts, start);
    });
  }
  const scrolls: Scrolls = new Map();
  const scrolled = (event: Event): void => {
    if (event.target instanceof Element) {
      const index = [...parts.content.querySelectorAll("*")].indexOf(event.target);
      scrolls.set(index, event.target.scrollTop);
    }
  };
  parts.content.addEventListener("scroll", scrolled, { capture: true });
  return {
    destroy: () => {
      const open = start + (1 - start) * progressOf(opening);
      leave(parts, open, isSheet(), scrolls);
    },
  };
}

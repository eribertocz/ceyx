/**
 * The icons made ready after the application starts (UXQ-5.6): each is a small file Ceyx serves, and
 * the browser reads one the first time it is drawn, in the middle of the task that draws it. Read
 * before, one after another while the page has nothing else to do, an icon costs a press nothing.
 */
import { ICON_NAMES, iconAddress, type IconName } from "./names";

/**
 * The icons that a press draws and the screen before it did not: those of the menus of an item and
 * of a folder, of the message that answers an act, of More, of the menu of the person and of the
 * bar. They are read first, as the person may press at once, and what opens then moves (UXQ-5.3).
 */
const OPENED_BY_A_PRESS: readonly IconName[] = [
  "star",
  "pin",
  "pencil",
  "tag",
  "folder-input",
  "badge-check",
  "users",
  "trash",
  "circle-check",
  "x",
  "shield",
  "settings-2",
  "activity",
  "keyboard",
  "log-out",
  "panel-left-open",
];

/**
 * The icons that only a panel with figures draws. Each picture held takes some 60 KB of the memory of
 * the page, so that no screen without a figure pays for them (UXQ-6.2): a panel makes them ready as it
 * comes in, before it has its figures, and lets them go when it leaves.
 */
export const FIGURE_ICONS: readonly IconName[] = [
  "arrow-down-right",
  "arrow-up-right",
  "circle-minus",
  "funnel",
  "minus",
];

/** Every other icon once, in the order it is read. */
const IN_ORDER: readonly IconName[] = [...new Set([...OPENED_BY_A_PRESS, ...ICON_NAMES])].filter(
  (name) => !FIGURE_ICONS.includes(name),
);

/** Runs `next` when the page has nothing to do; a browser without idle time gives it a task. */
function whenIdle(next: () => void): void {
  if (typeof requestIdleCallback === "function") {
    requestIdleCallback(next);
  } else {
    setTimeout(next);
  }
}

/**
 * Reads the icons at `addresses` one after another, each once `settled` says that nothing moves, as
 * even a small file takes the page a moment (UXQ-5.3), and holds them in the memory of the page until the
 * returned function lets them go.
 */
export function readyIcons(
  settled: (next: () => void) => unknown,
  addresses: readonly string[] = IN_ORDER.map(iconAddress),
): () => void {
  let pictures: readonly HTMLImageElement[] | undefined = [];
  const read = (index: number): void => {
    const address = addresses[index];
    if (address === undefined || pictures === undefined) {
      return;
    }
    const picture = new Image();
    // As a mask asks for it, so that it is the same picture.
    picture.crossOrigin = "anonymous";
    const next = (): void => {
      settled(() => {
        whenIdle(() => read(index + 1));
      });
    };
    picture.addEventListener("load", next);
    picture.addEventListener("error", next);
    picture.src = address;
    pictures = [...pictures, picture];
  };
  whenIdle(() => read(0));
  return () => {
    pictures = undefined;
  };
}

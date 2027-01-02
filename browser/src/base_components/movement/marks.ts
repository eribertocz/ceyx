/**
 * How the marks of a chart and the figure of a card move (DSG-7.2, VIS-12, KPI-1.9): marks grow from
 * their base when they come and go from their old place to the new one when their data changes, all
 * together; a figure is the new one at once, and a picture of the old one fades as it comes in, so
 * that no number between the two is ever shown. Under reduced motion no mark changes its place (DSG-7.5).
 */
import { motionIsReduced } from "../../design_layer";
import {
  EASING_ENTER,
  EASING_EXIT,
  EASING_MOVE,
  MOVE_DURATION,
  OPEN_DURATION,
  TOUCH_DURATION,
} from "../timing";
import { ghostOf, removeAfter } from "./ghost";
import { play } from "./play";

/** The marks `marks` grow from their base, the origin of their transform (VIS-12.11). */
export function marksGrow(marks: Element): Animation | undefined {
  return play(marks, {
    from: { transform: "scaleY(0)" },
    to: { transform: "none" },
    duration: OPEN_DURATION,
    easing: EASING_ENTER,
  });
}

/** What stands on the marks, such as their points, comes in once they are at their place. */
export function onMarksShow(standing: Element): Animation | undefined {
  return play(standing, {
    from: { opacity: 0 },
    to: { opacity: 1 },
    duration: TOUCH_DURATION,
    easing: EASING_ENTER,
    delay: motionIsReduced(standing) ? 0 : OPEN_DURATION,
  });
}

/** The marks `marks` come in at their place. */
function marksShow(marks: Element): Animation | undefined {
  return play(marks, {
    from: { opacity: 0 },
    to: { opacity: 1 },
    duration: OPEN_DURATION,
    easing: EASING_ENTER,
  });
}

/** The commands of a path, without their numbers: two paths with the same ones can be mixed. */
function commandsOf(path: string): string {
  return path.replaceAll(/[^A-Z]/giu, "");
}

/** Whether the browser moves a path from a form to another. */
function movesPaths(): boolean {
  return typeof CSS !== "undefined" && CSS.supports("d", 'path("M0,0")');
}

/**
 * The mark `mark`, whose path is now `to`, goes there from `from`. A path of another form, and any
 * path where the browser does not move them, fades in at its new place instead.
 */
export function markMoves(mark: Element, from: string, to: string): Animation | undefined {
  if (from === to) {
    return undefined;
  }
  if (from === "" || commandsOf(from) !== commandsOf(to) || !movesPaths()) {
    return marksShow(mark);
  }
  return play(mark, {
    from: { path: from },
    to: { path: to },
    duration: MOVE_DURATION,
    easing: EASING_MOVE,
  });
}

/** What a figure says. */
export interface FigureSaid {
  /** What it is of: another one is another figure, however it is written. */
  readonly value: string;
  /** How it is written. */
  readonly text: string;
}

/**
 * The figure `figure`, which says `said`: when it is another figure the new one takes its place at
 * once, and the two cross as they fade, for `duration.open` at most (KPI-1.9). One that is only
 * written in another way, as when its room changes, does not move.
 */
export function figureChanges(
  figure: HTMLElement,
  said: FigureSaid,
): { update: (said: FigureSaid) => void } {
  let shown = said;
  let picture = ghostOf(figure);
  return {
    update: (next) => {
      const [old, isOther] = [picture, next.value !== shown.value];
      shown = next;
      picture = ghostOf(figure);
      const place = figure.parentElement;
      if (!isOther || place === null) {
        return;
      }
      old.style.position = "absolute";
      old.style.left = `${String(figure.offsetLeft)}px`;
      old.style.top = `${String(figure.offsetTop)}px`;
      place.append(old);
      const enter = { duration: OPEN_DURATION, easing: EASING_ENTER };
      play(figure, { from: { opacity: 0 }, to: { opacity: 1 }, ...enter });
      const exit = { duration: TOUCH_DURATION, easing: EASING_EXIT };
      removeAfter(old, play(old, { from: { opacity: 1 }, to: { opacity: 0 }, ...exit }));
    },
  };
}

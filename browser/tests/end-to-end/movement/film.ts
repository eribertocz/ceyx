// What the films of the movements share (UXQ-5.4): every movement of the page is held as soon as
// it starts, so that the test sets its clock, at its start, its 25, 50 and 75 % and its end, and
// one image is compared at each.
import type { Page } from "@playwright/test";

import { TOUCH_DURATION } from "../../../src/base_components/timing";
import { expect } from "../base_components/gallery";
import type { Movement } from "./movements";
import { adoptStyle } from "../base_components/gallery";

/** The moments of a film, in hundredths of its longest movement. */
const MOMENTS = [0, 25, 50, 75, 100] as const;

/** What the page of a film keeps: whether its movements are held, and those that are. */
declare global {
  interface Window {
    /** The movements held, in the order they started; none while nothing is held. */
    heldMovements?: Animation[] | undefined;
    /** The properties whose transition started, which a slow frame may show ended already. */
    changedProperties?: Set<string> | undefined;
    /** Those of the film: the ones its act started, and not what comes later. */
    filmedMovements?: Animation[] | undefined;
    /** What each movement of a script goes through, while its place at a moment is a style. */
    filmedFrames?: WeakMap<Animation, ComputedKeyframe[]>;
  }
}

/** Makes every movement of `page` hold at its start once [`hold`] asks for it. */
export async function prepareFilm(page: Page): Promise<void> {
  await page.addInitScript(() => {
    const held = (movement: Animation): void => {
      if (movement.effect?.getComputedTiming().endTime === Infinity) {
        // The mark of waiting turns without an end: it stays at its start, and is no part of a film.
        if (window.heldMovements !== undefined) {
          movement.pause();
          movement.currentTime = 0;
        }
      } else if (
        window.filmedMovements !== undefined &&
        !window.filmedMovements.includes(movement)
      ) {
        // It came after the film began, and is no part of it.
        movement.finish();
      } else if (window.heldMovements !== undefined && !window.heldMovements.includes(movement)) {
        movement.pause();
        movement.currentTime = 0;
        window.heldMovements.push(movement);
      }
    };
    const animate = Element.prototype.animate;
    Element.prototype.animate = function (...given) {
      const movement = animate.apply(this, given);
      held(movement);
      return movement;
    };
    const started = (event: TransitionEvent): void => {
      window.changedProperties?.add(event.propertyName);
      if (event.target instanceof Element) {
        event.target.getAnimations({ subtree: true }).forEach(held);
      }
    };
    document.addEventListener("transitionrun", started, true);
  });
}

/** Every movement of the pages `page` opens from now on waits at its start, from the first frame. */
export async function holdFromTheStart(page: Page): Promise<void> {
  await page.addInitScript(() => {
    window.heldMovements = [];
  });
}

/** From now on every movement that starts on `page` waits at its start. */
export async function hold(page: Page): Promise<void> {
  await page.evaluate(() => {
    window.heldMovements = [];
    window.changedProperties = new Set();
    window.filmedMovements = undefined;
  });
}

/** Puts the movements held on `page` at `moment` hundredths of the longest of them. */
async function showMoment(page: Page, moment: number): Promise<void> {
  await page.evaluate(async (part) => {
    const movements = window.filmedMovements ?? [];
    const endOf = (movement: Animation): number =>
      Number(movement.effect?.getComputedTiming().endTime ?? 0);
    const longest = Math.max(0, ...movements.map(endOf));
    const now = (longest * part) / 100;
    const frames = (window.filmedFrames ??= new WeakMap());
    const moving = movements.filter((movement) => movement.playState !== "finished");
    for (const movement of moving) {
      const { effect } = movement;
      const kept = frames.get(movement);
      if (kept !== undefined && effect instanceof KeyframeEffect) {
        effect.setKeyframes(kept);
        for (const property of ["opacity", "transform", "scale", "display"]) {
          (effect.target as HTMLElement | null)?.style.removeProperty(property);
        }
      }
    }
    for (const movement of moving) {
      if (now >= endOf(movement)) {
        movement.finish();
      } else {
        movement.currentTime = now;
      }
    }
    // Where each one is is written as a style, so that it is drawn with the page and not as a layer
    // of its own, whose edges between two pixels change from run to run.
    const placed = moving.filter(
      (movement) =>
        now < endOf(movement) &&
        !(movement instanceof CSSTransition) &&
        // What already left the page is not drawn anywhere.
        movement.effect instanceof KeyframeEffect &&
        movement.effect.target?.checkVisibility() === true,
    );
    placed.forEach((movement) => {
      movement.commitStyles();
    });
    for (const movement of placed) {
      if (movement.effect instanceof KeyframeEffect) {
        frames.set(movement, movement.effect.getKeyframes());
        movement.effect.setKeyframes([]);
      }
    }
    // What a movement does when it ends is done before the image.
    await new Promise((next) => requestAnimationFrame(() => setTimeout(next, 0)));
  }, moment);
}

/** Lets every movement held on `page` end, and holds no more. */
export async function release(page: Page): Promise<void> {
  await page.evaluate(() => {
    const movements = window.heldMovements ?? [];
    window.heldMovements = undefined;
    window.filmedMovements = undefined;
    movements.forEach((movement) => {
      movement.finish();
    });
  });
}

/** Whether a movement of `moves`, or of something in it, is held on `page`. */
function isHeld(page: Page, moves: string): Promise<boolean> {
  return page.evaluate(
    (selector) =>
      (window.heldMovements ?? []).some(
        ({ effect }) =>
          effect instanceof KeyframeEffect && effect.target?.closest(selector) !== null,
      ),
    moves,
  );
}

/** How long nothing more starts once every movement of an act has, in milliseconds. */
const CALM = 5 * TOUCH_DURATION;

/** Waits until every movement the act started on `page` is held: they are those of the film. */
async function allStarted(page: Page): Promise<void> {
  await page.evaluate(async (time) => {
    let count = -1;
    while (count !== (window.heldMovements?.length ?? 0)) {
      count = window.heldMovements?.length ?? 0;
      await new Promise((next) => setTimeout(next, time));
    }
    // A movement of a stylesheet goes on as one of a script, whose place can be written as a style.
    const asScript = (movement: Animation): Animation => {
      const { effect } = movement;
      const moved = effect instanceof KeyframeEffect ? effect.target : null;
      if (
        !(movement instanceof CSSTransition) ||
        !(effect instanceof KeyframeEffect) ||
        !(moved instanceof HTMLElement) ||
        effect.pseudoElement !== null
      ) {
        return movement;
      }
      const frames = effect
        .getKeyframes()
        .map((frame) =>
          Object.fromEntries(Object.entries(frame).filter(([name]) => name !== "computedOffset")),
        );
      // What leaves the page is in it until its movement ends.
      const shown = frames.find(
        (frame) => frame["display"] !== undefined && frame["display"] !== "none",
      );
      if (shown !== undefined) {
        frames.forEach((frame) => (frame["display"] = shown["display"]));
      }
      const { duration, easing } = effect.getTiming();
      const script = moved.animate(frames, { duration, easing } as KeyframeAnimationOptions);
      script.pause();
      return script;
    };
    const transitions = (window.heldMovements ?? []).filter(
      (movement) => movement instanceof CSSTransition,
    );
    window.filmedMovements = [...(window.heldMovements ?? [])].map(asScript);
    for (const { effect } of transitions) {
      const moved = effect instanceof KeyframeEffect ? effect.target : null;
      if (moved instanceof HTMLElement && (effect as KeyframeEffect).pseudoElement === null) {
        moved.style.transition = "none";
      }
    }
  }, CALM);
}

/** Compares the five images of the film of the movement that `act` starts on `page`. */
export async function film(
  page: Page,
  { name, moves }: Pick<Movement, "name" | "moves">,
  act: () => Promise<void>,
): Promise<void> {
  if (!name.startsWith("tooltip")) {
    // The focus that comes back shows a tooltip after a while, which is another film.
    await adoptStyle(page, "[role='tooltip'] { visibility: hidden; }");
  }
  await hold(page);
  await act();
  await expect.poll(() => isHeld(page, moves), { message: name }).toBe(true);
  await allStarted(page);
  // Every image of the film is drawn, also after one that differs, so that one run gives them all.
  for (const moment of MOMENTS) {
    await showMoment(page, moment);
    await expect.soft(page).toHaveScreenshot(`${name}-${String(moment).padStart(3, "0")}.png`, {
      animations: "allow",
    });
  }
  await release(page);
}

/** The properties the movements of `page` change since it was held, each once, in order. */
export async function changedBy(page: Page): Promise<string[]> {
  return page.evaluate(() => {
    const names = (window.heldMovements ?? []).flatMap((movement) =>
      movement.effect instanceof KeyframeEffect
        ? movement.effect.getKeyframes().flatMap((frame) => Object.keys(frame))
        : [],
    );
    const timing = ["offset", "computedOffset", "easing", "composite"];
    return [...new Set([...names, ...(window.changedProperties ?? [])])]
      .filter((each) => !timing.includes(each))
      .toSorted();
  });
}

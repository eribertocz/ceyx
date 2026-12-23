// What the films of the movements share (UXQ-5.4): every movement of the page is held as soon as
// it starts, so that the test sets its clock, at its start, its 25, 50 and 75 % and its end, and
// one image is compared at each.
import type { Page } from "@playwright/test";

import { expect } from "../base_components/gallery";

/** The moments of a film, in hundredths of its longest movement. */
const MOMENTS = [0, 25, 50, 75, 100] as const;

/** What the page of a film keeps: whether its movements are held, and those that are. */
declare global {
  interface Window {
    /** The movements held, in the order they started; none while nothing is held. */
    heldMovements?: Animation[] | undefined;
  }
}

/** Makes every movement of `page` hold at its start once [`hold`] asks for it. */
export async function prepareFilm(page: Page): Promise<void> {
  await page.addInitScript(() => {
    const held = (movement: Animation): void => {
      if (window.heldMovements !== undefined && !window.heldMovements.includes(movement)) {
        movement.pause();
        movement.currentTime = 0;
        window.heldMovements.push(movement);
      }
    };
    // eslint-disable-next-line @typescript-eslint/unbound-method
    const animate = Element.prototype.animate;
    Element.prototype.animate = function (...given) {
      const movement = animate.apply(this, given);
      held(movement);
      return movement;
    };
    const started = (event: Event): void => {
      if (event.target instanceof Element) {
        event.target.getAnimations({ subtree: true }).forEach(held);
      }
    };
    document.addEventListener("transitionrun", started, true);
  });
}

/** From now on every movement that starts on `page` waits at its start. */
export async function hold(page: Page): Promise<void> {
  await page.evaluate(() => {
    window.heldMovements = [];
  });
}

/** Puts the movements held on `page` at `moment` hundredths of the longest of them. */
async function showMoment(page: Page, moment: number): Promise<void> {
  await page.evaluate(async (part) => {
    const movements = window.heldMovements ?? [];
    const endOf = (movement: Animation): number =>
      Number(movement.effect?.getComputedTiming().endTime ?? 0);
    const longest = Math.max(0, ...movements.map(endOf));
    const now = (longest * part) / 100;
    for (const movement of movements) {
      if (movement.playState === "finished") {
        continue;
      }
      if (now >= endOf(movement)) {
        movement.finish();
      } else {
        movement.currentTime = now;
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
    movements.forEach((movement) => {
      movement.finish();
    });
  });
}

/** Compares the five images of the film `name` of the movements that `act` starts on `page`. */
export async function film(page: Page, name: string, act: () => Promise<void>): Promise<void> {
  await hold(page);
  await act();
  await expect
    .poll(() => page.evaluate(() => window.heldMovements?.length ?? 0), { message: name })
    .toBeGreaterThan(0);
  for (const moment of MOMENTS) {
    await showMoment(page, moment);
    await expect(page).toHaveScreenshot(`${name}-${String(moment).padStart(3, "0")}.png`, {
      animations: "allow",
    });
  }
  await release(page);
}

/** The properties the movements held on `page` change, each once, in order. */
export async function changedBy(page: Page): Promise<string[]> {
  return page.evaluate(() => {
    const names = (window.heldMovements ?? []).flatMap((movement) =>
      movement.effect instanceof KeyframeEffect
        ? movement.effect.getKeyframes().flatMap((frame) => Object.keys(frame))
        : [],
    );
    const timing = ["offset", "computedOffset", "easing", "composite"];
    return [...new Set(names)].filter((each) => !timing.includes(each)).toSorted();
  });
}

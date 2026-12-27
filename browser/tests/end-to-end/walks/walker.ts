// The walker (UXQ-1): it opens a screen of the application in a real browser and, while a walk uses
// it, checks UXQ-1.2, UXQ-1.4, UXQ-1.5, UXQ-1.7 and UXQ-1.8, with no list of exceptions. What it
// finds, it says all together when the walk ends, each with the state of the screen it was in.
import { type Locator, type Page, type TestInfo } from "@playwright/test";
import { writeFileSync } from "node:fs";

import { catalogOf, formatText, type TextKey } from "../../../src/texts";
import { pseudoCatalog } from "../../../src/texts/pseudo";
import { expect, settled, test as base, type TextOf } from "../base_components/gallery";
import { ACTS, actsOf, type Act, type WalkedScreen } from "./acts";
import { misplaced, primaryButtons, readControls, unknownValues } from "./measures";
import { record, type Recorded } from "./recorder";
import type { Refusal, SlowServer } from "./server";

export { expect } from "../base_components/gallery";

/** The languages a walk is done in: those of the interface and the pseudo-language (TST-2.3). */
export type WalkLanguage = "en" | "es" | "pseudo";

/** What a project gives a walk. */
export interface WalkOptions {
  /** The language of the screen. */
  readonly language: WalkLanguage;
  /** The widths, in CSS px, each state of the screen is measured at (UXQ-1.5). */
  readonly widths: readonly number[];
}

/** The address of the application of the walks on the server of the test page. */
const APPLICATION = "/walks/application.html";

/** The height of the window of a walk. */
const HEIGHT = 900;

/** The width of the window of a walk between two measures: a computer. */
const COMPUTER = 1440;

/** The other width whose acts are committed: a phone. */
const PHONE = 390;

/** How the application is opened. */
export interface Opening {
  /** The address of the screen. */
  readonly at: string;
  /** The company it reads, one of the scenes. */
  readonly scene?: string;
  /** The person: an administrator when absent. */
  readonly person?: "reader";
  /** How many identity providers the installation has. */
  readonly issuers?: number;
  /** How long each answer of the server takes, in milliseconds. */
  readonly delay?: number;
  /** What else is so: nobody is signed in, the mode of development, a read-only server. */
  readonly is?: readonly ("signed-out" | "development" | "read-only")[];
  /** The width of the window. */
  readonly width?: number;
}

/** The page of a walk, with what `application.ts` puts in it. */
type Walked = typeof globalThis & { server: SlowServer; recorded?: Recorded };

/** The texts of the catalog in `language`. */
function textsIn(language: WalkLanguage): TextOf {
  const catalog = language === "pseudo" ? pseudoCatalog() : catalogOf(language);
  return (key: TextKey, arguments_ = {}) => {
    const outcome = formatText(catalog, key, arguments_);
    if (!outcome.ok) {
      throw new Error(`the text ${key} does not format: ${outcome.problem}`);
    }
    return outcome.text;
  };
}

/** What tells `act` from the others. */
function keyOf({ icon, text }: Act): string {
  return `${icon} ${text}`;
}

/** A screen open in a browser, and what its walk found so far. */
export class Walker {
  readonly page: Page;
  readonly #options: WalkOptions;
  readonly #t: TextOf;
  readonly #found: string[] = [];
  readonly #acts = new Map<string, Act>();
  /** The acts read at the other widths, which are of the list of some screen. */
  readonly #others = new Map<string, Act>();

  /** The walker of `page`, with `options`. */
  constructor(page: Page, options: WalkOptions) {
    this.page = page;
    this.#options = options;
    this.#t = textsIn(options.language);
    page.on("pageerror", (error) => this.#found.push(`the page failed: ${error.message}`));
  }

  /** Opens the application, once its heading is drawn. */
  async open(opening: Opening): Promise<void> {
    await this.#collect();
    const { at, scene, person, issuers, delay, is = [], width = COMPUTER } = opening;
    const asked = new URLSearchParams({ at, language: this.#options.language });
    for (const [name, value] of Object.entries({ scene, person, issuers, delay })) {
      if (value !== undefined) {
        asked.set(name, String(value));
      }
    }
    is.forEach((name) => asked.set(name, ""));
    await this.page.setViewportSize({ width, height: HEIGHT });
    await this.page.goto(`${APPLICATION}?${asked.toString()}`);
    await expect(this.page.getByRole("heading", { level: 1 })).toBeVisible();
  }

  /** Waits until nothing the screen reads is awaited and nothing moves. */
  async rest(): Promise<void> {
    await this.page.evaluate(async () => {
      const drawn = () => new Promise((resolve) => requestAnimationFrame(resolve));
      // An answer may ask for more, so that nothing is awaited in two drawings that follow.
      for (let still = 0; still < 2; still += 1) {
        await drawn();
        if ((globalThis as Walked).server.awaited > 0) {
          still = -1;
        }
      }
    });
    await expect(this.page.locator("[aria-busy='true']")).toHaveCount(0);
    await this.page.evaluate(() => document.fonts.ready);
    await settled(this.page);
  }

  /** Measures the screen as it stands, the state `state`, at each width of the walk. */
  async look(state: string): Promise<void> {
    const { width } = this.page.viewportSize() ?? { width: COMPUTER };
    for (const wide of this.#options.widths) {
      await this.#resize(wide);
      await this.#measure(state, wide);
    }
    await this.#resize(width);
  }

  /** Measures the screen as it is drawn, in a window `width` wide. */
  async #measure(state: string, width: number): Promise<void> {
    await settled(this.page);
    const found = (each: string): void =>
      void this.#found.push(`${state}: ${String(width)} px: ${each}`);
    (await this.page.evaluate(unknownValues)).forEach((each) => found(`UXQ-1.7: ${each}`));
    (await this.page.evaluate(misplaced)).forEach((each) => found(`UXQ-1.5: ${each}`));
    const primary = await this.page.evaluate(primaryButtons);
    if (primary > 1) {
      found(`UXQ-1.8: ${String(primary)} Primary Buttons`);
    }
    for (const control of await this.page.evaluate(readControls)) {
      for (const act of actsOf(control)) {
        const acts = width === PHONE || width === COMPUTER ? this.#acts : this.#others;
        acts.set(keyOf(act), act);
      }
    }
  }

  /** Makes the window `width` wide, and waits until the screen is drawn for it. */
  async #resize(width: number): Promise<void> {
    await this.page.setViewportSize({ width, height: HEIGHT });
    await this.page.evaluate(async (wide) => {
      const drawn = () => new Promise((resolve) => requestAnimationFrame(resolve));
      while (innerWidth !== wide) {
        await drawn();
      }
      await drawn();
      await drawn();
    }, width);
    await settled(this.page);
  }

  /** Measures the screen as it stands at the width of the window, for what only one width has. */
  async lookHere(state: string): Promise<void> {
    const { width } = this.page.viewportSize() ?? { width: COMPUTER };
    await this.#measure(state, width);
  }

  /**
   * Does `act` while every request of `method` fails, expects the Error state in the place of what
   * was asked, and what was asked after one press on "Retry" (UXQ-1.6).
   */
  async failsThenRetries(act: () => Promise<void>, method = "GET"): Promise<void> {
    await this.rest();
    await this.refuse(method, "lost", Infinity);
    await act();
    const failed = this.page.locator("[data-state='error']").first();
    await expect(failed).toBeVisible();
    await this.look("failed");
    await this.refuse(method, "lost", 0);
    const errors = this.page.locator("[data-state='error']");
    for (let left = await errors.count(); left > 0; left -= 1) {
      await errors
        .first()
        .getByRole("button", { name: this.#t("common.retry") })
        .click();
      await expect(errors).toHaveCount(left - 1);
    }
    await this.rest();
    await this.look("after Retry");
  }

  /** The browser says that the connection is lost. */
  async loseConnection(): Promise<void> {
    await this.page.evaluate(() => dispatchEvent(new Event("offline")));
  }

  /** The browser says that the connection is back. */
  async findConnection(): Promise<void> {
    await this.page.evaluate(() => dispatchEvent(new Event("online")));
  }

  /** The server says from now on that a request of `method` is refused `how`, `times` times. */
  async refuse(method: string, how: Refusal, times = 1): Promise<void> {
    await this.page.evaluate(
      ([asked, way, most]) => {
        (globalThis as Walked).server.refuse(asked, way, most);
      },
      [method, how, times] as const,
    );
  }

  /** The server holds every answer to a request of `method` until [`release`]. */
  async hold(method: string): Promise<void> {
    await this.page.evaluate((asked) => {
      (globalThis as Walked).server.hold(asked);
    }, method);
  }

  /** The server gives the answers it held. */
  async release(): Promise<void> {
    await this.page.evaluate(() => {
      (globalThis as Walked).server.release();
    });
  }

  /** How many requests of `method` the server received so far. */
  received(method: string): Promise<number> {
    return this.page.evaluate(
      (asked) =>
        (globalThis as Walked).server.received.filter((each) => each.method === asked).length,
      method,
    );
  }

  /** The addresses the application left to. */
  left(): Promise<string[]> {
    return this.page.evaluate(() => (globalThis as Walked).server.left);
  }

  /**
   * Presses `control` twice, 50 ms apart, while the server holds its answers, and expects one
   * request of `method` (UXQ-1.6).
   */
  async pressTwice(control: Locator, method: string): Promise<void> {
    const before = await this.received(method);
    await this.hold(method);
    await control.dblclick({ delay: 25 });
    await expect.poll(() => this.received(method)).toBe(before + 1);
    await this.release();
    await this.rest();
    expect(await this.received(method)).toBe(before + 1);
  }

  /**
   * Every control of the screen can be used where the keyboard brings it, forward and backward: no
   * bar, notice or line is over the one with the focus (UXQ-1.5).
   */
  async reachEveryControl(state: string): Promise<void> {
    const covered = await this.page.evaluate(async () => {
      const stops = [
        ...document.querySelectorAll<HTMLElement>("main :is(button, a[href], input, [tabindex])"),
      ].filter((stop) => stop.tabIndex >= 0 && stop.checkVisibility());
      const drawn = () => new Promise((resolve) => requestAnimationFrame(resolve));
      const isCovered = (stop: HTMLElement): boolean => {
        const { left, top, width, height } = stop.getBoundingClientRect();
        const seen = document.elementFromPoint(left + width / 2, top + height / 2);
        const over = seen?.closest("header, nav, [data-component='notice']");
        return seen === null || (over !== null && over !== undefined && !over.contains(stop));
      };
      const found = new Set<string>();
      for (const stop of [...stops, ...stops.toReversed()]) {
        stop.focus();
        // WebKit scrolls to what has the focus as it draws, and not at once.
        for (let drawings = 0; drawings < 30 && isCovered(stop); drawings += 1) {
          await drawn();
        }
        if (isCovered(stop)) {
          found.add(`${stop.localName} "${(stop.textContent ?? "").trim().slice(0, 40)}"`);
        }
      }
      return [...found];
    });
    covered.forEach((each) =>
      this.#found.push(`${state}: UXQ-1.5: covered with the focus: ${each}`),
    );
  }

  /** Expects that the walk of `screen` found nothing, and the acts committed for it (UXQ-1.7). */
  async finish(screen: WalkedScreen | undefined, testInfo: TestInfo): Promise<void> {
    await this.#collect();
    expect(this.#found.join("\n")).toBe("");
    const read = [...this.#acts.values()].sort(
      (one, other) => one.text.localeCompare(other.text, "en") || (one.icon < other.icon ? -1 : 1),
    );
    if (screen !== undefined && this.#options.language === "en") {
      writeFileSync(testInfo.outputPath("acts.json"), JSON.stringify(read, undefined, 2));
      expect(read).toEqual(ACTS[screen]);
      const listed = new Set(Object.values(ACTS).flatMap((acts) => acts.map(keyOf)));
      expect([...this.#others.values()].filter((act) => !listed.has(keyOf(act)))).toEqual([]);
    }
  }

  /** `error`, which stopped the walk, with what the walk had found. */
  stoppedBy(error: unknown): Error {
    const found = this.#found.join("\n");
    return new Error(`the walk stopped, after finding:\n${found}`, { cause: error });
  }

  /** Keeps what the recorder of the page found since it was opened. */
  async #collect(): Promise<void> {
    const recorded = await this.page.evaluate(() => (globalThis as Walked).recorded);
    recorded?.jumps.forEach((each) => this.#found.push(`UXQ-1.2: ${each}`));
    recorded?.movements.forEach((each) => this.#found.push(`UXQ-1.4: ${each}`));
  }
}

/** The tests of the walks. */
export const test = base.extend<WalkOptions & { walker: Walker }>({
  language: ["en", { option: true }],
  widths: [[390, 1440], { option: true }],
  t: async ({ language }, use) => {
    await use(textsIn(language));
  },
  walker: async ({ page, language, widths }, use, testInfo) => {
    await page.addInitScript(record);
    const walker = new Walker(page, { language, widths });
    await use(walker);
    if (testInfo.status === testInfo.expectedStatus && !testInfo.title.startsWith("uxq_1_1")) {
      await walker.finish(undefined, testInfo);
    }
  },
});

/** The walk of `screen` (UXQ-1.1): `use` opens it, uses what it has and leaves it. */
export function walk(
  screen: WalkedScreen,
  use: (given: { walker: Walker; page: Page; t: TextOf }) => Promise<void>,
): void {
  test(`uxq_1_1_the_walk_of_${screen}`, async ({ walker, page, t }, testInfo) => {
    await use({ walker, page, t }).catch((error: unknown) => {
      throw walker.stoppedBy(error);
    });
    await walker.finish(screen, testInfo);
  });
}

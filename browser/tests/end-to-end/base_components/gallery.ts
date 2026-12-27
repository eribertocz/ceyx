// What the tests of the base components share: opening a fixture of the test page in a density,
// and the texts of the catalog in the language of the project (`t`), so that each test reads the
// names a person reads in English and in Spanish.
import { test as base, expect, type Page } from "@playwright/test";

import { catalogOf, formatText, type MessageArguments, type TextKey } from "../../../src/texts";

/** The fixtures of the test page that these tests open. */
export type Fixture = "covered" | "gallery" | "gallery-0-3-0" | "layers" | "removal";

/** The text of `key` with `arguments_`, in the language of the project. */
export type TextOf = (key: TextKey, arguments_?: MessageArguments) => string;

/** The tests of the base components, given `t`, the texts of the language of the project. */
export const test = base.extend<{ t: TextOf }>({
  t: async ({ locale }, use) => {
    const catalog = catalogOf(locale?.startsWith("es") === true ? "es" : "en");
    await use((key, arguments_ = {}) => {
      const outcome = formatText(catalog, key, arguments_);
      if (!outcome.ok) {
        throw new Error(`the text ${key} does not format: ${outcome.problem}`);
      }
      return outcome.text;
    });
  },
});

export { expect };

/**
 * Adds the style `css` to the document of `page`, as a sheet its policy lets it adopt (UXQ-5.6), and
 * gives what takes it away.
 */
export async function adoptStyle(page: Page, css: string): Promise<() => Promise<void>> {
  const adopted = await page.evaluateHandle((text) => {
    const sheet = new CSSStyleSheet();
    sheet.replaceSync(text);
    document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];
    return sheet;
  }, css);
  return () =>
    adopted.evaluate((sheet) => {
      document.adoptedStyleSheets = document.adoptedStyleSheets.filter((each) => each !== sheet);
    });
}

/** Open the fixture `fixture` in `density`, once it is drawn. */
export async function openFixture(
  page: Page,
  fixture: Fixture,
  density: "comfortable" | "compact" = "comfortable",
): Promise<void> {
  await page.goto(`/?fixture=${fixture}&density=${density}`);
  await expect(page.locator("main")).toBeVisible();
}

/** The output `name` of the fixture. */
export function output(page: Page, name: string) {
  return page.getByTestId(name);
}

/**
 * Waits until nothing on `page` is in the middle of a movement but the marks of waiting. A control
 * that was pressed is waited for too: it moves back once its `data-pressed` leaves; and so is a list
 * that comes in once its rows in sight are drawn (`data-drawing`). What was just
 * drawn starts to move with the frame that draws it, and WebKit tells of it one frame later, so two
 * frames go by before each look.
 */
export async function settled(page: Page): Promise<void> {
  await page.evaluate(async () => {
    const isMoving = (movement: Animation): boolean =>
      movement.playState !== "finished" &&
      movement.effect?.getComputedTiming().endTime !== Infinity;
    for (;;) {
      await new Promise(requestAnimationFrame);
      await new Promise(requestAnimationFrame);
      const moving = document.getAnimations().filter(isMoving);
      if (
        moving.length === 0 &&
        document.querySelector("[data-pressed], [data-drawing]") === null
      ) {
        return;
      }
      await Promise.allSettled(moving.map((movement) => movement.finished));
    }
  });
}

/** How long a page is left as it is before it is measured, in milliseconds. */
const QUIET = 100;

/** Waits until nothing is added to `page` or taken out of it, such as the pinned items read. */
export async function quiet(page: Page, time = QUIET): Promise<void> {
  await page.evaluate(
    (calm) =>
      new Promise<void>((resolve) => {
        const end = () => {
          observer.disconnect();
          resolve();
        };
        let waiting = setTimeout(end, calm);
        const observer = new MutationObserver(() => {
          clearTimeout(waiting);
          waiting = setTimeout(end, calm);
        });
        observer.observe(document.body, { childList: true, subtree: true });
      }),
    time,
  );
}

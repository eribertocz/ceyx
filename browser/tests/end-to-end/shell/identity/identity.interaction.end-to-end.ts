// The identity of Ceyx in a real browser, on the application as it is released (IDY-1 to IDY-3): the
// drawing of the mark on each surface, in every appearance of the matrix; a brand that leaves it as
// it is; the movement of the logo that says "wait"; and that wait, measured.
import { readFileSync } from "node:fs";

import { expect, test, type Page } from "@playwright/test";

import { expectedTokens } from "../../../design_layer/tokens/specification";
import { serveApplication, type Served } from "../built";

/** The files the maintainer gave (IDY-1.2). */
const GIVEN = new URL("../../../../../spec/interface/reference/logo/", import.meta.url);

/** The scale the server derives from the brand `#0e7490` (DSG-2.5, test case 7). */
const TEAL = "#eaf2f5 #d2e3ea #aacbd8 #78aec2 #4592ac #0a738f #08566c #094354 #0a3441".split(" ");

/** The appearance of the page: one ink, or the theme. */
function appearanceOf(page: Page): Promise<"ink" | "light" | "dark"> {
  return page.evaluate(() => {
    const isInk =
      matchMedia("(forced-colors: active)").matches ||
      matchMedia("(prefers-contrast: more)").matches;
    const isDark = matchMedia("(prefers-color-scheme: dark)").matches;
    return isInk ? "ink" : isDark ? "dark" : "light";
  });
}

/** The name of the file of the mark at `selector`, without its hash, and how it is painted. */
function drawingOf(page: Page, selector: string): Promise<{ file: string; way: string }> {
  return page.locator(selector).evaluate((mark) => {
    const style = getComputedStyle(mark);
    const way = style.maskImage === "none" ? "drawn" : "ink";
    const drawing = way === "ink" ? style.maskImage : style.backgroundImage;
    const file = /\/(?<name>[\w-]+)-[\w-]{8}\.svg"/u.exec(drawing)?.groups?.["name"] ?? drawing;
    return { file, way };
  });
}

/** Whether the page is drawn in forced colors, whose actions are the links of the system. */
function isForced(page: Page): Promise<boolean> {
  return page.evaluate(() => matchMedia("(forced-colors: active)").matches);
}

/** Opens the application at `width` px, as `served`, at `address`. */
async function open(page: Page, width: number, served: Served = {}, address = "/"): Promise<void> {
  await page.setViewportSize({ width, height: 900 });
  await serveApplication(page, served);
  await page.goto(address);
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
}

/** What the Sign-in screen says as it leaves, in the two languages (IDY-3.4). */
const LEAVING = /^(?:Going to the sign-in page|Abriendo la página de inicio de sesión)$/u;

/** An installation without a name, whose bars show the mark of Ceyx. */
const NAMELESS: Served = { installation: { name: undefined } };

test.describe("the drawing follows the surface (IDY-1.4)", () => {
  for (const [name, width, address, served, size, deep] of [
    ["the_bar_at_the_side", 1440, "/", NAMELESS, "-small", true],
    ["the_bar_contracted", 834, "/", NAMELESS, "-small", true],
    ["the_top_bar_of_a_phone", 390, "/", NAMELESS, "-small", false],
    ["the_hero_of_sign_in", 1440, "/", { ...NAMELESS, isSignedOut: true }, "", true],
    ["the_band_of_sign_in", 390, "/", { ...NAMELESS, isSignedOut: true }, "", true],
  ] as const) {
    test(`idy_1_4_idy_1_2_the_test_case_3_on_${name}`, async ({ page }) => {
      await open(page, width, served, address);
      const appearance = await appearanceOf(page);
      const isDark = deep || appearance === "dark";
      expect(await drawingOf(page, ".ceyx-mark")).toEqual(
        appearance === "ink"
          ? { file: `ceyx-mark-ink${size}`, way: "ink" }
          : { file: `ceyx-mark${size}${isDark ? "-dark" : ""}`, way: "drawn" },
      );
    });
  }

  test("idy_1_2_printed_the_mark_is_in_one_ink", async ({ page }) => {
    await open(page, 1440, NAMELESS);
    await page.emulateMedia({ media: "print" });
    expect(await drawingOf(page, ".ceyx-mark")).toEqual({
      file: "ceyx-mark-ink-small",
      way: "ink",
    });
  });
});

test("idy_1_3_idy_2_4_the_test_case_5_a_brand_changes_the_interface_and_not_the_logo", async ({
  page,
}) => {
  await open(page, 1440, NAMELESS);
  const before = await drawingOf(page, ".ceyx-mark");
  await page.unrouteAll({ behavior: "ignoreErrors" });
  await open(page, 1440, { installation: { name: undefined, scale: TEAL } });
  expect(await drawingOf(page, ".ceyx-mark")).toEqual(before);
  const [action, theme] = await page.evaluate(() => [
    getComputedStyle(document.documentElement).getPropertyValue("--color-action").trim(),
    document.documentElement.dataset["theme"] ?? "",
  ]);
  const steps: Readonly<Record<string, number>> = { light: 6, dark: 4, "high-contrast-light": 8 };
  expect(action).toBe((await isForced(page)) ? "LinkText" : TEAL[(steps[theme] ?? 0) - 1]);
});

test("idy_2_1_idy_2_2_idy_2_3_the_colors_of_the_page_are_those_of_the_tokens", async ({ page }) => {
  await open(page, 1440, NAMELESS);
  const [theme, action, first] = await page.evaluate(() => {
    const style = getComputedStyle(document.documentElement);
    return [
      document.documentElement.dataset["theme"] ?? "",
      style.getPropertyValue("--color-action").trim(),
      style.getPropertyValue("--color-chart-ceyx-1").trim(),
    ];
  });
  const named = expectedTokens();
  const hex = named.get(`${theme}.color.action`)?.value;
  expect(action).toBe((await isForced(page)) ? "LinkText" : hex);
  expect(first).toBe(named.get(`${theme}.color.chart.ceyx.1`)?.value);
});

test("idy_3_1_the_test_case_7_each_reflection_is_as_high_as_its_bar_in_five_images", async ({
  page,
}) => {
  for (const file of ["ceyx-mark-moving.svg", "ceyx-mark-moving-dark.svg"]) {
    await page.setContent(readFileSync(new URL(file, GIVEN), "utf8"));
    const images = await page.evaluate(() => {
      const movements = document.getAnimations();
      movements.forEach((movement) => movement.pause());
      const moved = new Set(
        movements.flatMap((movement) =>
          movement.effect instanceof KeyframeEffect
            ? movement.effect.getKeyframes().flatMap((frame) => Object.keys(frame))
            : [],
        ),
      );
      const shift = (name: string): number =>
        new DOMMatrix(
          getComputedStyle(document.querySelector(`.ceyx-${name}`) as Element).transform,
        ).m42;
      return {
        count: movements.length,
        moved: [...moved].filter((name) => !/offset|easing|composite/iu.test(name)),
        shifts: [0, 540, 1080, 1656, 2700].map((time) => {
          movements.forEach((movement) => (movement.currentTime = time));
          return [0, 1, 2].map((bar) => [shift(`u${String(bar)}`), shift(`d${String(bar)}`)]);
        }),
      };
    });
    expect(images.count).toBe(6);
    expect(images.moved).toEqual(["transform"]);
    for (const bars of images.shifts) {
      for (const [bar = 0, reflection = 0] of bars) {
        expect(Math.abs(bar + reflection)).toBeLessThan(0.01);
      }
    }
    expect(images.shifts[0]).toEqual([
      [48, -48],
      [72, -72],
      [96, -96],
    ]);
    expect(images.shifts[4]?.flat().every((shift) => shift === 0)).toBe(true);
  }
});

/** How far a time measured in a busy machine may be past the one that was set, in milliseconds. */
const LATE = 250;

/** How long the logo takes to leave, `duration.open`, in milliseconds. */
const LEAVES_IN = 200;

/** What was measured of a wait, in milliseconds from the moment `GET /installation` was asked. */
interface Measured {
  readonly shown: number | undefined;
  readonly gone: number | undefined;
  readonly drawn: number | undefined;
  /** When a logo that stays its 500 ms, and leaves in its 200 once the screen is drawn, is gone here. */
  readonly due: number | undefined;
  readonly shift: number;
  readonly longest: number;
}

/** Has `page` measure its wait from its first script, so that nothing of it is missed. */
async function measureWait(page: Page): Promise<() => Promise<Measured>> {
  await page.addInitScript((leavesIn) => {
    const measured = { shift: 0, longest: 0, shown: 0, gone: 0, drawn: 0, due: 0 };
    Object.assign(globalThis, { measured });
    const observe = (type: string, heard: (entry: PerformanceEntry) => void): void => {
      new PerformanceObserver((list) => list.getEntries().forEach(heard)).observe({
        type,
        buffered: true,
      });
    };
    observe("layout-shift", (entry) => {
      // What moves in the 500 ms after a press is what was asked for (UXQ-1.2).
      const { value, hadRecentInput } = entry as PerformanceEntry & {
        value: number;
        hadRecentInput: boolean;
      };
      measured.shift += hadRecentInput ? 0 : value;
    });
    // The same timer and the same animation as the logo, so that a busy page is late for both.
    let stayed: Promise<void> | undefined;
    const follow = async (): Promise<void> => {
      await stayed;
      const leaving = new Animation(new KeyframeEffect(document.documentElement, null, leavesIn));
      leaving.addEventListener("finish", () => (measured.due = performance.now()));
      leaving.play();
    };
    const look = (): void => {
      const now = performance.now();
      const isShown = document.querySelector('[data-part="wait"]') !== null;
      if (isShown) {
        stayed ??= new Promise((resolve) => {
          setTimeout(resolve, 500);
        });
      }
      if (measured.drawn === 0 && stayed !== undefined && document.querySelector("h1") !== null) {
        void follow();
      }
      measured.shown ||= isShown ? now : 0;
      measured.gone ||= measured.shown > 0 && !isShown ? now : 0;
      measured.drawn ||= document.querySelector("h1") === null ? 0 : now;
    };
    new MutationObserver(look).observe(document, { childList: true, subtree: true });
    observe("longtask", (entry) => {
      // The scripts of the application are read before the wait begins.
      const isInWait = measured.shown > 0 && entry.startTime > measured.shown;
      if (isInWait && measured.drawn === 0) {
        measured.longest = Math.max(measured.longest, entry.duration);
      }
    });
  }, LEAVES_IN);
  return () =>
    page.evaluate(() => {
      const { measured } = globalThis as unknown as { measured: Record<string, number> };
      const asked = performance
        .getEntriesByType("resource")
        .find((entry) => entry.name.endsWith("/installation"));
      const since = (at = 0): number | undefined =>
        at === 0 ? undefined : at - (asked?.startTime ?? 0);
      return {
        shown: since(measured["shown"]),
        gone: since(measured["gone"]),
        drawn: since(measured["drawn"]),
        due: since(measured["due"]),
        shift: measured["shift"] ?? 0,
        longest: measured["longest"] ?? 0,
      };
    });
}

/** What the page knew as it gave a press. */
interface Press {
  /** Whether the logo that says "wait" was over the word. */
  readonly isCovered: boolean;
  /** Whether the place of the word is of the word, and not of what is over it. */
  readonly isOfTheWord: boolean;
}

/**
 * Has `page` press `word` once, in its place in the window, in the moment in which it is drawn. The press
 * is given in the page, to whatever takes a press there: from outside, a wait of 500 ms may have ended
 * before the press comes.
 */
async function pressAsDrawn(page: Page, word: string): Promise<() => Promise<Press | undefined>> {
  await page.addInitScript((text) => {
    const press = (): void => {
      const texts = document.createTreeWalker(document, NodeFilter.SHOW_TEXT);
      while (texts.nextNode()) {
        const element = texts.currentNode.parentElement;
        if (texts.currentNode.textContent?.trim() === text && element !== null) {
          drawn.disconnect();
          element.scrollIntoView({ block: "center" });
          const { left, top, width, height } = element.getBoundingClientRect();
          const [x, y] = [left + width / 2, top + height / 2];
          const wait = document.querySelector('[data-part="wait"]')?.getBoundingClientRect();
          const pressed = document.elementFromPoint(x, y);
          const isCovered =
            wait !== undefined &&
            x >= wait.left &&
            x <= wait.right &&
            y >= wait.top &&
            y <= wait.bottom;
          const isOfTheWord = pressed !== null && pressed.contains(element);
          Object.assign(globalThis, { press: { isCovered, isOfTheWord } });
          if (pressed instanceof HTMLElement) {
            pressed.click();
          }
          return;
        }
      }
    };
    const drawn = new MutationObserver(press);
    drawn.observe(document, { childList: true, subtree: true, characterData: true });
  }, word);
  return () => page.evaluate(() => (globalThis as unknown as { press?: Press }).press);
}

test.describe("the wait, measured (IDY-3.3)", () => {
  test("idy_3_3_the_test_case_6_at_once_it_is_never_shown", async ({ page }) => {
    const measured = await measureWait(page);
    await open(page, 1440, { isSignedOut: true });
    await page.waitForTimeout(700);
    const { shown, drawn, shift } = await measured();
    // Whatever the machine took: it is there only when the screen was not, 400 ms after.
    expect(shown === undefined).toBe((drawn ?? 0) < 400);
    expect(shift).toBe(0);
  });

  test("idy_3_3_the_test_case_6_after_450_ms_it_stays_500_ms_and_no_press_is_lost", async ({
    page,
  }) => {
    const measured = await measureWait(page);
    const press = await pressAsDrawn(page, "Español");
    await page.setViewportSize({ width: 390, height: 640 });
    await serveApplication(page, { isSignedOut: true });
    // After 450 ms, and never before the logo that a busy machine shows late.
    const logo = page.locator('[data-part="wait"]');
    await page.route("**/installation", async (route) => {
      await Promise.all([page.waitForTimeout(450), logo.waitFor()]);
      await route.fallback();
    });
    await page.goto("/");
    // Pressed under the logo, as it is drawn: a wait that took the press would leave it in English.
    await expect(page.getByRole("button", { name: "Iniciar sesión" })).toBeVisible();
    expect(await press()).toEqual({ isCovered: true, isOfTheWord: true });
    await expect(logo).toHaveCount(0);
    await expect.poll(async () => (await measured()).due).toBeDefined();
    const { shown = 0, gone = 0, drawn = 0, due = 0, shift, longest } = await measured();
    expect(shown).toBeGreaterThanOrEqual(400);
    expect(drawn).toBeGreaterThanOrEqual(450);
    expect(gone - shown).toBeGreaterThanOrEqual(500);
    // It leaves as soon as it stayed its time and the screen is there, whichever comes last.
    expect(due).toBeGreaterThanOrEqual(Math.max(shown + 500, drawn) + LEAVES_IN - 1);
    expect(gone - due).toBeLessThan(LATE);
    expect(shift).toBe(0);
    expect(longest).toBeLessThanOrEqual(50);
  });

  test("idy_3_3_the_test_case_6_after_2_s_it_is_shown_until_the_answer", async ({ page }) => {
    const measured = await measureWait(page);
    await open(page, 1440, { isSignedOut: true, opensIn: 2000 });
    await expect(page.locator('[data-part="wait"]')).toHaveCount(0);
    const { shown = 0, gone = 0, drawn = 0, shift, longest } = await measured();
    expect(shown).toBeGreaterThanOrEqual(400);
    expect(shown).toBeLessThan(400 + LATE);
    expect(drawn).toBeGreaterThanOrEqual(2000);
    expect(gone - drawn).toBeLessThan(LEAVES_IN + LATE);
    expect(shift).toBe(0);
    expect(longest).toBeLessThanOrEqual(50);
  });
});

test.describe("nowhere else (IDY-3.2)", () => {
  test("idy_3_2_the_test_case_8_a_list_that_loads_keeps_its_skeletons_and_has_no_logo", async ({
    page,
  }) => {
    await serveApplication(page);
    // The person is known and the application open: only what the screen reads does not come.
    await page.route("**/api/v1/folders**", () => undefined);
    await page.goto("/folders");
    await expect(page.locator(".ceyx-skeleton").first()).toBeVisible();
    await page.waitForTimeout(600);
    expect(await page.locator(".ceyx-skeleton").count()).toBeGreaterThan(0);
    await expect(page.locator('[data-file="moving"]')).toHaveCount(0);
  });

  for (const [width, size] of [
    [1440, 56],
    [390, 40],
  ] as const) {
    test(`idy_3_2_idy_3_4_the_test_case_8_the_mark_of_the_hero_moves_in_its_place_at_${width}_px`, async ({
      page,
    }) => {
      await open(page, width, { isSignedOut: true });
      // An answer without a document: the browser stays where it is, as while it leaves.
      await page.route("**/signin?**", (route) => route.fulfill({ status: 204 }));
      const mark = page.locator('[data-part="hero"] .ceyx-mark');
      const place = await mark.boundingBox();
      expect([place?.width, place?.height]).toEqual([size, size]);
      const button = page.getByRole("main").getByRole("button");
      await button.click();
      await expect(button.locator(".ceyx-turning")).toHaveCount(1);
      await expect(mark).toHaveAttribute("data-file", "moving");
      expect(await drawingOf(page, '[data-part="hero"] .ceyx-mark')).toEqual(
        (await appearanceOf(page)) === "ink"
          ? { file: "ceyx-mark-ink", way: "ink" }
          : { file: "ceyx-mark-moving-dark", way: "drawn" },
      );
      expect(await mark.boundingBox()).toEqual(place);
      await expect(page.locator(".ceyx-mark")).toHaveCount(1);
      await expect(page.locator('[data-part="wait"]')).toHaveCount(0);
      await expect(page.getByText(LEAVING)).toHaveCount(1);
    });
  }

  test("idy_3_4_the_test_case_9_with_reduced_motion_the_mark_of_the_hero_is_still", async ({
    page,
  }) => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    await open(page, 1440, { isSignedOut: true });
    await page.route("**/signin?**", (route) => route.fulfill({ status: 204 }));
    await page.getByRole("main").getByRole("button").click();
    await expect(page.getByText(LEAVING)).toHaveCount(1);
    expect((await drawingOf(page, ".ceyx-mark")).file).not.toContain("moving");
  });
});

test.describe("the wait for everyone (IDY-3.4)", () => {
  /** Opens a page whose server never answers, and waits for the logo. */
  async function waitOn(page: Page): Promise<void> {
    await serveApplication(page, { opensIn: 60_000 });
    await page.goto("/");
    await expect(page.locator('[data-part="wait"]')).toBeVisible();
  }

  test("idy_3_4_the_test_case_9_it_moves_and_in_one_ink_it_is_still", async ({ page }) => {
    await waitOn(page);
    const appearance = await appearanceOf(page);
    expect(await drawingOf(page, ".ceyx-mark")).toEqual(
      {
        ink: { file: "ceyx-mark-ink", way: "ink" },
        light: { file: "ceyx-mark-moving", way: "drawn" },
        dark: { file: "ceyx-mark-moving-dark", way: "drawn" },
      }[appearance],
    );
  });

  test("idy_3_4_the_test_case_9_with_reduced_motion_it_is_still", async ({ page }) => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    await waitOn(page);
    const { file } = await drawingOf(page, ".ceyx-mark");
    expect(file).not.toContain("moving");
  });

  test("idy_3_4_the_test_case_9_a_screen_reader_hears_the_text_once_and_not_the_mark", async ({
    page,
  }) => {
    await waitOn(page);
    const text = page.getByRole("status");
    await expect(text).toHaveText(/^(?:Opening|Abriendo) Ceyx$/u);
    await expect(text).toHaveCount(1);
    await expect(page.getByRole("img")).toHaveCount(0);
  });

  test("idy_3_2_the_logo_is_in_the_middle_of_the_window", async ({ page }) => {
    await waitOn(page);
    const box = await page.locator(".ceyx-mark").boundingBox();
    const size = page.viewportSize();
    expect(box).not.toBeNull();
    expect(Math.abs((box?.x ?? 0) + (box?.width ?? 0) / 2 - (size?.width ?? 0) / 2)).toBeLessThan(
      1,
    );
    expect(Math.abs((box?.y ?? 0) + (box?.height ?? 0) / 2 - (size?.height ?? 0) / 2)).toBeLessThan(
      1,
    );
  });
});

// The KPI card in the hand and in a real browser: nothing of it touches anything else at any size
// (criterion of KPI-1.12, UXQ-3.2), its exact values (KPI-1.22), its trend (VIS-8), its movement
// (KPI-1.9, DSG-7.2, UXQ-3.3) and the time it takes to draw it.
import type { Locator, Page } from "@playwright/test";

import { expect, settled, test } from "../base_components/gallery";
import { SECTIONS, openSection, panelOf } from "./sheet";

/** The parts whose panels say something in the place of their figures. */
const WITHOUT_CARDS: readonly string[] = [
  "state_first_load",
  "state_no_results",
  "state_waiting_for_filter",
  "state_error",
];

/** Every two things of a card of `part` that touch, and what leaves its card. */
function touching(part: Locator): Promise<string[]> {
  return part.locator("[data-card]").evaluateAll((cards) => {
    const found: string[] = [];
    for (const card of cards) {
      // The box of the trend reaches the edges of its panel, or of its cell in a grid (KPI-2.3); nothing else does.
      const inner = card.getBoundingClientRect();
      const cell = (card.parentElement ?? card).getBoundingClientRect();
      const parts = [
        ...card.querySelectorAll<HTMLElement>("[data-slot], [data-part='lines']"),
      ].filter((element) => element.getClientRects().length > 0);
      const boxes = parts.map((element) => ({
        name: element.dataset["slot"] ?? "lines",
        box: element.getBoundingClientRect(),
      }));
      boxes.forEach(({ name, box }, index) => {
        const own = name === "lines" ? cell : inner;
        if (
          box.right > own.right + 1 ||
          box.bottom > own.bottom + 1 ||
          box.left < own.left - 1 ||
          box.top < own.top - 1
        ) {
          found.push(`${name} leaves its card`);
        }
        for (const other of boxes.slice(index + 1)) {
          const width = Math.min(box.right, other.box.right) - Math.max(box.left, other.box.left);
          const height = Math.min(box.bottom, other.box.bottom) - Math.max(box.top, other.box.top);
          if (width > 0.5 && height > 0.5) {
            found.push(`${name} touches ${other.name}`);
          }
        }
      });
      for (const text of card.querySelectorAll<HTMLElement>("[data-part='value'], strong")) {
        if (
          text.scrollWidth > text.clientWidth + 1 &&
          getComputedStyle(text).display !== "inline"
        ) {
          found.push(`a figure is cut: ${text.textContent ?? ""}`);
        }
      }
    }
    return found;
  });
}

for (const section of SECTIONS) {
  test(`kpi_1_12_uxq_3_2_nothing_touches_in_${section}`, async ({ page }) => {
    const part = await openSection(page, section);
    const cards = await part.locator("[data-card] [data-slot='value']").count();
    expect(cards > 0).toBe(!WITHOUT_CARDS.includes(section));
    expect(await touching(part)).toEqual([]);
  });
}

/** Every width a card is tried in, in two parts: the smallest first. */
const WIDTHS = [
  [104, 162, 220, 278, 336, 394],
  [452, 510, 568, 626, 684, 742, 800],
] as const;

for (const widths of WIDTHS) {
  test(`kpi_1_12_kpi_1_6_nothing_touches_at_any_size_from_${String(widths[0])}_px_up`, async ({
    page,
  }) => {
    const part = await openSection(page, "sizes", "&formats=es-ES&language=es");
    const box = part.locator("[data-panel='everything'] .box");
    const found: string[] = [];
    for (const width of widths) {
      for (let height = 104; height <= 560; height += 57) {
        await box.evaluate(
          async (element: HTMLElement, [inline, block]) => {
            element.style.inlineSize = `${String(inline)}px`;
            element.style.blockSize = `${String(block)}px`;
            await new Promise(requestAnimationFrame);
            await new Promise(requestAnimationFrame);
          },
          [width, height] as const,
        );
        const wrong = await touching(part.locator("[data-panel='everything']"));
        found.push(...wrong.map((what) => `${String(width)} x ${String(height)}: ${what}`));
      }
    }
    expect(found).toEqual([]);
  });
}

test("kpi_1_11_titles_values_and_trends_of_a_grid_align", async ({ page }) => {
  const part = await openSection(page, "grids");
  const tops = await panelOf(part, "metrics")
    .locator("[data-card]")
    .evaluateAll((cards) =>
      cards.map((card) =>
        ["[data-slot='title']", "[data-part='value']", "[data-part='lines']"].map((selector) =>
          Math.round(card.querySelector(selector)?.getBoundingClientRect().top ?? 0),
        ),
      ),
    );
  expect(tops).toHaveLength(4);
  expect(new Set(tops.map((places) => places.join())).size).toBe(1);
});

test("kpi_1_22_the_exact_value_shows_by_the_pointer_and_by_the_focus", async ({ page }) => {
  const part = await openSection(page, "sizes");
  const card = panelOf(part, "least");
  const detail = card.getByRole("tooltip").first();
  await card.locator("[data-part='value']").hover();
  await expect(detail).toBeVisible();
  await expect(detail).toContainText(/4[.,]812[.,]360[.,]00/u);
  // It can be pointed at, and stays (DSG-6.1).
  await detail.hover();
  await expect(detail).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(detail).toBeHidden();
  await page.mouse.move(0, 0);
  await card.locator("[data-part='value']").focus();
  await expect(detail).toBeVisible();
});

test("kpi_1_22_the_ring_of_the_focus_leaves_its_space_and_moves_nothing", async ({ page }) => {
  const part = await openSection(page, "state_ready");
  const rings = { "[data-part='value']": "4px", "[role='application']": "2px" };
  for (const [name, space] of Object.entries(rings)) {
    const taken = panelOf(part, "small").locator(name);
    await taken.scrollIntoViewIfNeeded();
    const before = await taken.boundingBox();
    await page.keyboard.press("Tab");
    await taken.focus();
    await expect(taken).toHaveCSS("outline-offset", space);
    await expect(taken).toHaveCSS("outline-style", "solid");
    expect(await taken.boundingBox()).toEqual(before);
  }
});

test("kpi_1_22_copy_value_is_in_the_menu_of_the_value", async ({ page, browserName, t }) => {
  if (browserName === "chromium") {
    await page.context().grantPermissions(["clipboard-read", "clipboard-write"]);
  }
  const part = await openSection(page, "state_ready");
  await panelOf(part, "small").locator("[data-part='value']").press("Enter");
  const item = page.getByRole("menuitem", { name: t("kpi.copy_value") });
  await expect(item).toBeVisible();
  await item.press("Enter");
  await expect(page.getByRole("menu")).toBeHidden();
  await expect(page.getByTestId("said")).toHaveText(t("common.copied"));
});

test("vis_8_3_vis_14_5_the_trend_shows_each_period_by_the_pointer_and_by_the_keys", async ({
  page,
  t,
}) => {
  const part = await openSection(page, "state_ready", "&formats=en-GB");
  const trend = panelOf(part, "small").getByRole("application");
  const detail = trend.getByRole("tooltip");
  await trend.hover({ position: { x: 8, y: 10 } });
  await expect(detail).toContainText("2025");
  await page.mouse.move(0, 0);
  await expect(detail).toBeHidden();
  await trend.focus();
  await page.keyboard.press("ArrowLeft");
  await expect(detail).toContainText("4,439,450");
  await expect(page.getByTestId("said")).toContainText("4,439,450");
  const [box, lines] = [await detail.boundingBox(), await trend.boundingBox()];
  expect(
    (box?.y ?? 0) + (box?.height ?? 0) <= (lines?.y ?? 0) ||
      (box?.y ?? 0) >= (lines?.y ?? 0) + (lines?.height ?? 0),
  ).toBe(true);
  await page.keyboard.press("Escape");
  await expect(detail).toBeHidden();
  expect(t("kpi.trend.last")).not.toBe("");
});

/** Starts to note the tasks over 50 ms of `page`, where the browser tells them. */
async function noteLongTasks(page: Page): Promise<() => Promise<number[]>> {
  await page.evaluate(() => {
    const noted: number[] = [];
    Object.assign(window, { noted });
    if (PerformanceObserver.supportedEntryTypes.includes("longtask")) {
      new PerformanceObserver((list) => {
        noted.push(...list.getEntries().map(({ duration }) => duration));
      }).observe({ entryTypes: ["longtask"] });
    }
  });
  return () => page.evaluate(() => (window as unknown as { noted: number[] }).noted);
}

test("kpi_1_9_dsg_7_2_uxq_3_3_new_data_moves_the_line_and_never_shows_a_number_between", async ({
  page,
  browserName,
}) => {
  await openSection(page, "scene");
  // The controls of the gallery change the data as an answer does.
  await page.goto(page.url().replace("plain&", ""));
  const card = page.locator("[data-panel-state]").first();
  await expect(card.locator("[data-part='lines']")).toBeVisible();
  await settled(page);
  const longTasks = await noteLongTasks(page);
  const seen = await card.evaluate(async (panel) => {
    const texts = new Set<string>();
    const forms = new Set<string>();
    const select = [...document.querySelectorAll("select")].at(-1);
    if (select === undefined) {
      return { texts: [], forms: 0 };
    }
    select.value = "town";
    select.dispatchEvent(new Event("change", { bubbles: true }));
    for (let frame = 0; frame < 40; frame += 1) {
      await new Promise(requestAnimationFrame);
      const digits = panel.querySelector("[data-part='value'] .figure:not([data-leaving])");
      texts.add((digits?.textContent ?? "").replaceAll(/\D/gu, ""));
      const line = panel.querySelector("[data-part='lines'] .kpi-trend-line");
      forms.add(line === null ? "" : getComputedStyle(line).getPropertyValue("d"));
    }
    return { texts: [...texts], forms: forms.size };
  });
  expect(seen.texts).toEqual(["986410"]);
  expect(browserName !== "chromium" || seen.forms > 3).toBe(true);
  expect(await longTasks()).toEqual([]);
});

test("dsg_7_5_kpi_1_9_with_reduced_motion_the_line_takes_its_place_at_once", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await openSection(page, "scene");
  await page.goto(page.url().replace("plain&", ""));
  const line = page
    .locator("[data-panel-state]")
    .first()
    .locator("[data-part='lines'] .kpi-trend-line");
  await expect(line).toBeVisible();
  await settled(page);
  const moving = await line.evaluate(async () => {
    const select = [...document.querySelectorAll("select")].at(-1);
    if (select !== undefined) {
      select.value = "town";
      select.dispatchEvent(new Event("change", { bubbles: true }));
    }
    await new Promise(requestAnimationFrame);
    return document
      .getAnimations()
      .flatMap(({ effect }) => (effect instanceof KeyframeEffect ? effect.getKeyframes() : []))
      .filter((frame) => "d" in frame || "transform" in frame).length;
  });
  expect(moving).toBe(0);
});

test("dsg_7_2_a_panel_that_was_hidden_keeps_what_it_drew", async ({ page }) => {
  const part = await openSection(page, "state_ready");
  const card = panelOf(part, "medium").locator("[data-card]");
  const drawn = await card.elementHandle();
  for (const display of ["none", ""]) {
    await part.evaluate(async (section: HTMLElement, value) => {
      section.style.display = value;
      await new Promise(requestAnimationFrame);
      await new Promise(requestAnimationFrame);
    }, display);
  }
  await expect(card).toBeVisible();
  expect(await drawn?.evaluate((element) => element.isConnected)).toBe(true);
});

test("uxq_3_3_a_card_with_its_trend_is_drawn_within_its_bound", async ({ page }) => {
  await openSection(page, "scene");
  await page.goto(page.url().replace("plain&", ""));
  await expect(page.locator("[data-panel-state='ready']").first()).toBeVisible();
  await settled(page);
  const times = await page.evaluate(async () => {
    const [state] = [...document.querySelectorAll("select")].slice(-2);
    const choose = async (value: string): Promise<number> => {
      const start = performance.now();
      if (state !== undefined) {
        state.value = value;
        state.dispatchEvent(new Event("change", { bubbles: true }));
      }
      await new Promise(requestAnimationFrame);
      await new Promise((next) => setTimeout(next));
      return performance.now() - start;
    };
    const taken: number[] = [];
    for (let time = 0; time < 20; time += 1) {
      await choose("first_load");
      taken.push(await choose("ready"));
    }
    return taken.sort((one, other) => one - other);
  });
  // The 95th percentile of twenty drawings of the whole scene, seven cards at once.
  expect(times[18]).toBeLessThan(500);
});

test("kpi_1_10_a_range_of_dates_never_breaks_inside_at_any_width", async ({ page }) => {
  const part = await openSection(page, "comparisons");
  const broken = await part.locator("[data-panel='to_date'] .box").evaluate(async (box) => {
    const found: string[] = [];
    for (let width = 240; width <= 480; width += 8) {
      (box as HTMLElement).style.inlineSize = `${String(width)}px`;
      await new Promise(requestAnimationFrame);
      await new Promise(requestAnimationFrame);
      const ranges = [...box.querySelectorAll(".kpi-comparison-label .whole")];
      const lines = ranges.map((range) => {
        const text = document.createRange();
        text.selectNodeContents(range);
        return new Set([...text.getClientRects()].map(({ top }) => Math.round(top))).size;
      });
      if (lines.length !== 2 || lines.some((count) => count !== 1)) {
        found.push(`${String(width)}: ${lines.join()}`);
      }
    }
    return found;
  });
  expect(broken).toEqual([]);
});

// Which figures are of one width, in a real browser, where a typeface has widths (DSG-4.3): those of
// a column and those that change in place, and no other text, whose hyphen they would widen.
import type { Locator } from "@playwright/test";

import { styleOf } from "./measures";
import { contentsDrawn, expect, openScene, test } from "./screens";

/** The width of `text` written in the place and the type of `element`, in CSS px. */
function widthOfText(element: Locator, text: string, figures?: string): Promise<number> {
  return element.evaluate(
    (found, [words, numeric]) => {
      const drawn = document.createElement("span");
      drawn.textContent = words;
      drawn.style.cssText = "position: absolute; white-space: nowrap";
      if (numeric !== undefined) {
        drawn.style.fontVariantNumeric = numeric;
      }
      found.append(drawn);
      const { width } = drawn.getBoundingClientRect();
      drawn.remove();
      return width;
    },
    [text, figures] as const,
  );
}

/** A name with a hyphen. */
const NAME = "Read-only sign-in";

test("dsg_4_3_a_word_with_a_hyphen_is_as_wide_as_with_proportional_figures", async ({ page }) => {
  await openScene(page, "admin-people", 1440);
  await contentsDrawn(page);
  await page.evaluate(() => document.fonts.ready);
  const row = page.locator("[role='row'][aria-rowindex]").first();
  const places = [
    page.getByRole("heading", { level: 1 }),
    page.getByRole("columnheader").nth(3),
    row.locator(".ceyx-strong"),
    row.locator(".ceyx-chip"),
  ];
  for (const place of places) {
    const normal = await widthOfText(place, NAME, "normal");
    expect(await widthOfText(place, NAME)).toBe(normal);
    expect(await widthOfText(place, NAME, "tabular-nums")).toBeGreaterThan(normal);
  }
});

test("dsg_4_3_two_dates_of_one_column_are_equally_wide", async ({ page }) => {
  await openScene(page, "admin-activity", 1440);
  await contentsDrawn(page);
  await page.evaluate(() => document.fonts.ready);
  const date = page.locator("[role='row'][aria-rowindex] [role='cell']").first().locator("span");
  const [ones, zeros] = ["11/11/2011", "08/08/2008"];
  expect(await widthOfText(date.last(), ones)).toBe(await widthOfText(date.last(), zeros));
  expect(await widthOfText(date.last(), ones, "normal")).not.toBe(
    await widthOfText(date.last(), zeros, "normal"),
  );
});

test("dsg_4_3_figures_that_change_in_place_and_every_column_of_figures_are_of_one_width", async ({
  page,
}) => {
  for (const [scene, places] of [
    ["home", [".favorites .head .ceyx-second"]],
    ["search", [".results .head .ceyx-second"]],
    [
      "trash",
      ["[role='cell']:nth-child(3) .ceyx-second", "[role='cell']:nth-child(4) .ceyx-second"],
    ],
    ["admin-people", ["[role='cell']:nth-child(4) .ceyx-second", ".number .ceyx-second"]],
    ["admin-health", [".ceyx-figure", ".ceyx-lines dd", ".summary .ceyx-second"]],
  ] as const) {
    await openScene(page, scene, 1440);
    await contentsDrawn(page);
    for (const place of places) {
      const figure = page.getByRole("main").locator(place).first();
      expect(await styleOf(figure, "fontVariantNumeric"), `${scene} ${place}`).toBe("tabular-nums");
    }
  }
});

// The KPI card for everyone (KPI-1.14, TST-2.4): the automatic checker on every part of its sheet, what a
// screen reader finds in a card, and the text spacing of WCAG 1.4.12 with nothing cut (DSG-4.7).
import AxeBuilder from "@axe-core/playwright";

import { adoptStyle, expect, test } from "../base_components/gallery";
import { SECTIONS, openSection, panelOf } from "./sheet";

/** The rule set of WCAG 2.2 at level AA, as the tags of the automatic checker. */
const WCAG_AA = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];

for (const section of [...SECTIONS, "scene"]) {
  test(`kpi_1_14_uxq_3_1_the_automatic_checker_finds_nothing_in_${section}`, async ({ page }) => {
    await openSection(page, section);
    const { violations } = await new AxeBuilder({ page }).withTags(WCAG_AA).analyze();
    const found = violations.map(({ id, nodes }) => [id, nodes.map(({ target }) => target.join())]);
    expect(found).toEqual([]);
  });
}

test("kpi_1_14_a_card_is_one_button_named_by_its_sentence_and_its_trend_one_stop", async ({
  page,
  locale,
  t,
}) => {
  const part = await openSection(page, "state_ready");
  const card = panelOf(part, "small");
  const [value] = await card.getByRole("button").all();
  await expect(card.getByRole("button")).toHaveCount(1);
  await expect(card.getByRole("application")).toHaveCount(1);
  const name = (await value?.getAttribute("aria-label")) ?? "";
  // The period before is a whole month, which is named alone (KPI-1.10).
  const base = t("kpi.vs.period", {
    period: new Intl.DateTimeFormat(locale, { month: "long" }).format(Date.UTC(2026, 9, 15)),
  });
  expect(name.split(base)).toHaveLength(2);
  // The sentence says it, and nothing else of the card says it again.
  const snapshot = await card.ariaSnapshot();
  expect(snapshot.split(base)).toHaveLength(2);
});

test("dsg_4_7_kpi_1_12_with_wide_text_spacing_no_text_of_a_card_is_cut", async ({ page }) => {
  const part = await openSection(page, "sizes");
  await adoptStyle(
    page,
    "* { line-height: 1.5 !important; letter-spacing: 0.12em !important; word-spacing: 0.16em !important; }",
  );
  await page.setViewportSize({ width: 1300, height: 900 });
  await page.evaluate(() => document.fonts.dispatchEvent(new Event("loadingdone")));
  const over = await part.locator("[data-card]").evaluateAll((cards) =>
    cards.map((card) => {
      const { bottom } = card.getBoundingClientRect();
      const slots = [...card.querySelectorAll("[data-slot]")];
      return slots.filter((slot) => slot.getBoundingClientRect().bottom > bottom + 1).length;
    }),
  );
  expect(over.every((count) => count === 0)).toBe(true);
});

test("kpi_2_2_with_forced_colors_the_shape_of_a_highlighted_card_is_that_of_a_plain_one", async ({
  page,
}) => {
  await page.emulateMedia({ forcedColors: "active" });
  const part = await openSection(page, "state_first_load");
  const colorIn = (name: string) =>
    panelOf(part, name)
      .locator(".ceyx-skeleton")
      .first()
      .evaluate((shape) => getComputedStyle(shape).backgroundColor);
  expect(await colorIn("large_highlighted")).toBe(await colorIn("large"));
});

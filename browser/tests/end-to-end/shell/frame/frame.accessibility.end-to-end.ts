// The frame of 0.2.0 with the automatic checker and its WCAG 2.2 AA rule set (TST-2.5 kind 11):
// the landmarks `banner`, `navigation` and `main` and one `h1` (NAV-6.6), the skip link first
// (NAV-6.1), at 1 024 px and at 390 px, in development mode, with its logo and its menu open.
import AxeBuilder from "@axe-core/playwright";
import type { Page } from "@playwright/test";

import { settled } from "../../base_components/gallery";
import { answerLogo, expect, openFrame, test } from "./frame";

/** The rule set of WCAG 2.2 at level AA, as the tags of the automatic checker. */
const wcagLevelAa = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];

const LOGO = `/brand/${"f".repeat(64)}`;

/** What the automatic checker finds on the page, or inside `layer` alone. */
async function violations(page: Page, layer?: string) {
  await settled(page);
  const checker = new AxeBuilder({ page }).withTags(wcagLevelAa);
  const results = await (layer === undefined ? checker : checker.include(layer)).analyze();
  return results.violations.map((violation) => ({
    rule: violation.id,
    elements: violation.nodes.map((node) => node.target.join(" ")),
  }));
}

for (const width of [1024, 390]) {
  test(`nav_6_6_home_at_${width}_px_has_its_landmarks_one_h1_and_passes_the_checker`, async ({
    page,
    t,
  }) => {
    await page.setViewportSize({ width, height: 800 });
    await answerLogo(page, LOGO, 400, 100);
    await openFrame(page, {
      name: "Acme",
      logo: LOGO,
      help: "https://help.example.org/start",
      development: true,
    });
    await expect(page.getByRole("banner")).toHaveCount(1);
    await expect(page.getByRole("navigation", { name: t("frame.bar.label") })).toHaveCount(1);
    await expect(page.getByRole("main")).toHaveCount(1);
    await expect(page.getByRole("heading")).toHaveText([t("screen.home")]);
    await expect(page.getByRole("heading", { level: 1 })).toHaveCount(1);
    expect(await violations(page)).toEqual([]);
  });
}

test("nav_6_1_the_skip_link_comes_first_in_reading_order", async ({ page, t }) => {
  await openFrame(page, { name: "Acme" });
  await expect(page.locator("body")).toMatchAriaSnapshot(`
    - link "${t("frame.skip_link")}"
    - banner:
      - navigation "${t("component.breadcrumb")}":
        - list:
          - listitem: ${t("screen.home")}
      - button "${t("frame.menu.label")}"
    - navigation "${t("frame.bar.label")}":
      - text: Acme
      - list:
        - listitem:
          - link "${t("screen.home")}"
      - button "${t("frame.bar.collapse")}"
    - main:
      - heading "${t("screen.home")}" [level=1]
  `);
});

test("nav_1_5_the_open_menu_and_the_shortcuts_dialog_pass_the_checker", async ({ page, t }) => {
  await openFrame(page, { help: "https://help.example.org/start" });
  await page.getByRole("button", { name: t("frame.menu.label") }).click();
  await expect(page.getByRole("menu")).toBeVisible();
  expect(await violations(page, "[role='menu']")).toEqual([]);
  await page.getByRole("menuitem", { name: t("frame.menu.shortcuts") }).click();
  await expect(page.getByRole("dialog")).toBeVisible();
  expect(await violations(page, "[role='dialog']")).toEqual([]);
});

test("adm_8_11_the_notice_of_an_http_1_1_connection_passes_the_checker", async ({ page }) => {
  await openFrame(page, { protocol: "http/1.1" });
  expect(await violations(page)).toEqual([]);
});

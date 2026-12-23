// The base components and their states, with the automatic checker and its WCAG 2.2 AA rule set
// (TST-2.5 kind 11): every component has its role and its accessible name (DSG-10.2), the icons
// are not read (DSG-8.1), and nothing is found, closed or open.
import AxeBuilder from "@axe-core/playwright";
import type { Page } from "@playwright/test";

import { expect, openFixture, settled, test } from "./gallery";

/** The rule set of WCAG 2.2 at level AA, as the tags of the automatic checker. */
const wcagLevelAa = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];

/**
 * What the automatic checker finds on the page, or inside `layer` alone (an open layer covers
 * the targets beneath it on purpose), each as its rule and the elements it names.
 */
async function violations(page: Page, layer?: string) {
  await settled(page);
  const checker = new AxeBuilder({ page }).withTags(wcagLevelAa);
  const results = await (layer === undefined ? checker : checker.include(layer)).analyze();
  return results.violations.map((violation) => ({
    rule: violation.id,
    elements: violation.nodes.map((node) => node.target.join(" ")),
  }));
}

test("dsg_10_2_the_components_and_their_states_pass_the_automatic_checker", async ({ page }) => {
  await openFixture(page, "gallery");
  expect(await violations(page)).toEqual([]);
});

test("dsg_10_2_an_open_menu_an_open_select_and_an_open_dialog_pass_the_automatic_checker", async ({
  page,
  t,
}) => {
  await openFixture(page, "gallery");
  await page.getByRole("button", { name: t("frame.more") }).click();
  await expect(page.getByRole("menu")).toBeVisible();
  expect(await violations(page, "[role='menu']")).toEqual([]);
  await page.keyboard.press("Escape");
  await page.getByRole("combobox", { name: t("signin.language") }).click();
  await expect(page.getByRole("listbox")).toBeVisible();
  expect(await violations(page, "[role='listbox']")).toEqual([]);
  await page.keyboard.press("Escape");
  await page.getByRole("button", { name: t("screen.preferences") }).click();
  await expect(page.getByRole("dialog")).toBeVisible();
  expect(await violations(page, "[role='dialog']")).toEqual([]);
});

test("dsg_10_2_every_component_has_its_role_and_its_name", async ({ page, t }) => {
  await openFixture(page, "gallery");
  await expect(page.getByRole("button", { name: t("common.continue") })).toBeVisible();
  await expect(page.getByRole("button", { name: t("common.close") }).first()).toBeVisible();
  await expect(page.getByRole("radiogroup", { name: t("signin.language") })).toBeVisible();
  await expect(page.getByRole("button", { name: t("frame.more") })).toHaveAttribute(
    "aria-haspopup",
    "menu",
  );
  await expect(page.getByRole("combobox", { name: t("signin.language") })).toBeVisible();
  await page.getByRole("button", { name: t("screen.preferences") }).click();
  await expect(page.getByRole("dialog", { name: t("screen.preferences") })).toBeVisible();
});

test("dsg_10_3_a_link_is_a_link_named_by_its_text_and_a_link_item_a_menuitem", async ({
  page,
  t,
}) => {
  await openFixture(page, "gallery");
  await expect(page.getByRole("link", { name: t("frame.skip_link") })).toHaveAttribute(
    "href",
    "#links",
  );
  await expect(page.getByRole("link", { name: t("frame.menu.help") })).toHaveAttribute(
    "href",
    "https://help.example.org/start",
  );
  await page.getByRole("button", { name: t("frame.menu.label") }).click();
  const menu = page.getByRole("menu");
  await expect(menu).toBeVisible();
  await expect(menu.getByRole("menuitem", { name: t("frame.menu.shortcuts") })).toHaveAttribute(
    "href",
    "#shortcuts",
  );
  expect(await violations(page, "[role='menu']")).toEqual([]);
});

test("dsg_6_3_an_open_dialog_that_holds_the_state_empty_passes_the_automatic_checker", async ({
  page,
  t,
}) => {
  await openFixture(page, "gallery");
  await page.getByRole("button", { name: t("screen.home"), exact: true }).click();
  await expect(page.getByRole("dialog", { name: t("screen.home"), exact: true })).toBeVisible();
  expect(await violations(page, "[role='dialog']")).toEqual([]);
});

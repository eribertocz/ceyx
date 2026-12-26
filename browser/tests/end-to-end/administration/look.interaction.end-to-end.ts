// The finish measured in the browser, in every appearance of the matrix (components test cases 19
// to 27): where the controls and the texts of a list stand, what is drawn as Selected, the icons of
// the bars, the contrast on the deep surfaces with several brands, the shadows, the bar that keeps
// its width, and the dialogs that take something away.
import type { Page } from "@playwright/test";

import { brandStylesheet } from "../../../src/design_layer";
import { quiet, settled } from "../base_components/gallery";
import { openDialog, openPeopleDialog } from "./dialogs";
import { boxesOf, contrastOver, roleColor, hexOf, styleOf, textEdges } from "./measures";
import type { Scene } from "./scenes";
import { expect, contentsDrawn, openScene, test } from "./screens";
import { adoptStyle } from "../base_components/gallery";

/** The scales the server derives from brands of four hues (DSG-2.2), and the blue scale. */
const BRANDS: Readonly<Record<string, readonly string[]>> = {
  "the blue scale": [],
  violet: "#f0eefe #e1dbfe #c7bafd #a991f9 #8e67f0 #723dd6 #562da3 #432480 #331d62".split(" "),
  teal: "#eaf2f5 #d2e3ea #aacbd8 #78aec2 #4592ac #0a738f #08566c #094354 #0a3441".split(" "),
  blue: "#e9f1fd #d0e1fa #a7c7f6 #75a6ef #4485e3 #1463c9 #0e4a99 #0c3a78 #0b2d5c".split(" "),
  magenta: "#f8ebf9 #f1d6f3 #e3b0e7 #d282d9 #bd53c8 #9f21ac #791882 #5f1466 #49114f".split(" "),
};

/** The screens with a List with columns. */
const LISTS: readonly Scene[] = [
  "folders",
  "search",
  "trash",
  "activity",
  "admin-folders",
  "admin-people",
  "admin-library",
  "admin-activity",
];

/** Opens `scene` at `width` px, once its lists are drawn and nothing moves. */
async function openStill(page: Page, scene: Scene, width: number): Promise<void> {
  await openScene(page, scene, width);
  await contentsDrawn(page);
  await page.evaluate(() => document.fonts.ready);
  await quiet(page);
  await settled(page);
}

/** Whether the appearance of the project is forced colors. */
function isForced(page: Page): Promise<boolean> {
  return page.evaluate(() => matchMedia("(forced-colors: active)").matches);
}

/** The theme the page is drawn in. */
async function themeOf(page: Page): Promise<string> {
  return (await page.locator("html").getAttribute("data-theme")) ?? "";
}

test.describe("the controls of the rows (DSG-11.1, DSG-11.2, components test case 19)", () => {
  for (const [name, width, hasTouch] of [
    ["at_1440_px", 1440, false],
    ["at_390_px_by_touch", 390, true],
  ] as const) {
    test.describe(name, () => {
      test.use({ hasTouch });

      test("dsg_11_1_dsg_11_2_the_test_case_19_quiet_menus_on_one_axis_4_px_apart", async ({
        page,
      }) => {
        await openStill(page, "admin-people", width);
        const menus = page.getByRole("table").first().locator("[aria-haspopup='menu']");
        const boxes = await boxesOf(menus);
        expect(boxes.length).toBeGreaterThan(3);
        expect(new Set(boxes.map((box) => box.left + box.width / 2)).size).toBe(1);
        const [panel] = await boxesOf(page.getByRole("table").first());
        expect((panel?.right ?? 0) - (boxes[0]?.right ?? 0)).toBeLessThanOrEqual(16);
        const isCoarse = await page.evaluate(() => matchMedia("(pointer: coarse)").matches);
        boxes.forEach((box, index) => {
          expect(Math.min(box.width, box.height)).toBeGreaterThanOrEqual(isCoarse ? 44 : 24);
          expect((boxes[index + 1]?.top ?? Infinity) - box.bottom).toBeGreaterThanOrEqual(4);
        });
        if (["light", "dark"].includes(await themeOf(page)) && !(await isForced(page))) {
          expect(await styleOf(menus.first(), "borderTopColor")).toMatch(/, 0\)$/u);
          expect(await styleOf(menus.first(), "backgroundColor")).toMatch(/, 0\)$/u);
        }
      });
    });
  }
});

for (const scene of LISTS) {
  test(`dsg_11_3_the_test_case_20_the_headers_of_${scene}_start_where_their_cells_do`, async ({
    page,
  }) => {
    await openStill(page, scene, 1440);
    for (const list of await page.locator("[data-component='list-with-columns']").all()) {
      const headers = list.getByRole("columnheader");
      const edges = await textEdges(headers);
      const rows = await list.locator("[role='row'][aria-rowindex]").all();
      for (const row of rows.slice(0, 5)) {
        const cells = await textEdges(row.locator(".cell"));
        for (const [index, header] of edges.entries()) {
          const cell = cells[index];
          const isNumber = await headers
            .nth(index)
            .evaluate((each) => each.classList.contains("number"));
          const isMarked =
            (await row.locator(".cell").nth(index).locator(".ceyx-chip").count()) > 0;
          const isDeeper =
            index === 0 &&
            (await row
              .locator(".cell")
              .first()
              .evaluate((each) => getComputedStyle(each).paddingLeft)) !== "0px";
          if (header !== undefined && cell !== undefined && !isMarked && !isDeeper) {
            const side = isNumber ? 1 : 0;
            expect(Math.abs(header[side] - cell[side])).toBeLessThanOrEqual(1);
          }
        }
      }
    }
  });
}

test("dsg_11_3_the_title_the_headings_the_lists_and_the_cards_share_one_start_edge", async ({
  page,
}) => {
  for (const scene of ["folders", "trash", "admin-people", "admin-health", "activity"] as const) {
    await openStill(page, scene, 1440);
    const main = page.getByRole("main");
    const [title] = await textEdges(main.getByRole("heading", { level: 1 }));
    const start = title?.[0] ?? 0;
    const panels = await boxesOf(main.locator(".ceyx-panel").first());
    const tree = await page.getByRole("tree").count();
    if (tree > 0) {
      continue;
    }
    expect(Math.abs((panels[0]?.left ?? 0) - start)).toBeLessThanOrEqual(2);
    for (const heading of await textEdges(main.locator("h2.ceyx-heading:not(.ceyx-panel h2)"))) {
      expect(Math.abs((heading?.[0] ?? 0) - start)).toBeLessThanOrEqual(2);
    }
  }
});

test.describe("where one is (DSG-11.4, components test case 21)", () => {
  for (const [scene, lists] of [
    ["home", 1],
    ["folders", 2],
    ["admin-people", 2],
    ["admin-health", 2],
  ] as const) {
    test.describe(`on the screen ${scene}`, () => {
      test("dsg_11_4_the_test_case_21_one_place_is_selected_in_each_list", async ({ page }) => {
        await openStill(page, scene, 1440);
        const places = page.locator(
          ".ceyx-place[aria-current], [role='treeitem'][aria-selected='true']",
        );
        await expect(places).toHaveCount(lists);
        for (const link of await page.locator(".ceyx-place").all()) {
          expect(await styleOf(link, "textDecorationLine")).toBe("none");
          const isCurrent = (await link.getAttribute("aria-current")) !== null;
          expect(await styleOf(link, "fontWeight")).toBe(isCurrent ? "600" : "400");
        }
      });
    });
  }
});

test.describe("the icons of the bars (DSG-11.5, components test case 22)", () => {
  test("dsg_11_5_the_test_case_22_every_icon_of_the_folded_bar_is_20_px_on_one_center_line", async ({
    page,
    t,
  }) => {
    await openStill(page, "home", 1440);
    const bar = page.getByRole("navigation", { name: t("frame.bar.label") });
    await expect(bar.getByText("Budget review")).toBeVisible();
    await bar.getByRole("button", { name: t("frame.bar.collapse") }).click();
    await settled(page);
    const icons = await boxesOf(bar.locator(".icon"));
    expect(icons).toHaveLength(7);
    expect(new Set(icons.map((icon) => `${String(icon.width)} ${String(icon.height)}`))).toEqual(
      new Set(["20 20"]),
    );
    const centers = icons.map((icon) => icon.left + icon.width / 2);
    expect(Math.max(...centers) - Math.min(...centers)).toBeLessThanOrEqual(0.5);
  });

  test("dsg_11_5_nav_21_2_the_test_case_22_the_bottom_bar_is_four_equal_columns", async ({
    page,
    t,
  }) => {
    await openStill(page, "home", 390);
    const bar = page.getByRole("navigation", { name: t("frame.bar.label") });
    const columns = await boxesOf(bar.getByRole("listitem"));
    expect(columns).toHaveLength(4);
    const widths = columns.map((column) => column.width);
    expect(Math.max(...widths) - Math.min(...widths)).toBeLessThanOrEqual(1);
    const icons = await boxesOf(bar.locator(".icon"));
    const tops = icons.map((icon) => icon.top);
    expect(Math.max(...tops) - Math.min(...tops)).toBeLessThanOrEqual(1);
    icons.forEach((icon, index) => {
      const column = columns[index];
      const center = (column?.left ?? 0) + (column?.width ?? 0) / 2;
      expect(Math.abs(icon.left + icon.width / 2 - center)).toBeLessThanOrEqual(1);
    });
  });
});

for (const [name, scale] of Object.entries(BRANDS)) {
  test(`dsg_12_1_the_test_case_24_the_bar_and_the_hero_are_read_with_${name.replaceAll(" ", "_")}`, async ({
    page,
    t,
  }) => {
    await openStill(page, "home", 1440);
    if (await isForced(page)) {
      // The system gives every color, and no gradient is under a text.
      expect(await styleOf(page.locator(".ceyx-hero"), "backgroundImage")).toBe("none");
      return;
    }
    await page.evaluate(async (css) => {
      const sheet = await new CSSStyleSheet().replace(css);
      document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];
    }, brandStylesheet(scale));
    const isHigh = (await themeOf(page)).startsWith("high-contrast");
    const least = isHigh ? 7 : 4.5;
    const bar = page.getByRole("navigation", { name: t("frame.bar.label") });
    const hero = page.locator(".ceyx-hero");
    const selected = bar.locator("[aria-current]");
    expect(
      await contrastOver(bar.getByRole("link", { name: "Budget review" }), bar),
    ).toBeGreaterThanOrEqual(least);
    expect(await contrastOver(selected, selected)).toBeGreaterThanOrEqual(least);
    expect(await contrastOver(hero.getByRole("heading"), hero)).toBeGreaterThanOrEqual(least);
    if (scale.length > 0 && !isHigh) {
      expect(hexOf(await styleOf(selected, "backgroundColor"))).toBe(scale[6]);
    }
    for (const surface of [bar, hero]) {
      const ends = (await styleOf(surface, "backgroundImage")).match(/rgb\([^)]*\)/gu) ?? [];
      const colors = new Set(ends).size;
      expect(isHigh ? colors <= 1 : colors === 2).toBe(true);
    }
  });
}

test("dsg_12_2_the_test_case_25_the_shadow_or_the_border_of_a_card_a_menu_and_a_dialog", async ({
  page,
  t,
}) => {
  await openStill(page, "folders", 1440);
  await page.getByRole("button", { name: t("item.menu", { name: "Budget review" }) }).click();
  const menu = page.getByRole("menu");
  await expect(menu).toBeVisible();
  const [isBare, theme] = [await isForced(page), await themeOf(page)];
  const hasShadow = !isBare && !theme.startsWith("high-contrast");
  const check = async (surface: ReturnType<Page["locator"]>) => {
    const shadow = await styleOf(surface, "boxShadow");
    const isDrawn = shadow !== "none" && !/^rgba\([^)]*, 0\) /u.test(shadow);
    expect(isDrawn).toBe(hasShadow);
    expect(await styleOf(surface, "borderTopWidth")).toBe("1px");
    // Under forced colors the browser draws the border in the color of the system.
    if (!isBare) {
      const border = await styleOf(surface, "borderTopColor");
      expect(border.endsWith(", 0)")).toBe(theme === "light");
    }
  };
  await check(page.locator(".ceyx-panel").first());
  await check(menu);
  await page.keyboard.press("Escape");
  await openDialog(page, t, "rename");
  await check(page.getByRole("dialog"));
});

test("dsg_12_3_the_test_case_26_the_bar_opens_by_the_window_and_keeps_the_choice", async ({
  page,
  t,
}) => {
  await openStill(page, "home", 834);
  const bar = page.getByRole("navigation", { name: t("frame.bar.label") });
  await expect(bar).toHaveAttribute("data-width", "collapsed");
  await openStill(page, "home", 1440);
  await expect(bar).toHaveAttribute("data-width", "expanded");
  await bar.getByRole("button", { name: t("frame.bar.collapse") }).click();
  await expect(bar).toHaveAttribute("data-width", "collapsed");
  await bar.getByRole("link", { name: t("screen.folders") }).click();
  await expect(page.getByRole("heading", { level: 1, name: t("screen.folders") })).toBeVisible();
  await expect(bar).toHaveAttribute("data-width", "collapsed");
});

test("dsg_12_4_dsg_12_5_the_square_of_a_row_and_the_chip_of_a_state", async ({ page, t }) => {
  await openStill(page, "folders", 1440);
  const tile = page.locator("[role='row'][aria-rowindex] .ceyx-tile");
  for (const box of await boxesOf(tile)) {
    expect([box.width, box.height]).toEqual([40, 40]);
  }
  const chip = page.locator(".ceyx-chip").filter({ hasText: t("folders.reviewed") });
  await expect(chip.locator(".icon")).toHaveCount(1);
  const [box] = await boxesOf(chip);
  expect(Number.parseFloat(await styleOf(chip, "borderTopLeftRadius"))).toBeGreaterThanOrEqual(
    (box?.height ?? 0) / 2,
  );
});

test.describe("what removes looks like it (DSG-12.6, components test case 27)", () => {
  /** Expects the confirming Button of the dialog open on `role`, and the focus as it removes. */
  async function check(page: Page, cancel: string, role: "negative" | "action"): Promise<void> {
    const dialog = page.getByRole("dialog").or(page.getByRole("alertdialog"));
    const emphasis = role === "negative" ? "negative" : "primary";
    const act = dialog.locator(`.ceyx-button[data-emphasis='${emphasis}']`);
    if (!(await isForced(page))) {
      expect(hexOf(await styleOf(act, "backgroundColor"))).toBe(await roleColor(act, role));
    }
    const isOnCancel = dialog.getByRole("button", { name: cancel });
    if (role === "negative") {
      await expect(isOnCancel).toBeFocused();
    } else {
      await expect(isOnCancel).not.toBeFocused();
    }
  }

  test("dsg_12_6_the_test_case_27_moving_to_the_trash_bin_starts_on_cancel", async ({
    page,
    t,
  }) => {
    await openStill(page, "folders", 1440);
    await openDialog(page, t, "delete");
    await check(page, t("dialog.cancel"), "negative");
  });

  test("dsg_12_6_the_test_case_27_forgetting_a_person_starts_on_cancel", async ({ page, t }) => {
    await openStill(page, "admin-people", 1440);
    await openPeopleDialog(page, t, "forget");
    await check(page, t("dialog.cancel"), "negative");
  });

  test("dsg_12_6_the_test_case_27_a_new_folder_is_on_action", async ({ page, t }) => {
    await openStill(page, "folders", 1440);
    await openDialog(page, t, "new-folder");
    await page.getByRole("dialog").getByRole("textbox").fill("East region");
    await check(page, t("dialog.cancel"), "action");
  });
});

test("dsg_12_7_the_cover_of_a_dashboard_is_a_drawing_that_no_one_reads", async ({ page }) => {
  await openStill(page, "home", 1440);
  const cards = page.getByRole("article");
  await expect(cards).toHaveCount(5);
  const covers = cards.locator(".cover");
  await expect(covers).toHaveCount(5);
  await expect(cards.locator(".cover[data-kind='dashboard'] .icon")).toHaveCount(0);
  await expect(cards.locator(".cover[data-kind='folder'] .icon")).toHaveCount(2);
  for (const cover of await covers.all()) {
    await expect(cover).toHaveAttribute("aria-hidden", "true");
    await expect(cover).toHaveText("");
  }
});

test("dsg_1_7_the_text_of_a_primary_button_is_read_in_every_appearance", async ({ page, t }) => {
  await openStill(page, "folders", 1440);
  const button = page.getByRole("button", { name: t("folders.new_folder") });
  const [text, behind] = [await styleOf(button, "color"), await styleOf(button, "backgroundColor")];
  expect(text).not.toBe(behind);
  expect(await contrastOver(button, button)).toBeGreaterThanOrEqual(4.5);
  // WebKit only says that colors are forced: it has no property to leave them alone.
  const adjusts = await page.evaluate(() => CSS.supports("forced-color-adjust", "none"));
  if ((await isForced(page)) && adjusts) {
    expect(await styleOf(button, "forcedColorAdjust")).toBe("none");
  }
});

test("dsg_10_3_what_opens_is_over_what_follows_and_a_header_over_its_rows", async ({ page, t }) => {
  /** Whether `element` is what a person sees at its center. */
  const isOnTop = (element: ReturnType<Page["locator"]>) =>
    element.evaluate((each) => {
      const { left, top, width, height } = each.getBoundingClientRect();
      const seen = document.elementFromPoint(left + width / 2, top + height / 2);
      return seen !== null && (each.contains(seen) || seen.contains(each));
    });
  await openStill(page, "admin-people", 1440);
  await page
    .getByRole("table", { name: t("admin.area.people") })
    .getByRole("button", { name: t("admin.people.menu", { name: "third@example.invalid" }) })
    .click();
  // What opens is drawn first and placed beside its button right after.
  await expect(page.getByRole("menuitem").first()).toBeVisible();
  for (const item of await page.getByRole("menuitem").all()) {
    await expect.poll(() => isOnTop(item)).toBe(true);
  }
  await openStill(page, "admin-activity", 1440);
  await page.getByRole("combobox", { name: t("activity.act") }).click();
  await expect.poll(() => isOnTop(page.getByRole("option").nth(5))).toBe(true);
  await openStill(page, "admin-folders-long", 1440);
  await page.evaluate(() => {
    scrollTo(0, 500);
  });
  await settled(page);
  expect(await isOnTop(page.getByRole("columnheader", { name: t("folders.name") }))).toBe(true);
});

test("dsg_10_3_a_menu_stands_at_the_edge_its_button_has_at_rest_also_while_a_press_shrinks_it", async ({
  page,
  t,
}) => {
  for (const [width, name] of [
    [390, "frame.more"],
    [1440, "frame.menu.label"],
  ] as const) {
    await openStill(page, "home", width);
    await adoptStyle(page, ".ceyx-presses { scale: 0.9 !important; }");
    const button = page.getByRole("button", { name: t(name) });
    await button.click();
    const menu = page.getByRole("menu");
    await expect(menu).toBeVisible();
    await settled(page);
    const [place] = await boxesOf(page.locator("[data-component='menu-button']", { has: button }));
    const [box] = await boxesOf(menu);
    const room = width - 8;
    const edge = Math.min(place?.right ?? 0, room);
    expect(Math.abs((box?.right ?? 0) - edge)).toBeLessThanOrEqual(1);
  }
  await openStill(page, "admin-activity", 1440);
  await adoptStyle(page, ".ceyx-presses { scale: 0.9 !important; }");
  await page.getByRole("combobox", { name: t("activity.act") }).click();
  const list = page.getByRole("listbox");
  await expect(list).toBeVisible();
  await settled(page);
  const control = page.locator("[data-scope='select'][data-part='control']", {
    has: page.getByRole("combobox", { name: t("activity.act") }),
  });
  const [[place], [box]] = [await boxesOf(control), await boxesOf(list)];
  expect(Math.abs((box?.left ?? 0) - (place?.left ?? 0))).toBeLessThanOrEqual(1);
});

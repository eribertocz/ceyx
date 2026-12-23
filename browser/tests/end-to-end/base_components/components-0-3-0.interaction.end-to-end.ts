// The base components of 0.3.0 through the keyboard alone (TST-2.5 kind 10, DSG-10.2, DSG-10.3):
// each does what its row says with the keys of its row (components test cases 10 to 16).
import type { Page } from "@playwright/test";

import { expect, openFixture, output, test } from "./gallery";

/** Open the gallery of 0.3.0 at the width `width`. */
async function openAt(page: Page, width: number): Promise<void> {
  await page.setViewportSize({ width, height: 900 });
  await openFixture(page, "gallery-0-3-0");
}

test.describe("the components of 0.3.0 through the keyboard (DSG-10.3)", () => {
  test("dsg_10_3_space_turns_a_checkbox", async ({ page, t }) => {
    await openAt(page, 1440);
    const box = page.getByRole("checkbox", { name: t("preferences.high_contrast") });
    await box.focus();
    await page.keyboard.press("Space");
    await expect(box).toBeChecked();
    await expect(page.getByRole("checkbox", { name: t("preferences.density") })).toHaveJSProperty(
      "indeterminate",
      true,
    );
    await expect(page.getByRole("checkbox", { name: t("preferences.theme") })).toBeDisabled();
  });

  test("dsg_10_3_the_arrow_keys_move_and_choose_in_a_radio_group", async ({ page, t }) => {
    await openAt(page, 1440);
    const group = page.getByRole("radiogroup", { name: t("preferences.theme") });
    await group.getByRole("radio", { name: t("preferences.on"), exact: true }).focus();
    await page.keyboard.press("ArrowDown");
    const off = group.getByRole("radio", { name: t("preferences.off"), exact: true });
    await expect(off).toBeFocused();
    await expect(off).toBeChecked();
  });

  test("dsg_10_3_the_test_case_17_a_text_field_says_its_limit_from_90_percent", async ({
    page,
    t,
  }) => {
    await openAt(page, 1440);
    const field = page.getByRole("textbox", { name: t("preferences.formats") });
    await expect(
      page.getByText(t("component.text_field.limit", { count: "181", limit: "200" })),
    ).toBeVisible();
    await field.focus();
    await page.keyboard.press("End");
    await page.keyboard.type("bb");
    await expect(
      page.getByText(t("component.text_field.limit", { count: "183", limit: "200" })),
    ).toBeVisible();
    await expect(page.getByRole("textbox", { name: t("preferences.theme") })).toHaveAttribute(
      "aria-invalid",
      "true",
    );
  });

  test("dsg_10_3_the_test_case_10_a_search_field_searches_on_enter_and_escape_twice", async ({
    page,
    t,
  }) => {
    await openAt(page, 1440);
    const box = page.getByRole("search").getByRole("searchbox", { name: t("frame.more") });
    await box.focus();
    await page.keyboard.type("north");
    await expect(output(page, "searches")).toHaveText("0");
    await page.keyboard.press("Enter");
    await expect(output(page, "searches")).toHaveText("1");
    await expect(output(page, "last")).toHaveText("search north");
    await page.keyboard.press("Escape");
    await expect(box).toHaveValue("");
    await expect(box).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(box).not.toBeFocused();
    await expect(output(page, "searches")).toHaveText("1");
  });

  test("dsg_10_3_the_test_case_11_a_tree_of_three_levels_through_the_keyboard", async ({
    page,
    t,
  }) => {
    await openAt(page, 1440);
    const tree = page.getByRole("tree", { name: t("frame.bar.label") });
    const item = (name: string) => tree.getByRole("treeitem", { name, exact: true });
    await item("Company").focus();
    await expect(item("Company")).toHaveAttribute("aria-expanded", "false");
    await page.keyboard.press("ArrowRight");
    await expect(item("Company")).toHaveAttribute("aria-expanded", "true");
    await page.keyboard.press("ArrowRight");
    await expect(item("Sales")).toBeFocused();
    await expect(item("Sales")).toHaveAttribute("aria-level", "2");
    await page.keyboard.press("ArrowRight");
    await page.keyboard.press("ArrowRight");
    await expect(item("North")).toBeFocused();
    await expect(item("North")).toHaveAttribute("aria-level", "3");
    await page.keyboard.press("ArrowLeft");
    await expect(item("Sales")).toBeFocused();
    await page.keyboard.press("ArrowLeft");
    await expect(item("Sales")).toHaveAttribute("aria-expanded", "false");
    await page.keyboard.press("ArrowLeft");
    await expect(item("Company")).toBeFocused();
    await page.keyboard.press("End");
    await expect(item("Personal")).toBeFocused();
    await page.keyboard.press("f");
    await expect(item("Finance")).toBeFocused();
    await page.keyboard.press("ArrowRight");
    await expect(output(page, "opened")).toHaveText("finance");
    await expect(item("Finance")).toHaveAttribute("aria-busy", "true");
    await page.keyboard.press("Enter");
    await expect(output(page, "last")).toHaveText("chose finance");
  });

  test("dsg_10_3_the_test_case_12_a_list_scrolled_to_the_end_draws_only_its_rows_in_view", async ({
    page,
    t,
  }) => {
    await openAt(page, 1440);
    const table = page.getByRole("table", { name: t("frame.more") });
    await expect(table).toHaveAttribute("aria-rowcount", "100000");
    const rows = table.locator("[role='row'][aria-rowindex]");
    await expect(rows.first()).toHaveAttribute("aria-rowindex", "1");
    // The page scrolls, and the list with it (DSG-11.2).
    await table.evaluate((list) => list.scrollIntoView({ block: "end" }));
    await expect(rows.last()).toHaveAttribute("aria-rowindex", "100000");
    await expect(rows.last()).toContainText("Item 100000");
    // Those in the window, and 6 more on each side.
    const height = (await rows.last().boundingBox())?.height ?? 1;
    const inView = Math.ceil((page.viewportSize()?.height ?? 0) / height) + 1;
    expect(await rows.count()).toBeLessThanOrEqual(inView + 2 * 6);
    const indexes = await rows.evaluateAll((drawn) =>
      drawn.map((row) => Number(row.getAttribute("aria-rowindex"))),
    );
    indexes.forEach((index, position) => {
      expect(index).toBe((indexes[0] ?? 0) + position);
    });
    const header = table.getByRole("columnheader", { name: t("preferences.language") });
    await header.getByRole("button").focus();
    await page.keyboard.press("Enter");
    await expect(header).toHaveAttribute("aria-sort", "ascending");
    await page.keyboard.press("Space");
    await expect(header).toHaveAttribute("aria-sort", "descending");
  });

  test("dsg_10_3_the_test_case_13_load_more_through_the_keyboard", async ({ page, t }) => {
    await openAt(page, 1440);
    const part = page.getByTestId("load-more");
    await expect(part.getByText("50", { exact: true })).toBeVisible();
    await page.mouse.wheel(0, 2000);
    await expect(part.getByText("50", { exact: true })).toBeVisible();
    const button = part.getByRole("button", { name: t("component.load_more", { count: "50" }) });
    await button.focus();
    await page.keyboard.press("Enter");
    await expect(part.getByText("100", { exact: true })).toBeVisible();
    await expect(button).toBeFocused();
    await expect(output(page, "announced")).toHaveText(
      t("component.load_more.done", { count: { count: 50, shown: "50" } }),
    );
  });

  test("dsg_10_3_the_test_case_14_a_file_chooser_dropped_removed_and_refused", async ({
    page,
    t,
  }) => {
    await openAt(page, 1440);
    const chooser = page.getByRole("group", { name: t("preferences.language") });
    const drop = async (name: string) => {
      await chooser.evaluate((element, fileName) => {
        const transfer = new DataTransfer();
        transfer.items.add(new File([new Uint8Array(2_000)], fileName));
        element.dispatchEvent(
          new DragEvent("drop", { dataTransfer: transfer, bubbles: true, cancelable: true }),
        );
      }, name);
    };
    await drop("north.zip");
    await expect(chooser).toContainText("north.zip");
    await expect(chooser).toContainText("2 kB");
    const remove = chooser.getByRole("button", {
      name: t("component.file.remove", { name: "north.zip" }),
    });
    await remove.focus();
    await page.keyboard.press("Enter");
    await expect(chooser).not.toContainText("north.zip");
    const choose = chooser.getByRole("button", { name: t("component.file.choose") });
    await expect(choose).toBeFocused();
    await drop("north.csv");
    await expect(chooser).not.toContainText("north.csv");
    await expect(chooser).toContainText(
      t("component.file.wrong_kind", { kinds: "ZIP", size: "5 MB" }),
    );
    const picker = page.waitForEvent("filechooser");
    await choose.focus();
    await page.keyboard.press("Space");
    const opened = await picker;
    await opened.setFiles({
      name: "south.zip",
      mimeType: "application/zip",
      buffer: Buffer.from("south"),
    });
    await expect(chooser).toContainText("south.zip");
  });

  test("dsg_10_3_the_test_case_15_a_breadcrumb_at_1_280_px_and_at_360_px", async ({ page, t }) => {
    await openAt(page, 1280);
    const path = page.getByRole("navigation", { name: t("component.breadcrumb") });
    await expect(path.getByRole("link")).toHaveText(["Company", "Sales"]);
    await expect(path.locator("[aria-current='page']")).toHaveText("North");
    await page.setViewportSize({ width: 360, height: 900 });
    await expect(path.getByRole("link")).toHaveText(["Sales"]);
    await expect(path.locator("[aria-current='page']")).toHaveCount(0);
  });

  test("dsg_10_6_the_test_case_16_a_segmented_control_that_does_not_fit_is_a_select", async ({
    page,
    t,
  }) => {
    await openAt(page, 360);
    const part = page.getByTestId("segmented-narrow");
    await expect(part.getByRole("radiogroup")).toHaveCount(0);
    const select = part.getByRole("combobox", { name: t("preferences.density") });
    await expect(select).toContainText(t("preferences.density.dashboard"));
    await select.focus();
    await page.keyboard.press("ArrowDown");
    const options = page.getByRole("listbox").getByRole("option");
    await expect(options).toHaveText([
      t("preferences.as_system"),
      t("preferences.density.dashboard"),
      t("preferences.density.comfortable"),
      t("preferences.density.compact"),
    ]);
    await expect(page.getByRole("listbox")).toBeFocused();
    await page.keyboard.press("End");
    await expect(options.last()).toHaveAttribute("data-highlighted", "");
    await page.keyboard.press("Enter");
    await expect(select).toContainText(t("preferences.density.compact"));
    await page.setViewportSize({ width: 1440, height: 900 });
    const group = part.getByRole("radiogroup", { name: t("preferences.density") });
    await expect(group).toBeVisible();
    await expect(
      group.getByRole("radio", { name: t("preferences.density.compact") }),
    ).toBeChecked();
    const labels = group.locator("[data-part='item-text']");
    for (const label of await labels.all()) {
      const box = await label.evaluate((element) => ({
        scroll: element.scrollWidth,
        client: element.clientWidth,
        lines: element.getClientRects().length,
      }));
      expect(box.scroll).toBeLessThanOrEqual(box.client);
      expect(box.lines).toBe(1);
    }
  });
});

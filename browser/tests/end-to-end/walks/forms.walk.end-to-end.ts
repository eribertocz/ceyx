// What a person typed or chose is never lost (UXQ-1.6, excellence test cases 5 and 6): in each form
// and dialog, after the server refuses, and after the connection is lost, it is still there and one
// press does it; and two presses 50 ms apart on the control of an act do it once.
import type { Locator, Page } from "@playwright/test";

import type { TextOf } from "../base_components/gallery";
import { expect, test, type Opening } from "./walker";

/** A form or a dialog: how it is opened and filled, its act, and what says that it is done. */
interface Form {
  readonly from: Opening;
  /** Opens it and fills it; what must still be there after a refusal. */
  readonly fill: (page: Page, t: TextOf) => Promise<(place: Page) => Promise<void>>;
  /** The control of its act. */
  readonly act: (page: Page, t: TextOf) => Locator;
  /** The method of the request the act sends. */
  readonly method: "POST" | "DELETE" | "PATCH";
}

const SALES: Opening = { at: "/folders/f_sales", scene: "folders" };
const PEOPLE: Opening = { at: "/admin/people", scene: "admin-people" };

/** Opens the dialog of `act` from the menu of the item `name`. */
async function fromMenu(page: Page, t: TextOf, name: string, act: string): Promise<Locator> {
  await page
    .getByRole("button", { name: t("item.menu", { name }) })
    .first()
    .click();
  await page.getByRole("menuitem", { name: act, exact: true }).click();
  return page.getByRole("dialog").or(page.getByRole("alertdialog"));
}

/** Expects that the field of the dialog still holds `text`. */
function holding(text: string): (page: Page) => Promise<void> {
  return (page) => expect(page.getByRole("dialog").getByRole("textbox").first()).toHaveValue(text);
}

/** The button `name` of the dialog. */
function inDialog(page: Page, name: string): Locator {
  return page
    .getByRole("dialog")
    .or(page.getByRole("alertdialog"))
    .getByRole("button", { name, exact: true });
}

/** The forms and the dialogs of the application. */
const FORMS: Readonly<Record<string, Form>> = {
  rename: {
    from: SALES,
    fill: async (page, t) => {
      const dialog = await fromMenu(page, t, "Budget review", t("item.rename"));
      await dialog.getByRole("textbox").fill("Budget of 2027");
      return holding("Budget of 2027");
    },
    act: (page, t) => inDialog(page, t("dialog.rename.confirm")),
    method: "POST",
  },
  new_folder: {
    from: SALES,
    fill: async (page, t) => {
      await page.getByRole("button", { name: t("folders.new_folder") }).click();
      await page.getByRole("dialog").getByRole("textbox").fill("East region");
      return holding("East region");
    },
    act: (page, t) => inDialog(page, t("dialog.folder.create")),
    method: "POST",
  },
  tags: {
    from: SALES,
    fill: async (page, t) => {
      const dialog = await fromMenu(page, t, "Budget review", t("item.tags"));
      await dialog.getByRole("textbox").fill("yearly");
      return (place) =>
        expect(place.getByRole("dialog").getByText("yearly", { exact: true })).toBeVisible();
    },
    act: (page, t) => inDialog(page, t("dialog.tags.save")),
    method: "POST",
  },
  move: {
    from: SALES,
    fill: async (page, t) => {
      const dialog = await fromMenu(page, t, "Budget review", t("item.move"));
      await dialog.getByRole("treeitem", { name: /^Mariana Rojas/u }).click();
      await expect(inDialog(page, t("dialog.move.confirm"))).toBeEnabled();
      return (place) =>
        expect(
          place.getByRole("dialog").getByRole("treeitem", { name: /^Mariana Rojas/u }),
        ).toHaveAttribute("aria-selected", "true");
    },
    act: (page, t) => inDialog(page, t("dialog.move.confirm")),
    method: "POST",
  },
  access: {
    from: SALES,
    fill: async (page, t) => {
      const dialog = await fromMenu(page, t, "North region", t("item.access"));
      const group = dialog.getByRole("textbox", { name: t("access.group") });
      await group.fill("finance");
      await group.press("Enter");
      await expect(inDialog(page, t("dialog.access.confirm"))).toBeEnabled();
      return (place) =>
        expect(
          place
            .getByRole("dialog")
            .getByRole("button", { name: t("access.remove", { name: "finance" }) }),
        ).toBeVisible();
    },
    act: (page, t) => inDialog(page, t("dialog.access.confirm")),
    method: "POST",
  },
  delete: {
    from: SALES,
    fill: async (page, t) => {
      await fromMenu(page, t, "Budget review", t("item.delete"));
      return (place) => expect(place.getByRole("dialog")).toBeVisible();
    },
    act: (page, t) => inDialog(page, t("dialog.delete.confirm")),
    method: "POST",
  },
  import: {
    from: SALES,
    fill: async (page, t) => {
      await page.getByRole("button", { name: t("folders.import") }).click();
      await page
        .getByRole("dialog")
        .locator("input[type='file']")
        .setInputFiles({
          name: "sales.zip",
          mimeType: "application/zip",
          buffer: Buffer.from("{}"),
        });
      await expect(inDialog(page, t("dialog.import.confirm"))).toBeEnabled();
      return (place) =>
        expect(place.getByRole("dialog").getByText("sales.zip", { exact: true })).toBeVisible();
    },
    act: (page, t) => inDialog(page, t("dialog.import.confirm")),
    method: "POST",
  },
  forget: {
    from: PEOPLE,
    fill: async (page, t) => {
      await fromMenu(page, t, "Luis Peña", t("admin.people.forget"));
      return (place) => expect(place.getByRole("alertdialog")).toBeVisible();
    },
    act: (page, t) => inDialog(page, t("admin.people.forget.confirm", { name: "Luis Peña" })),
    method: "POST",
  },
  reassign: {
    from: { at: "/admin/folders" },
    fill: async (page, t) => {
      const dialog = await fromMenu(page, t, "Ana Ruiz", t("admin.people.reassign"));
      await dialog.getByRole("checkbox", { name: "Luis Peña" }).click();
      return (place) =>
        expect(
          place.getByRole("dialog").getByRole("checkbox", { name: "Luis Peña" }),
        ).toBeChecked();
    },
    act: (page, t) => inDialog(page, t("admin.people.reassign.confirm", { name: "Luis Peña" })),
    method: "POST",
  },
};

for (const [name, form] of Object.entries(FORMS)) {
  test(`uxq_1_6_test_case_5_${name}_refused_keeps_everything_and_one_press_does_it`, async ({
    walker,
    page,
    t,
  }) => {
    await walker.open(form.from);
    await walker.rest();
    const isStillThere = await form.fill(page, t);
    for (const how of ["error", "lost"] as const) {
      await walker.refuse(form.method, how);
      const before = await walker.received(form.method);
      await form.act(page, t).click();
      await expect.poll(() => walker.received(form.method)).toBe(before + 1);
      await expect(page.locator(".ceyx-field-error")).toBeVisible();
      await isStillThere(page);
      await walker.look(`${name}, ${how}`);
      await expect(form.act(page, t)).toBeEnabled();
    }
    await form.act(page, t).click();
    await expect(page.getByRole("dialog").or(page.getByRole("alertdialog"))).toBeHidden();
  });

  test(`uxq_1_6_test_case_6_two_presses_on_the_act_of_${name}_do_it_once`, async ({
    walker,
    page,
    t,
  }) => {
    await walker.open(form.from);
    await walker.rest();
    await form.fill(page, t);
    await walker.pressTwice(form.act(page, t), form.method);
  });
}

test("uxq_1_6_test_case_6_two_presses_on_the_acts_of_a_screen_do_each_once", async ({
  walker,
  page,
  t,
}) => {
  await walker.open({ at: "/trash", scene: "folders" });
  await walker.rest();
  const row = page.getByRole("row").filter({ hasText: "Draft of the plan" });
  await walker.pressTwice(row.getByRole("button", { name: t("item.recover") }), "POST");
  await walker.open({ at: "/preferences" });
  await walker.rest();
  const phone = page
    .getByRole("listitem")
    .filter({ hasText: t("preferences.sessions.device.phone") });
  await walker.pressTwice(
    phone.getByRole("button", { name: t("preferences.sessions.end") }),
    "DELETE",
  );
  await walker.open({ at: "/admin/activity", scene: "admin-activity" });
  await walker.rest();
  await walker.pressTwice(page.getByRole("button", { name: t("admin.activity.verify") }), "POST");
});

// The tasks of the screens (UXQ-1.9, excellence test case 8): each done by pointer, in at most 3
// presses and in as many as `presses.json` holds, and by the keyboard alone. A task begins on the
// screen where what it changes is.
import type { Page } from "@playwright/test";

import type { TextOf } from "../base_components/gallery";
import { Keyboard, Pointer, type Hand } from "./hands";
import presses from "./presses.json" with { type: "json" };
import { expect, test, type Opening } from "./walker";

/** The most presses of a task by pointer. */
const MOST_PRESSES = 3;

/** A task: where it begins, what does it, and what a person sees once it is done. */
interface Task {
  readonly from: Opening;
  readonly steps: (hand: Hand, page: Page, t: TextOf) => Promise<void>;
  readonly done: (page: Page, t: TextOf) => Promise<void>;
}

/** The folder of the tasks on items. */
const SALES: Opening = { at: "/folders/f_sales", scene: "folders" };

/** Chooses `act` in the menu of the item `name`. */
async function fromMenu(hand: Hand, page: Page, t: TextOf, name: string, act: string) {
  await hand.press(page.getByRole("button", { name: t("item.menu", { name }) }).first());
  await hand.press(page.getByRole("menuitem", { name: act, exact: true }));
}

/** Expects what the last act said. */
async function said(page: Page, words: string): Promise<void> {
  await expect(page.locator("[data-part='act']")).toContainText(words);
}

/** The tasks. */
const TASKS: Readonly<Record<keyof typeof presses, Task>> = {
  "rename a dashboard": {
    from: SALES,
    steps: async (hand, page, t) => {
      await fromMenu(hand, page, t, "Budget review", t("item.rename"));
      const dialog = page.getByRole("dialog");
      await hand.type(dialog.getByRole("textbox"), "Budget of 2027");
      await hand.press(dialog.getByRole("button", { name: t("dialog.rename.confirm") }));
    },
    done: (page, t) => said(page, t("dialog.renamed", { name: "Budget of 2027" })),
  },
  "tag a dashboard": {
    from: SALES,
    steps: async (hand, page, t) => {
      await fromMenu(hand, page, t, "Budget review", t("item.tags"));
      const dialog = page.getByRole("dialog");
      await hand.type(dialog.getByRole("textbox"), "yearly");
      await hand.press(dialog.getByRole("button", { name: t("dialog.tags.save") }));
    },
    done: (page, t) => said(page, t("dialog.tags.saved", { name: "Budget review" })),
  },
  "move a dashboard": {
    from: SALES,
    steps: async (hand, page, t) => {
      await fromMenu(hand, page, t, "Budget review", t("item.move"));
      const dialog = page.getByRole("dialog");
      await hand.choose(dialog.getByRole("treeitem", { name: /^Mariana Rojas/u }));
      const confirm = dialog.getByRole("button", { name: t("dialog.move.confirm") });
      await expect(confirm).toBeEnabled();
      await hand.press(confirm);
    },
    done: (page, t) =>
      said(page, t("dialog.moved", { name: "Budget review", folder: "Mariana Rojas" })),
  },
  "share a folder with a group": {
    from: SALES,
    steps: async (hand, page, t) => {
      await fromMenu(hand, page, t, "North region", t("item.access"));
      const dialog = page.getByRole("dialog");
      const group = dialog.getByRole("textbox", { name: t("access.group") });
      await hand.type(group, "finance");
      await group.press("Enter");
      const confirm = dialog.getByRole("button", { name: t("dialog.access.confirm") });
      await expect(confirm).toBeEnabled();
      await hand.press(confirm);
    },
    done: (page, t) => said(page, t("dialog.access.saved", { name: "North region" })),
  },
  "delete a dashboard": {
    from: SALES,
    steps: async (hand, page, t) => {
      await fromMenu(hand, page, t, "Budget review", t("item.delete"));
      await hand.press(
        page.getByRole("dialog").getByRole("button", { name: t("dialog.delete.confirm") }),
      );
    },
    done: (page, t) => said(page, t("dialog.deleted", { name: "Budget review" })),
  },
  "recover a dashboard": {
    from: { at: "/trash", scene: "folders" },
    steps: async (hand, page, t) => {
      const row = page.getByRole("row").filter({ hasText: "Draft of the plan" });
      await hand.press(row.getByRole("button", { name: t("item.recover") }));
    },
    done: (page, t) => said(page, t("trash.recovered", { name: "Draft of the plan" })),
  },
  "create a folder": {
    from: SALES,
    steps: async (hand, page, t) => {
      await hand.press(page.getByRole("button", { name: t("folders.new_folder") }));
      const dialog = page.getByRole("dialog");
      await hand.type(dialog.getByRole("textbox"), "East region");
      await hand.press(dialog.getByRole("button", { name: t("dialog.folder.create") }));
    },
    done: (page, t) => said(page, t("dialog.folder.created", { name: "East region" })),
  },
  "end a session": {
    from: { at: "/preferences" },
    steps: async (hand, page, t) => {
      const phone = page
        .getByRole("listitem")
        .filter({ hasText: t("preferences.sessions.device.phone") });
      await hand.press(phone.getByRole("button", { name: t("preferences.sessions.end") }));
    },
    done: (page, t) => expect(page.getByText(t("preferences.sessions.ended"))).toBeVisible(),
  },
  "change the theme": {
    from: { at: "/preferences" },
    steps: async (hand, page, t) => {
      const theme = page.getByRole("radiogroup", { name: t("preferences.theme") });
      await hand.press(theme.getByRole("radio", { name: t("preferences.theme.dark") }));
    },
    done: (page) => expect(page.locator("html")).toHaveAttribute("data-theme", "dark"),
  },
  "add a favorite": {
    from: SALES,
    steps: async (hand, page, t) => {
      await fromMenu(hand, page, t, "Weekly report", t("item.favorite.add"));
    },
    done: (page, t) => said(page, t("item.favorite.added", { name: "Weekly report" })),
  },
  "find a dashboard": {
    from: { at: "/" },
    steps: async (hand, page, t) => {
      const field = page.getByRole("main").getByRole("searchbox", { name: t("search.label") });
      await hand.type(field, "budget");
      await field.press("Enter");
      await hand.press(page.getByRole("table").getByRole("link", { name: /Budget review/u }));
    },
    done: (page) => expect(page.getByRole("heading", { level: 1, name: "Sales" })).toBeVisible(),
  },
  "import a dashboard file": {
    from: SALES,
    steps: async (hand, page, t) => {
      await hand.press(page.getByRole("button", { name: t("folders.import") }));
      const dialog = page.getByRole("dialog");
      await dialog.locator("input[type='file']").setInputFiles({
        name: "sales.zip",
        mimeType: "application/zip",
        buffer: Buffer.from("{}"),
      });
      const confirm = dialog.getByRole("button", { name: t("dialog.import.confirm") });
      await expect(confirm).toBeEnabled();
      await hand.press(confirm);
    },
    done: (page, t) => said(page, t("dialog.imported", { name: "Imported dashboard" })),
  },
  "end the sessions of a person": {
    from: { at: "/admin/people", scene: "admin-people" },
    steps: async (hand, page, t) => {
      await fromMenu(hand, page, t, "Ana Ruiz", t("admin.people.sessions"));
      const phone = page
        .getByRole("dialog")
        .getByRole("listitem")
        .filter({ hasText: t("preferences.sessions.device.phone") });
      await hand.press(phone.getByRole("button", { name: t("preferences.sessions.end") }));
    },
    done: (page, t) => expect(page.getByText(t("preferences.sessions.ended"))).toBeVisible(),
  },
  "forget a person": {
    from: { at: "/admin/people", scene: "admin-people" },
    steps: async (hand, page, t) => {
      await fromMenu(hand, page, t, "Luis Peña", t("admin.people.forget"));
      await hand.press(
        page
          .getByRole("alertdialog")
          .getByRole("button", { name: t("admin.people.forget.confirm", { name: "Luis Peña" }) }),
      );
    },
    done: (page) => expect(page.getByRole("table").first().getByText("Luis Peña")).toHaveCount(0),
  },
  "reassign a personal folder": {
    from: { at: "/admin/folders" },
    steps: async (hand, page, t) => {
      await fromMenu(hand, page, t, "Ana Ruiz", t("admin.people.reassign"));
      const dialog = page.getByRole("dialog");
      await hand.choose(dialog.getByRole("checkbox", { name: "Luis Peña" }));
      await hand.press(
        dialog.getByRole("button", {
          name: t("admin.people.reassign.confirm", { name: "Luis Peña" }),
        }),
      );
    },
    done: (page) => expect(page.getByRole("dialog")).toBeHidden(),
  },
};

for (const name of Object.keys(TASKS) as (keyof typeof presses)[]) {
  const task = TASKS[name];
  const title = name.replaceAll(" ", "_");
  test(`uxq_1_9_test_case_8_${title}_by_pointer`, async ({ walker, page, t }) => {
    await walker.open(task.from);
    await walker.rest();
    const hand = new Pointer();
    await task.steps(hand, page, t);
    await task.done(page, t);
    expect(hand.presses).toBeLessThanOrEqual(MOST_PRESSES);
    expect(hand.presses).toBe(presses[name]);
  });

  test(`uxq_1_9_test_case_8_${title}_by_the_keyboard_alone`, async ({ walker, page, t }) => {
    await walker.open(task.from);
    await walker.rest();
    await task.steps(new Keyboard(page), page, t);
    await task.done(page, t);
  });
}

// @vitest-environment jsdom
// The dialogs of an item (NAV-19, ROL-3.7, ADM-1.3): what every dialog does, new folder, rename,
// tags, move and who can view, edit and manage with see before doing, delete and its Undo,
// import, and a dialog at 390 px; with the test cases of NAV-19 and NAV-16.5 they cover.
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, describe, expect, test } from "vitest";

import "../base_components/resize_observer";
import { FEEDBACK_DELAY } from "../../src/base_components";
import FolderView from "../../src/administration/folders/FolderView.svelte";
import { VisitView } from "../../src/administration/folders/visit.svelte";
import { ServerCalls, type FolderDocument } from "../../src/server_client/calls/index";
import { Library, entry, errorAnswer, folder } from "./library";
import { TestPorts, english, id } from "./ports.svelte";

/** The queries of a drawn screen: those of the whole document. */
type BoundQueries = typeof screen;

afterEach(() => {
  cleanup();
});

/** The library of these tests: Sales holds North and the entry Budget review. */
function sales(): Library {
  return new Library(
    [
      folder("f_sales", "Sales", ["view", "favorites", "folders", "create", "organize", "grant"], {
        parent: "f_company",
        grants: [{ group: "sales", level: "edit" }],
        effective: [
          { group: "sales", level: "edit", from: "f_sales" },
          { group: "everyone", level: "view", from: "f_company" },
        ],
      }),
      folder("f_company", "Company", ["view", "folders"]),
      folder("f_north", "North", ["view", "favorites", "folders", "create", "organize", "delete"], {
        parent: "f_sales",
      }),
    ],
    [
      entry("d_budget", "Budget review", "f_sales", ["view", "favorites", "organize", "delete"], {
        description: "The budget of the year.",
        tags: ["budget"],
      }),
    ],
  );
}

/** The folder `folderId` of `library`, as read. */
async function readFolder(library: Library, folderId: string): Promise<FolderDocument> {
  const called = await new ServerCalls(library.ports()).library().folder(id(folderId), "act");
  if (called.kind !== "document") {
    throw new Error(folderId);
  }
  return called.value;
}

/** Draws Folders with `folderId` open, `width` px wide. */
async function drawAt(library: Library, folderId: string, width = 1440) {
  globalThis.innerWidth = width;
  const test = new TestPorts(library);
  const view = render(FolderView, {
    props: {
      ports: test.ports,
      folder: await readFolder(library, folderId),
      visit: new VisitView(),
    },
  });
  return { view, test };
}

/** Chooses `act` in the menu of the row `name`, and gives the dialog it opens. */
async function dialogOf(view: BoundQueries, name: string, act: string): Promise<HTMLElement> {
  await view.findByText(name, { selector: "a, span" });
  await fireEvent.click(view.getByRole("button", { name: `Actions for ${name}` }));
  const menu = await view.findByRole("menu");
  await fireEvent.click(within(menu).getByRole("menuitem", { name: act }));
  return view.findByRole("dialog");
}

describe("what every dialog does (NAV-19.1, NAV-19.3)", () => {
  test("nav_19_1_the_test_case_10_rename_and_escape_sends_nothing", async () => {
    const library = sales();
    const { view } = await drawAt(library, "f_sales");
    const dialog = await dialogOf(screen, "Budget review", "Rename");
    expect(within(dialog).getByRole("heading").textContent).toContain("Rename Budget review");
    await fireEvent.keyDown(dialog, { key: "Escape" });
    await waitFor(() => expect(view.queryByRole("dialog")).toBeNull());
    expect(library.sent("POST", "/entries")).toEqual([]);
  });

  test("nav_19_3_the_test_case_10_a_name_taken_shows_its_text_under_the_name", async () => {
    const library = sales();
    library.refuse(
      (request) => request.path.endsWith("/acts"),
      () => takenAt("/name"),
    );
    const { view } = await drawAt(library, "f_sales");
    const dialog = await dialogOf(screen, "Budget review", "Rename");
    await fireEvent.input(within(dialog).getByRole("textbox", { name: /Name/ }), {
      target: { value: "Sales" },
    });
    await fireEvent.click(within(dialog).getByRole("button", { name: "Rename" }));
    await waitFor(() =>
      expect(dialog.textContent).toContain(english("error.lib_name_taken.title")),
    );
    const field = within(dialog).getByRole("textbox", { name: /Name/ });
    expect(field.getAttribute("aria-describedby")).not.toBeNull();
    expect(view.getByRole("dialog")).toBe(dialog);
  });

  test("nav_19_3_the_test_case_11_rename_of_an_entry_keeps_its_description", async () => {
    const library = sales();
    const { test } = await drawAt(library, "f_sales");
    const dialog = await dialogOf(screen, "Budget review", "Rename");
    const field = within(dialog).getByRole("textbox", { name: /Name/ });
    expect(field).toHaveProperty("value", "Budget review");
    await fireEvent.input(field, { target: { value: "Budget 2027" } });
    await fireEvent.click(within(dialog).getByRole("button", { name: "Rename" }));
    await waitFor(() => expect(test.said).toContain("Renamed to Budget 2027."));
    const sent = library.sent("POST", "/entries/d_budget/acts")[0]?.body;
    expect(sent).toMatchObject({
      request: "rename",
      name: "Budget 2027",
      description: "The budget of the year.",
    });
  });

  test("nav_19_1_a_refusal_because_the_item_changed_reads_it_again", async () => {
    const library = sales();
    library.refuse(
      (request) => request.path.endsWith("/acts"),
      () => errorAnswer("CYX_LIB_STATE_CHANGED", "conflict", 409),
      1,
    );
    await await drawAt(library, "f_sales");
    const dialog = await dialogOf(screen, "Budget review", "Rename");
    const reads = library.sent("GET", "/entries/d_budget").length;
    await fireEvent.click(within(dialog).getByRole("button", { name: "Rename" }));
    await waitFor(() => expect(library.sent("GET", "/entries/d_budget").length).toBe(reads + 1));
    expect(dialog.textContent).toContain(english("error.lib_state_changed.title"));
  });

  test("nav_16_5_the_test_case_9_a_rename_over_the_limit_shows_its_text_and_is_not_sent_again", async () => {
    const library = sales();
    library.refuse(
      (request) => request.path.endsWith("/acts"),
      () => errorAnswer("CYX_ADM_TOO_MANY_REQUESTS", "too_many_requests", 429, 3),
    );
    await await drawAt(library, "f_sales");
    const dialog = await dialogOf(screen, "Budget review", "Rename");
    await fireEvent.click(within(dialog).getByRole("button", { name: "Rename" }));
    await waitFor(() =>
      expect(dialog.textContent).toContain(english("error.adm_too_many_requests.title")),
    );
    expect(library.sent("POST", "/entries/d_budget/acts")).toHaveLength(1);
  });
});

/** An error `CYX_LIB_NAME_TAKEN` that names the member at `pointer`. */
function takenAt(pointer: string): Response {
  const body = {
    contract: "ceyx.error",
    contract_version: "1.0.0",
    code: "CYX_LIB_NAME_TAKEN",
    class: "conflict",
    source: "ceyx",
    message: "Taken.",
    location: { pointer },
    request_id: "0194c3d2-1a2b-7c3d-8e4f-5a6b7c8d9e04",
  };
  return new Response(JSON.stringify(body), {
    status: 409,
    headers: { "Content-Type": "application/json" },
  });
}

describe("new folder, tags and delete (NAV-19.2, NAV-19.4, NAV-19.8)", () => {
  test("nav_19_2_new_folder_sends_create_folder_in_the_open_folder_and_shows_it", async () => {
    const library = sales();
    const { view, test } = await drawAt(library, "f_sales");
    await view.findByText("Budget review");
    await fireEvent.click(view.getByRole("button", { name: "New folder" }));
    const dialog = await view.findByRole("dialog");
    expect(within(dialog).getByRole("heading").textContent).toContain("New folder in Sales");
    await fireEvent.input(within(dialog).getByRole("textbox", { name: /Name/ }), {
      target: { value: "South" },
    });
    await fireEvent.click(within(dialog).getByRole("button", { name: "Create the folder" }));
    await waitFor(() => expect(test.said).toContain("Folder South created."));
    expect(library.sent("POST", "/folders")[0]?.body).toMatchObject({
      name: "South",
      parent: "f_sales",
    });
    expect(await view.findByRole("link", { name: "South" })).toBeTruthy();
  });

  test("nav_19_1_while_the_act_is_sent_a_second_press_does_nothing", async () => {
    const library = sales();
    await await drawAt(library, "f_sales");
    const dialog = await dialogOf(screen, "Budget review", "Rename");
    library.held.add("/entries/d_budget/acts");
    const button = within(dialog).getByRole("button", { name: "Rename" });
    await fireEvent.click(button);
    await fireEvent.click(button);
    expect(library.sent("POST", "/entries/d_budget/acts")).toHaveLength(1);
    expect(button.getAttribute("aria-busy")).toBe("true");
  });

  test("nav_19_4_the_dialog_of_tags_marks_its_field_for_the_first_focus_while_it_can_be_used", async () => {
    const library = sales();
    library.entries[0] = { ...library.entries[0], tags: ["Budget"] };
    const { view } = await drawAt(library, "f_sales");
    const dialog = await dialogOf(screen, "Budget review", "Tags");
    expect(dialog.querySelector("[data-first-focus]")).toBe(
      within(dialog).getByRole("textbox", { name: /New tag/ }),
    );
    view.unmount();
    const tags = Array.from({ length: 20 }, (_, index) => `tag ${String(index)}`);
    library.entries[0] = { ...library.entries[0], tags };
    await drawAt(library, "f_sales");
    const full = await dialogOf(screen, "Budget review", "Tags");
    expect(full.querySelector("[data-first-focus]")).toBeNull();
  });

  test("nav_19_4_the_test_case_12_a_21st_tag_and_a_tag_of_another_case", async () => {
    const library = sales();
    const tags = Array.from({ length: 19 }, (_, index) => `tag ${String(index)}`);
    library.entries[0] = { ...library.entries[0], tags: ["Budget", ...tags] };
    const { test } = await drawAt(library, "f_sales");
    const dialog = await dialogOf(screen, "Budget review", "Tags");
    expect(within(dialog).getAllByRole("listitem")).toHaveLength(20);
    expect(
      within(dialog)
        .getByRole("textbox", { name: /New tag/ })
        .getAttribute("aria-disabled"),
    ).toBe("true");
    expect(dialog.textContent).toContain("An item has at most 20 tags.");
    await fireEvent.click(within(dialog).getByRole("button", { name: "Remove the tag tag 0" }));
    const field = within(dialog).getByRole("textbox", { name: /New tag/ });
    await fireEvent.input(field, { target: { value: "  budget " } });
    await fireEvent.click(within(dialog).getByRole("button", { name: "Add" }));
    expect(within(dialog).getAllByRole("listitem")).toHaveLength(19);
    await fireEvent.input(field, { target: { value: "  costs " } });
    await fireEvent.click(within(dialog).getByRole("button", { name: "Add" }));
    expect(within(dialog).getByText("costs")).toBeTruthy();
    await fireEvent.click(within(dialog).getByRole("button", { name: "Save the tags" }));
    await waitFor(() => expect(test.said).toContain("Tags of Budget review saved."));
    const sent = library.sent("POST", "/entries/d_budget/acts")[0]?.body["tags"];
    expect(sent).toEqual(["Budget", ...tags.slice(1), "costs"]);
  });

  test("nav_19_8_the_test_case_17_delete_of_a_folder_then_undo", async () => {
    const library = sales();
    const { view, test } = await drawAt(library, "f_sales");
    const dialog = await dialogOf(screen, "North", "Move to the trash bin");
    expect(dialog.textContent).toContain(english("dialog.delete.folder"));
    await fireEvent.click(within(dialog).getByRole("button", { name: "Move to the trash bin" }));
    await waitFor(() => expect(test.notices).toHaveLength(1));
    expect(library.sent("POST", "/folders/f_north/acts")[0]?.body["request"]).toBe("delete_folder");
    const notice = test.notices[0];
    expect(english(notice?.message ?? "common.error")).toBe("North moved to the trash bin.");
    if (notice?.action?.kind !== "button") {
      throw new Error("no Undo");
    }
    expect(english(notice.action.text)).toBe("Undo");
    notice.action.onPress();
    await waitFor(() =>
      expect(library.sent("POST", "/folders/f_north/acts")[1]?.body["request"]).toBe(
        "recover_folder",
      ),
    );
    await waitFor(() => expect(test.notices.at(-1)?.action?.kind).toBe("link"));
    expect(await view.findByRole("link", { name: "North" })).toBeTruthy();
  });
});

describe("move and access, with see before doing (NAV-19.5 to NAV-19.7, ROL-3.7, ADM-1.3)", () => {
  test("nav_19_5_nav_21_7_the_test_case_13_a_move_is_tried_by_itself_then_sent", async () => {
    const library = sales();
    library.preview = {
      contract: "ceyx.access_preview",
      contract_version: "1.0.0",
      act: "move",
      changes: [{ group: "finance", entry: "d_budget", after: "view" }],
    };
    const { test } = await drawAt(library, "f_sales");
    const dialog = await dialogOf(screen, "Budget review", "Move");
    const confirm = within(dialog).getByRole("button", { name: "Move here" });
    expect(confirm.getAttribute("aria-disabled")).toBe("true");
    await fireEvent.keyDown(within(dialog).getByRole("treeitem", { name: /^Company/ }), {
      key: "ArrowRight",
    });
    await fireEvent.click(within(dialog).getByRole("treeitem", { name: /^Sales/ }));
    expect(dialog.textContent).toContain("You cannot move it into this folder.");
    expect(confirm.getAttribute("aria-disabled")).toBe("true");
    await fireEvent.keyDown(within(dialog).getByRole("treeitem", { name: /^Sales/ }), {
      key: "ArrowRight",
    });
    await fireEvent.click(within(dialog).getByRole("treeitem", { name: /^North/ }));
    await waitFor(() => expect(dialog.textContent).toContain("1 group gains access"));
    expect(dialog.textContent).toContain("finance");
    expect(dialog.textContent).toContain("Can view");
    expect(library.sent("POST", "/entries/d_budget/acts")[0]?.body).toMatchObject({
      request: "move",
      try: true,
    });
    await fireEvent.click(within(dialog).getByRole("button", { name: "Move here" }));
    await waitFor(() => expect(test.said).toContain("Budget review moved to North."));
    const sent = library.sent("POST", "/entries/d_budget/acts")[1]?.body;
    expect(sent).toMatchObject({ request: "move", folder: "f_north" });
    expect(sent?.["try"]).toBeUndefined();
    expect(test.said).toContain("1 group gains access");
  });

  test("nav_19_5_the_test_case_14_a_folder_cannot_be_moved_into_itself_or_under_it", async () => {
    const library = sales();
    library.folders.push(folder("f_east", "East", ["view", "folders"], { parent: "f_north" }));
    await await drawAt(library, "f_sales");
    const dialog = await dialogOf(screen, "North", "Move");
    const names = within(dialog)
      .getAllByRole("treeitem")
      .map((item) => item.textContent?.trim());
    expect(names).toEqual(["Company"]);
    await fireEvent.keyDown(within(dialog).getByRole("treeitem", { name: /^Company/ }), {
      key: "ArrowRight",
    });
    const opened = within(dialog)
      .getAllByRole("treeitem")
      .map((item) => item.textContent?.trim());
    expect(opened).toEqual(["Company", "Sales"]);
  });

  test("nav_19_6_nav_21_7_the_test_case_15_each_change_asks_by_itself_what_it_changes", async () => {
    const library = sales();
    const { test } = await drawAt(library, "f_company", 900);
    const dialog = await dialogOf(screen, "Sales", "Who can view, edit and manage");
    expect(within(dialog).getByRole("table").textContent).toContain("From Company");
    expect(within(dialog).getByRole("table").textContent).toContain("This folder");
    await fireEvent.input(within(dialog).getByRole("textbox", { name: /Group/ }), {
      target: { value: "finance" },
    });
    await fireEvent.click(within(dialog).getByRole("button", { name: "Add the group" }));
    const apply = within(dialog).getByRole("button", { name: "Apply the change" });
    expect(apply.getAttribute("aria-disabled")).toBe("true");
    await waitFor(() => expect(apply.getAttribute("aria-disabled")).toBeNull());
    expect(dialog.textContent).toContain("No one gains or loses access.");
    await fireEvent.click(within(dialog).getByRole("button", { name: "Remove the group finance" }));
    expect(apply.getAttribute("aria-disabled")).toBe("true");
    await waitFor(() => expect(apply.getAttribute("aria-disabled")).toBeNull());
    await fireEvent.click(apply);
    await waitFor(() => expect(test.said).toContain("Access to Sales changed."));
    const sent = library.sent("POST", "/folders/f_sales/acts").map((each) => each.body["try"]);
    expect(sent).toEqual([true, true, undefined]);
  });

  test("nav_19_6_a_group_the_server_refuses_shows_its_text_under_the_field_and_no_name_adds_nothing", async () => {
    const library = sales();
    await drawAt(library, "f_company");
    const dialog = await dialogOf(screen, "Sales", "Who can view, edit and manage");
    const add = within(dialog).getByRole("button", { name: "Add the group" });
    await fireEvent.click(add);
    await new Promise((resolve) => setTimeout(resolve, FEEDBACK_DELAY * 2));
    expect(library.sent("POST", "/folders/f_sales/acts")).toHaveLength(0);
    library.refuse(
      (request) => request.path.endsWith("/acts"),
      () => takenAt("/grants/1/group"),
      1,
    );
    const field = within(dialog).getByRole("textbox", { name: /Group/ });
    await fireEvent.input(field, { target: { value: "finance" } });
    await fireEvent.click(add);
    await waitFor(() => expect(field.getAttribute("aria-invalid")).toBe("true"));
    expect(dialog.textContent).toContain(english("error.lib_name_taken.title"));
  });

  test("nav_21_7_a_change_of_grants_refused_because_the_folder_changed_is_tried_again", async () => {
    const library = sales();
    await drawAt(library, "f_company");
    const dialog = await dialogOf(screen, "Sales", "Who can view, edit and manage");
    await fireEvent.click(within(dialog).getByRole("button", { name: "Remove the group sales" }));
    const apply = within(dialog).getByRole("button", { name: "Apply the change" });
    await waitFor(() => expect(apply.getAttribute("aria-disabled")).toBeNull());
    library.refuse(
      (request) => request.path.endsWith("/acts"),
      () => errorAnswer("CYX_LIB_STATE_CHANGED", "conflict", 409),
      1,
    );
    await fireEvent.click(apply);
    await waitFor(() => expect(library.sent("POST", "/folders/f_sales/acts")).toHaveLength(3));
    expect(library.sent("POST", "/folders/f_sales/acts")[2]?.body["try"]).toBe(true);
  });

  test("nav_21_7_a_dialog_closed_while_its_item_is_read_again_sends_nothing_more", async () => {
    const library = sales();
    const { view } = await drawAt(library, "f_company");
    const dialog = await dialogOf(screen, "Sales", "Who can view, edit and manage");
    library.refuse(
      (request) => request.path.endsWith("/acts"),
      () => errorAnswer("CYX_LIB_STATE_CHANGED", "conflict", 409),
      1,
    );
    library.held.add("/folders/f_sales");
    const reads = library.sent("GET", "/folders/f_sales").length;
    await fireEvent.click(within(dialog).getByRole("button", { name: "Remove the group sales" }));
    await waitFor(() =>
      expect(library.sent("GET", "/folders/f_sales").length).toBeGreaterThan(reads),
    );
    await fireEvent.keyDown(dialog, { key: "Escape" });
    await waitFor(() => expect(view.queryByRole("dialog")).toBeNull());
    library.release();
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(library.sent("POST", "/folders/f_sales/acts")).toHaveLength(1);
  });

  test("rol_3_7_the_folder_screen_shows_who_can_view_edit_and_manage_and_from_where", async () => {
    const library = sales();
    await drawAt(library, "f_company");
    const dialog = await dialogOf(screen, "Sales", "Who can view, edit and manage");
    const table = within(dialog).getByRole("table");
    expect(
      within(table)
        .getAllByRole("columnheader")
        .map((each) => each.textContent?.trim()),
    ).toEqual(["Group", "Level", "From"]);
    const rows = within(table)
      .getAllByRole("row")
      .slice(1)
      .map((row) => row.textContent?.replace(/\s+/g, " ").trim());
    expect(rows).toEqual(["sales Can edit This folder", "everyone Can view From Company"]);
  });

  test("nav_19_6_at_100_grants_the_field_is_disabled", async () => {
    const library = sales();
    const grants = Array.from({ length: 100 }, (_, index) => ({
      group: `group_${String(index)}`,
      level: "view",
    }));
    library.folders[0] = { ...library.folders[0], grants };
    await await drawAt(library, "f_company");
    const dialog = await dialogOf(screen, "Sales", "Who can view, edit and manage");
    expect(
      within(dialog).getByRole("textbox", { name: /Group/ }).getAttribute("aria-disabled"),
    ).toBe("true");
    expect(dialog.textContent).toContain("A folder has at most 100 grants.");
  });
});

describe("what changes is seen without asking (NAV-21.7, navigation-depth test case 8)", () => {
  test("nav_21_7_the_test_case_8_three_folders_chosen_quickly_are_tried_once_the_last", async () => {
    const library = sales();
    library.folders.push(
      folder("f_east", "East", ["view", "folders", "organize"]),
      folder("f_west", "West", ["view", "folders", "organize"]),
      folder("f_south", "South", ["view", "folders", "organize"]),
    );
    await drawAt(library, "f_sales");
    const dialog = await dialogOf(screen, "Budget review", "Move");
    library.held.add("/entries/d_budget/acts");
    for (const name of ["East", "West", "South"]) {
      await fireEvent.click(within(dialog).getByRole("treeitem", { name }));
    }
    const confirm = within(dialog).getByRole("button", { name: "Move here" });
    await waitFor(() => expect(library.sent("POST", "/entries/d_budget/acts")).toHaveLength(1));
    expect(library.sent("POST", "/entries/d_budget/acts")[0]?.body).toMatchObject({
      folder: "f_south",
      try: true,
    });
    expect(confirm.getAttribute("aria-disabled")).toBe("true");
    library.release();
    await waitFor(() => expect(confirm.getAttribute("aria-disabled")).toBeNull());
    expect(library.sent("POST", "/entries/d_budget/acts")).toHaveLength(1);
  });

  test("nav_21_7_the_answer_to_an_earlier_choice_enables_nothing_and_closing_stops_the_wait", async () => {
    const library = sales();
    library.folders.push(
      folder("f_east", "East", ["view", "folders", "organize"]),
      folder("f_west", "West", ["view", "folders", "organize"]),
    );
    const { view } = await drawAt(library, "f_sales");
    const dialog = await dialogOf(screen, "Budget review", "Move");
    library.held.add("/entries/d_budget/acts");
    await fireEvent.click(within(dialog).getByRole("treeitem", { name: "East" }));
    await waitFor(() => expect(library.sent("POST", "/entries/d_budget/acts")).toHaveLength(1));
    await fireEvent.click(within(dialog).getByRole("treeitem", { name: "West" }));
    library.release();
    await new Promise((resolve) => setTimeout(resolve, 0));
    const confirm = within(dialog).getByRole("button", { name: "Move here" });
    expect(confirm.getAttribute("aria-disabled")).toBe("true");
    await fireEvent.keyDown(dialog, { key: "Escape" });
    await waitFor(() => expect(view.queryByRole("dialog")).toBeNull());
    await new Promise((resolve) => setTimeout(resolve, FEEDBACK_DELAY * 2));
    expect(library.sent("POST", "/entries/d_budget/acts")).toHaveLength(1);
  });

  test("nav_19_7_a_refusal_because_the_item_changed_reads_it_again_and_tries_once_more", async () => {
    const library = sales();
    library.folders.push(folder("f_east", "East", ["view", "folders", "organize"]));
    library.refuse(
      (request) => request.path.endsWith("/acts"),
      () => errorAnswer("CYX_LIB_STATE_CHANGED", "conflict", 409),
      3,
    );
    await drawAt(library, "f_sales");
    const dialog = await dialogOf(screen, "Budget review", "Move");
    const reads = library.sent("GET", "/entries/d_budget").length;
    await fireEvent.click(within(dialog).getByRole("treeitem", { name: "East" }));
    await waitFor(() =>
      expect(dialog.textContent).toContain(english("error.lib_state_changed.title")),
    );
    expect(library.sent("GET", "/entries/d_budget").length).toBe(reads + 1);
    expect(library.sent("POST", "/entries/d_budget/acts")).toHaveLength(2);
    await fireEvent.click(within(dialog).getByRole("treeitem", { name: "East" }));
    const confirm = within(dialog).getByRole("button", { name: "Move here" });
    await waitFor(() => expect(confirm.getAttribute("aria-disabled")).toBeNull());
    expect(library.sent("POST", "/entries/d_budget/acts")).toHaveLength(4);
  });

  test("nav_21_7_an_act_refused_because_the_item_changed_is_tried_again", async () => {
    const library = sales();
    library.folders.push(folder("f_east", "East", ["view", "folders", "organize"]));
    await drawAt(library, "f_sales");
    const dialog = await dialogOf(screen, "Budget review", "Move");
    await fireEvent.click(within(dialog).getByRole("treeitem", { name: "East" }));
    const confirm = within(dialog).getByRole("button", { name: "Move here" });
    await waitFor(() => expect(confirm.getAttribute("aria-disabled")).toBeNull());
    library.refuse(
      (request) => request.path.endsWith("/acts"),
      () => errorAnswer("CYX_LIB_STATE_CHANGED", "conflict", 409),
      1,
    );
    await fireEvent.click(confirm);
    await waitFor(() => expect(library.sent("POST", "/entries/d_budget/acts")).toHaveLength(3));
    expect(library.sent("POST", "/entries/d_budget/acts")[2]?.body["try"]).toBe(true);
    await waitFor(() => expect(confirm.getAttribute("aria-disabled")).toBeNull());
  });
});

describe("the preview, import and the phone (NAV-19.7, NAV-19.9, NAV-19.10)", () => {
  test("nav_19_9_the_test_case_18_import_into_a_folder_opens_the_place_of_the_new_entry", async () => {
    const library = sales();
    const { view, test } = await drawAt(library, "f_sales");
    await view.findByText("Budget review");
    await fireEvent.click(view.getByRole("button", { name: "Import" }));
    const dialog = await view.findByRole("dialog");
    expect(dialog.textContent).toContain("Into Sales");
    const confirm = within(dialog).getByRole("button", { name: "Import" });
    expect(confirm.getAttribute("aria-disabled")).toBe("true");
    const input = dialog.querySelector<HTMLInputElement>("input[type='file']");
    if (input === null) {
      throw new Error("no file input");
    }
    const file = new File([new Uint8Array([80, 75, 3, 4])], "budget.zip", {
      type: "application/zip",
    });
    await fireEvent.change(input, { target: { files: [file] } });
    await fireEvent.click(within(dialog).getByRole("button", { name: "Import" }));
    await waitFor(() => expect(test.opened).toEqual(["/folders/f_sales?item=d_imported"]));
    expect(test.said).toContain("Imported dashboard imported as a draft.");
    const sent = library.sent("POST", "/entries")[0];
    expect(sent?.query.get("way")).toBe("import");
    expect(sent?.query.get("folder")).toBe("f_sales");
  });

  test("nav_19_10_the_test_case_22_a_dialog_at_390_px_is_a_sheet", async () => {
    const library = sales();
    await await drawAt(library, "f_sales", 390);
    const dialog = await dialogOf(screen, "Budget review", "Rename");
    expect(dialog.closest("[data-sheet]")).not.toBeNull();
  });
});

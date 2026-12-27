// @vitest-environment jsdom
// What is left of the screens of folders and of Administration (NAV-15, NAV-18, NAV-19): Escape
// in every dialog, the acts of the cards, the keys of a row, the toolbar at 390 px, an act at the
// top, the grants and their preview at 390 px, an area not drawn in 0.3.0, and the small parts of
// the logic each screen leans on.
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, describe, expect, test } from "vitest";

import "../base_components/resize_observer";
import { Administration, type AdministrationPorts, type Area } from "../../src/administration";
import { ItemActions } from "../../src/administration/folders/actions.svelte";
import { ActRun } from "../../src/administration/folders/run.svelte";
import FolderView from "../../src/administration/folders/FolderView.svelte";
import { entryItem, folderItem, nothingToDo } from "../../src/administration/folders/items";
import { whenAct } from "../../src/administration/folders/menu";
import { asksForMenu, rowMenuButton } from "../../src/administration/folders/keys";
import { EveryonesFolders } from "../../src/administration/folders/everyone.svelte";
import { LibraryTree } from "../../src/administration/folders/library_tree.svelte";
import { FolderListing } from "../../src/administration/folders/listing.svelte";
import { mayMoveInto, previewNameOf } from "../../src/administration/folders/move";
import { datesIn } from "../../src/administration/folders/dates";
import { FolderNames } from "../../src/administration/folders/names.svelte";
import { readUpTo } from "../../src/administration/folders/paged.svelte";
import { sayPreview, shownPreview } from "../../src/administration/folders/preview";
import { touchedBy } from "../../src/administration/folders/touched";
import { trashDate } from "../../src/administration/folders/trash.svelte";
import { folderNameIn, folderTreeOf, whenChosen } from "../../src/administration/folders/tree";
import { VisitView } from "../../src/administration/folders/visit.svelte";
import { folderOfEntry, libraryActs } from "../../src/administration/library/library.svelte";
import { hrefOf } from "../../src/router";
import { ServerCalls, type Called } from "../../src/server_client/calls/index";
import { entryOf, folderOf, readFolder } from "./documents";
import { chooseIn, openedList } from "../base_components/select";
import { Library, PERSON, entry, errorAnswer, folder } from "./library";
import { TestPorts, english, id } from "./ports.svelte";

afterEach(async () => {
  cleanup();
  await new Promise((resolve) => setTimeout(resolve, 50));
});

/** Every may of an administrator. */
const ALL = ["view", "favorites", "folders", "create", "organize", "delete", "grant", "endorse"];

/** Sales, in Company, with North and the entry Budget review. */
function sales(): Library {
  return new Library(
    [
      folder("f_company", "Company", ALL),
      folder("f_sales", "Sales", ALL, {
        parent: "f_company",
        grants: [{ group: "sales", level: "edit" }],
        effective: [{ group: "sales", level: "edit", from: "f_sales" }],
      }),
      folder("f_north", "North", ALL, { parent: "f_sales" }),
    ],
    [entry("d_budget", "Budget review", "f_sales", ALL)],
  );
}

/** Draws Folders with `folderId` open, or at the top, `width` px wide. */
async function drawFolders(
  library: Library,
  folderId: string | undefined,
  width = 1440,
  visit = new VisitView(),
) {
  globalThis.innerWidth = width;
  const test = new TestPorts(library);
  const open = folderId === undefined ? undefined : await readFolder(library, folderId);
  render(FolderView, { props: { ports: test.ports, folder: open, visit } });
  return test;
}

/** Chooses `act` in the menu of the item `name`. */
async function choose(name: string, act: string): Promise<void> {
  await fireEvent.click(await screen.findByRole("button", { name: `Actions for ${name}` }));
  await fireEvent.click(await screen.findByRole("menuitem", { name: act }));
}

/** Presses Escape in the dialog open, and waits until it is closed. */
async function escape(): Promise<void> {
  const dialog = await screen.findByRole("dialog");
  await fireEvent.keyDown(dialog, { key: "Escape" });
  await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
}

describe("Escape closes every dialog (NAV-19.1)", () => {
  test("nav_19_1_escape_in_each_dialog_sends_nothing", async () => {
    const library = sales();
    await drawFolders(library, "f_company");
    await screen.findByText("Sales");
    for (const act of [
      "Rename",
      "Move",
      "Who can view, edit and manage",
      "Move to the trash bin",
    ]) {
      await choose("Sales", act);
      await escape();
    }
    for (const button of ["New folder", "Import"]) {
      await fireEvent.click(screen.getByRole("button", { name: button }));
      await escape();
    }
    cleanup();
    await drawFolders(library, "f_sales");
    await screen.findByText("Budget review");
    await choose("Budget review", "Tags");
    await escape();
    expect(library.received.filter((request) => request.method === "POST")).toEqual([]);
  });

  test("nav_15_3_escape_in_a_dialog_of_the_area_folders_and_an_endorsement_there", async () => {
    globalThis.innerWidth = 1440;
    const library = sales();
    const test = new TestPorts(library);
    const ports: AdministrationPorts = {
      ...test.ports,
      areas: ["folders"],
      areaHref: (area: Area) => hrefOf({ screen: "administration", area }),
      now: () => 0,
    };
    render(Administration, { props: { ports, area: "folders" } });
    await fireEvent.click(await screen.findByRole("button", { name: "Sales" }));
    await screen.findByText("Budget review");
    await choose("Budget review", "Rename");
    await escape();
    await choose("Budget review", "Mark as reviewed");
    await waitFor(() => expect(test.said).toContain("Budget review marked as reviewed."));
    await fireEvent.click(screen.getByRole("button", { name: "Last published" }));
    await waitFor(() =>
      expect(library.sent("GET", "/entries").at(-1)?.query.get("order")).toBe("changed"),
    );
  });
});

describe("the cards, the keys of a row and the toolbar (NAV-18.3, NAV-18.4, NAV-18.6)", () => {
  test("nav_18_4_the_menu_of_a_card_does_its_acts", async () => {
    const visit = new VisitView();
    visit.view = "cards";
    const test = await drawFolders(sales(), "f_sales", 1440, visit);
    await screen.findAllByRole("article");
    await choose("Budget review", "Add to favorites");
    await waitFor(() => expect(test.said).toContain("Budget review added to favorites."));
  });

  test("nav_18_4_other_keys_on_a_row_open_nothing", async () => {
    await drawFolders(sales(), "f_sales");
    const name = await screen.findByText("Budget review");
    await fireEvent.keyDown(name, { key: "F10" });
    await fireEvent.keyDown(name, { key: "Enter" });
    expect(screen.queryByRole("menu")).toBeNull();
    await fireEvent.keyDown(name, { key: "ContextMenu" });
    expect(await screen.findByRole("menu")).toBeTruthy();
    expect(asksForMenu({ key: "F10", shiftKey: true })).toBe(true);
    expect(asksForMenu({ key: "a", shiftKey: false })).toBe(false);
    const outside = new KeyboardEvent("keydown", { key: "ContextMenu" });
    expect(rowMenuButton(outside)).toBeUndefined();
    const lonely = document.createElement("span");
    document.body.append(lonely);
    lonely.dispatchEvent(new KeyboardEvent("keydown", { key: "ContextMenu", bubbles: true }));
    const event = new KeyboardEvent("keydown", { key: "ContextMenu" });
    Object.defineProperty(event, "target", { value: lonely });
    expect(rowMenuButton(event)).toBeUndefined();
  });

  test("nav_18_6_at_390_px_new_folder_and_import_are_icon_buttons", async () => {
    await drawFolders(sales(), "f_sales", 390);
    await screen.findByText("Budget review");
    await fireEvent.click(screen.getByRole("button", { name: "New folder" }));
    await escape();
    await fireEvent.click(screen.getByRole("button", { name: "Import" }));
    await escape();
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  test("nav_19_3_a_folder_at_the_top_renamed_reads_the_tree_again", async () => {
    const library = sales();
    const test = await drawFolders(library, undefined);
    await screen.findByText("Company", { selector: "a" });
    await choose("Company", "Rename");
    const dialog = await screen.findByRole("dialog");
    await fireEvent.input(within(dialog).getByRole("textbox", { name: /Name/ }), {
      target: { value: "Group" },
    });
    await fireEvent.click(within(dialog).getByRole("button", { name: "Rename" }));
    await waitFor(() => expect(test.said).toContain("Renamed to Group."));
    expect(await screen.findByRole("link", { name: "Group" })).toBeTruthy();
  });
});

describe("the grants and their preview (NAV-19.6, NAV-19.7, NAV-19.10)", () => {
  test("nav_19_10_at_390_px_the_group_with_its_level_under_it_and_levels_chosen", async () => {
    const library = sales();
    library.preview = {
      contract: "ceyx.access_preview",
      contract_version: "1.0.0",
      act: "set_grants",
      changes: [{ group: "sales", folder: "f_sales", before: "edit", after: "manage" }],
      changes_omitted: 3,
    };
    await drawFolders(library, "f_company", 390);
    await choose("Sales", "Who can view, edit and manage");
    const dialog = await screen.findByRole("dialog");
    const table = within(dialog).getByRole("table");
    expect(within(table).getAllByRole("columnheader")).toHaveLength(1);
    expect(table.textContent).toContain("Can edit");
    const [ownLevel] = within(dialog).getAllByRole("combobox", { name: /Level/ });
    library.refuse(
      (request) => request.path.endsWith("/acts"),
      () => errorAnswer("CYX_LIB_GROUP_UNKNOWN", "invalid_document", 400),
      1,
    );
    await chooseIn(ownLevel ?? dialog, "Can manage");
    await waitFor(() => expect(dialog.textContent).toContain("This group is not declared."));
    await chooseIn(ownLevel ?? dialog, "Can view");
    await chooseIn(ownLevel ?? dialog, "Can manage");
    await waitFor(() => expect(dialog.textContent).toContain("Can edit to Can manage"));
    expect(dialog.textContent).toContain("And 3 more changes not listed.");
    expect(library.sent("POST", "/folders/f_sales/acts")[0]?.body["grants"]).toEqual([
      { group: "sales", level: "manage" },
    ]);
  });

  test("nav_19_6_the_level_of_a_new_group_is_chosen_before_it_is_added", async () => {
    const library = sales();
    await drawFolders(library, "f_company");
    await choose("Sales", "Who can view, edit and manage");
    const dialog = await screen.findByRole("dialog");
    const newLevel = within(dialog).getAllByRole("combobox", { name: /Level/ }).at(-1);
    const list = await openedList(newLevel ?? dialog);
    await fireEvent.keyDown(list, { key: "ArrowDown" });
    await fireEvent.keyDown(list, { key: "Enter" });
    expect(newLevel?.textContent).toContain("Can edit");
    await fireEvent.input(within(dialog).getByRole("textbox", { name: /Group/ }), {
      target: { value: "audit" },
    });
    await fireEvent.click(within(dialog).getByRole("button", { name: "Add the group" }));
    await waitFor(() => expect(library.sent("POST", "/folders/f_sales/acts")).toHaveLength(1));
    expect(library.sent("POST", "/folders/f_sales/acts")[0]?.body["grants"]).toEqual([
      { group: "sales", level: "edit" },
      { group: "audit", level: "edit" },
    ]);
  });

  test("nav_19_7_a_move_whose_preview_changes_a_level", async () => {
    const library = sales();
    library.preview = {
      contract: "ceyx.access_preview",
      contract_version: "1.0.0",
      act: "move",
      changes: [{ group: "audit", entry: "d_budget", before: "view", after: "edit" }],
    };
    await drawFolders(library, "f_sales");
    await choose("Budget review", "Move");
    const dialog = await screen.findByRole("dialog");
    await fireEvent.click(within(dialog).getByRole("treeitem", { name: /^Company/ }));
    await waitFor(() => expect(dialog.textContent).toContain("Can view to Can edit"));
    expect(dialog.textContent).toContain("Budget review");
  });
});

describe("an area not drawn in 0.3.0 (NAV-15.1)", () => {
  test("nav_15_1_people_shows_its_frame_and_its_heading_only", () => {
    globalThis.innerWidth = 1440;
    const test = new TestPorts(sales());
    render(Administration, {
      props: {
        ports: {
          ...test.ports,
          areas: ["people"],
          areaHref: (area: Area) => `/admin/${area}`,
          now: () => 0,
        },
        area: "people",
      },
    });
    expect(screen.getByRole("heading", { level: 2 }).textContent?.trim()).toBe("People");
  });
});

describe("the small parts of the logic (NAV-18, NAV-19, NAV-20)", () => {
  test("nav_18_1_a_tree_chooses_only_its_folders_and_names_others_by_their_id", async () => {
    const sales = await folderOf("f_sales", "Sales", ["view", "folders"]);
    const tree = folderTreeOf([sales], PERSON);
    const chosen: string[] = [];
    whenChosen(tree, "f_sales", (folder) => chosen.push(folder.name));
    whenChosen(tree, "f_gone", (folder) => chosen.push(folder.name));
    expect(chosen).toEqual(["Sales"]);
    expect(folderNameIn(tree, "f_gone")).toBe("f_gone");
    expect(nothingToDo()).toBeUndefined();
    expect(new ItemActions(new TestPorts(new Library([])).ports, () => undefined).close()).toBe("");
    const acts: string[] = [];
    whenAct([{ value: "rename", text: "item.rename", icon: "pencil" }], "rename", (act) =>
      acts.push(act),
    );
    whenAct([{ value: "rename", text: "item.rename", icon: "pencil" }], "publish", (act) =>
      acts.push(act),
    );
    expect(acts).toEqual(["rename"]);
    const north = folderItem(await folderOf("f_north", "North", ["view"]));
    expect(mayMoveInto(north, sales)).toBe(true);
    const budget = entryItem(await entryOf("d_budget", "Budget review", "f_sales", ["view"]));
    const names = previewNameOf(tree, budget);
    expect([names("d_budget"), names("f_sales"), names("d_other")]).toEqual([
      "Budget review",
      "Sales",
      "d_other",
    ]);
  });

  test("nav_17_2_a_name_known_while_it_is_read_and_one_that_cannot_be_read", async () => {
    const library = new Library([folder("f_sales", "Sales", ["view"])]);
    library.refuse(
      (request) => request.path === "/folders/f_x",
      () => errorAnswer("CYX_LIB_NOT_ALLOWED", "not_allowed", 403),
    );
    const names = new FolderNames(new ServerCalls(library.ports()));
    expect(names.of(id("f_sales")).kind).toBe("reading");
    names.know(id("f_sales"), "Known");
    expect(names.of(id("f_x")).kind).toBe("reading");
    await new Promise((resolve) => setTimeout(resolve, 10));
    expect(names.of(id("f_sales"))).toEqual({ kind: "named", name: "Known" });
    expect(names.of(id("f_x"))).toEqual({ kind: "unknown" });
    expect(names.nameOrTop(undefined, "Top level")).toBe("Top level");
    expect(names.nameOrTop(id("f_x"), "Top level")).toBe("");
    expect(library.sent("GET", "/folders/f_sales")).toHaveLength(0);
    const late = new FolderNames(new ServerCalls(library.ports()));
    library.held.add("/folders/f_sales");
    late.of(id("f_sales"));
    await new Promise((resolve) => setTimeout(resolve, 0));
    late.know(id("f_sales"), "Known");
    library.release();
    await new Promise((resolve) => setTimeout(resolve, 10));
    expect(late.of(id("f_sales"))).toEqual({ kind: "named", name: "Known" });
  });

  test("nav_19_7_a_change_with_no_level_or_no_item_and_the_headings_said", () => {
    const shown = shownPreview(
      {
        contract: "ceyx.access_preview",
        contract_version: "1.0.0",
        act: "move",
        changes: [{ group: "x" }],
      },
      { nameOf: (each) => `[${each}]`, levelName: String, formats: "en-US" },
    );
    expect(shown.lists[0]?.rows[0]).toEqual({
      group: "x",
      name: "[]",
      levels: "access.level.view",
    });
    const said: unknown[] = [];
    sayPreview(shown, (text) => said.push(text));
    expect(said).toHaveLength(1);
    sayPreview(
      shownPreview(
        { contract: "ceyx.access_preview", contract_version: "1.0.0", act: "move", changes: [] },
        { nameOf: String, levelName: String, formats: "en-US" },
      ),
      (text) => said.push(text),
    );
    expect(said.at(-1)).toBe("preview.none");
    expect(english("preview.none")).toBe("No one gains or loses access.");
  });

  test("nav_19_1_a_run_sends_once_reads_the_item_again_by_default_and_needs_a_value", async () => {
    const run = new ActRun([]);
    let finish: (called: Called<number>) => void = () => undefined;
    const first = run.send(() => new Promise<Called<number>>((resolve) => (finish = resolve)));
    expect(await run.send(() => Promise.resolve({ kind: "document", value: 2 }))).toBeUndefined();
    finish({ kind: "document", value: 1 });
    expect(await first).toBe(1);
    const changed = await run.send(() =>
      Promise.resolve({
        kind: "error",
        status: 409,
        error: { error: { code: "CYX_LIB_STATE_CHANGED", request_id: "r" }, texts: undefined },
      } as unknown as Called<number>),
    );
    expect(changed).toBeUndefined();
    expect(run.refusal?.changed).toBe(true);
    expect(
      await run.sendWith(undefined, () => Promise.resolve({ kind: "document", value: 3 })),
    ).toBeUndefined();
  });

  test("nav_21_17_what_is_shown_is_read_again_in_as_many_pages_as_it_takes", async () => {
    const library = new Library(
      [],
      Array.from({ length: 300 }, (_, number) =>
        entry(`d_${String(number)}`, `Plan ${String(number)}`, "f_sales", ["view"]),
      ),
    );
    const calls = new ServerCalls(library.ports()).library();
    const read = await readUpTo(250, (page) =>
      calls.entries({ folder: id("f_sales"), order: "name", ...page }, "auto"),
    );
    expect(read?.items).toHaveLength(250);
    expect(read?.after).toBe("250");
    const limits = library.sent("GET", "/entries").map(({ query }) => query.get("limit"));
    expect(limits).toEqual(["200", "50"]);
  });

  test("nav_18_1_a_folder_moved_changes_the_folder_it_left_and_the_one_it_reached", async () => {
    const inSales = folderItem(await folderOf("f_north", "North", ALL, { parent: "f_sales" }));
    const inFinance = folderItem(await folderOf("f_north", "North", ALL, { parent: "f_fin" }));
    const texts = touchedBy(inSales, inFinance).map((each) => each?.text);
    expect(texts).toEqual(["f_sales", "f_fin"]);
    expect(touchedBy(inSales, inSales).map((each) => each?.text)).toEqual(["f_sales"]);
  });

  test("uxq_1_2_the_top_of_administration_is_drawn_once_every_folder_is_read", async () => {
    const { ports } = new TestPorts(sales());
    const everyone = new EveryonesFolders(ports);
    const top = new FolderListing(ports, undefined, everyone);
    expect(top.folders).toBeUndefined();
    await everyone.read();
    expect(top.folders?.map(({ name }) => name)).toEqual(["Company"]);
  });

  test("nav_18_3_the_top_has_no_entries_and_the_library_finds_the_folder_of_an_entry", async () => {
    const library = sales();
    const { ports } = new TestPorts(library);
    const listing = new FolderListing(ports, undefined, new LibraryTree(ports.calls, PERSON));
    await listing.entries.load();
    expect(library.sent("GET", "/entries")[0]?.query.has("folder")).toBe(false);
    const budget = await entryOf("d_budget", "Budget review", "f_sales", ["view"]);
    expect(folderOfEntry(budget)?.text).toBe("f_sales");
    const { folder: _left, ...loose } = budget;
    expect(_left?.text).toBe("f_sales");
    expect(folderOfEntry(loose)).toBeUndefined();
    expect(libraryActs(loose, "all", () => "/folders")).toEqual([]);
    expect(libraryActs(budget, "trash", (each) => `/folders/${each.text}`)).toEqual([
      { href: "/folders/f_sales", text: "admin.library.open_folder", icon: "folder" },
      { value: "recover", text: "admin.library.recover", icon: "undo-2" },
    ]);
    expect(trashDate(entryItem(budget), "until", datesIn("en-US"))).toBe("");
  });
});

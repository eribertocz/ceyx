// @vitest-environment jsdom
// Folders (NAV-18, NAV-16.3, NAV-12.3): the tree, the open folder, its list in pages, the menu of
// an item, the states, and the test cases of NAV-18 that a test in jsdom can show.
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, describe, expect, test, vi } from "vitest";

import "../base_components/resize_observer";
import FolderView from "../../src/administration/folders/FolderView.svelte";
import { VisitView } from "../../src/administration/folders/visit.svelte";
import type { FolderDocument } from "../../src/server_client/calls/index";
import { ServerCalls } from "../../src/server_client/calls/index";
import { Library, entry, errorAnswer, folder } from "./library";
import { TestPorts, id } from "./ports.svelte";

/** The queries of a drawn screen: those of the whole document. */
type BoundQueries = typeof screen;

afterEach(() => {
  cleanup();
});

/** The folder `name` of `library`, as the address read it. */
async function readFolder(library: Library, folderId: string): Promise<FolderDocument> {
  const called = await new ServerCalls(library.ports()).library().folder(id(folderId), "act");
  if (called.kind !== "document") {
    throw new Error(`no folder ${folderId}`);
  }
  return called.value;
}

/** A library with a personal folder and two shared folders, Sales holding North and Retail. */
function threeLevels(): Library {
  return new Library(
    [
      folder("p_own", "Mariana Rojas", [
        "view",
        "favorites",
        "create",
        "organize",
        "delete",
        "folders",
      ]),
      folder("f_finance", "Finance", ["view", "favorites"]),
      folder("p_other", "Someone else", ["view"], {
        owner: { issuer: "https://identity.example.invalid", subject: "person-2" },
      }),
      folder("f_sales", "Sales", ["view", "favorites", "folders", "create", "organize", "grant"]),
      folder("f_north", "North", ["view", "favorites", "folders", "create"], { parent: "f_sales" }),
      folder("f_retail", "Retail", ["view", "favorites", "create", "organize"], {
        parent: "f_north",
      }),
    ],
    [entry("d_budget", "Budget review", "f_retail", ["view", "favorites", "organize", "delete"])],
  );
}

/** A library that answers only the first page of its folders: a level is known once it is read. */
class SlowLibrary extends Library {
  override fetch(url: string, init: RequestInit): Promise<Response> {
    const { pathname, searchParams } = new URL(url, "https://library.invalid");
    const isLater = searchParams.has("after") && !searchParams.has("parent");
    return pathname.endsWith("/folders") && isLater
      ? new Promise(() => undefined)
      : super.fetch(url, init);
  }
}

/** A slow library, with more folders than a page holds. */
function notWhole(): Library {
  return new SlowLibrary([
    folder("f_finance", "Finance", ["view", "folders"]),
    folder("p_own", "Mariana Rojas", ["view"]),
    folder("f_north", "North", ["view", "organize"], { parent: "f_sales" }),
    folder("f_sales", "Sales", ["view", "folders"]),
    folder("f_taxes", "Taxes", ["view", "folders"], { parent: "f_finance" }),
    ...Array.from({ length: 200 }, (_, number) =>
      folder(`f_under_${String(number)}`, `Under ${String(number)}`, ["view"], {
        parent: "f_taxes",
      }),
    ),
  ]);
}

/** Draws Folders at 1 440 px with `folderId` open. */
async function drawAt(library: Library, folderId: string | undefined, width = 1440) {
  globalThis.innerWidth = width;
  const test = new TestPorts(library);
  const open = folderId === undefined ? undefined : await readFolder(library, folderId);
  const view = render(FolderView, {
    props: { ports: test.ports, folder: open, visit: new VisitView() },
  });
  return { view, test };
}

describe("the tree (NAV-18.1)", () => {
  test("nav_18_1_the_test_case_1_the_personal_folder_first_then_the_shared_by_name", async () => {
    const { view } = await drawAt(threeLevels(), undefined);
    const tree = await view.findByRole("tree", { name: "Folder tree" });
    const top = within(tree)
      .getAllByRole("treeitem")
      .filter((item) => item.getAttribute("aria-level") === "1")
      .map((item) => item.textContent?.trim());
    expect(top).toEqual(["Mariana Rojas", "Finance", "Sales"]);
    expect(tree.textContent).not.toContain("Someone else");
  });
});

/** The rows drawn of the list of the open folder, by their text. */
function rowTexts(view: BoundQueries): string[] {
  const table = view.getByRole("table");
  return [...table.querySelectorAll("[role='row'][aria-rowindex]")].map(
    (row) =>
      row.querySelector("[role='cell'] a, [role='cell'] [data-item]")?.textContent?.trim() ?? "",
  );
}

/** Opens the menu of the row named `name` and gives its items. */
async function openMenuOf(view: BoundQueries, name: string): Promise<HTMLElement[]> {
  await fireEvent.click(view.getByRole("button", { name: `Actions for ${name}` }));
  const menu = await view.findByRole("menu");
  return within(menu).getAllByRole("menuitem");
}

describe("the tree and the open folder (NAV-18.1, NAV-18.2)", () => {
  test("nav_18_1_the_test_case_2_a_folder_three_levels_down_has_its_ancestors_expanded", async () => {
    const library = threeLevels();
    const { view } = await drawAt(library, "f_retail");
    const retail = await view.findByRole("treeitem", { name: /^Retail/ });
    expect(retail.getAttribute("aria-selected")).toBe("true");
    for (const name of ["Sales", "North"]) {
      expect(
        view.getByRole("treeitem", { name: new RegExp(`^${name}`) }).getAttribute("aria-expanded"),
      ).toBe("true");
    }
    const reads = library.sent("GET", "/folders").length;
    const finance = view.getByRole("treeitem", { name: /^Finance/ });
    await fireEvent.keyDown(finance, { key: "ArrowRight" });
    expect(library.sent("GET", "/folders")).toHaveLength(reads);
  });

  test("nav_18_1_the_test_case_3_under_1024_px_no_tree_its_folders_first_and_the_breadcrumb", async () => {
    const { view: medium, test } = await drawAt(threeLevels(), "f_sales", 900);
    await waitFor(() => expect(rowTexts(screen)[0]).toContain("North"));
    expect(medium.queryByRole("tree")).toBeNull();
    // From 640 px the path is that of the top bar (NAV-21.1).
    expect(medium.queryByRole("navigation", { name: "Folder path" })).toBeNull();
    expect(test.paths.at(-1)).toEqual(["Dashboards", "Sales"]);
    cleanup();
    const { view } = await drawAt(threeLevels(), "f_sales", 390);
    await waitFor(() => expect(rowTexts(screen)[0]).toContain("North"));
    const crumbs = view.getByRole("navigation", { name: "Folder path" });
    expect(within(crumbs).getByRole("link", { name: "Dashboards" }).getAttribute("href")).toBe(
      "/folders",
    );
  });

  test("nav_18_1_a_level_not_read_yet_is_asked_for_when_it_opens_there_and_in_move", async () => {
    const library = notWhole();
    const { view } = await drawAt(library, "f_sales");
    const levels = (): (string | null)[] =>
      library.sent("GET", "/folders").map(({ query }) => query.get("parent"));
    const tree = await view.findByRole("tree");
    await fireEvent.keyDown(within(tree).getByRole("treeitem", { name: /^Finance/u }), {
      key: "ArrowRight",
    });
    await within(tree).findByRole("treeitem", { name: /^Taxes/u });
    expect(levels()).toContain("f_finance");
    expect(levels()).not.toContain("f_taxes");
    await fireEvent.click(await view.findByRole("button", { name: "Actions for North" }));
    await fireEvent.click(await view.findByRole("menuitem", { name: "Move" }));
    const dialog = await view.findByRole("dialog");
    for (const name of [/^Finance/u, /^Taxes/u]) {
      await fireEvent.keyDown(await within(dialog).findByRole("treeitem", { name }), {
        key: "ArrowRight",
      });
    }
    await waitFor(() => expect(levels()).toContain("f_taxes"));
  });

  test("nav_18_2_the_h1_is_the_open_folder_or_folders_at_the_top", async () => {
    const first = await drawAt(threeLevels(), "f_north");
    expect(first.view.getByRole("heading", { level: 1 }).textContent?.trim()).toBe("North");
    cleanup();
    const top = await drawAt(threeLevels(), undefined);
    expect(top.view.getByRole("heading", { level: 1 }).textContent?.trim()).toBe("Dashboards");
  });

  test("nav_18_2_the_test_case_4_a_folder_the_person_may_only_view", async () => {
    const library = threeLevels();
    library.entries.push(entry("d_view", "Plan", "f_finance", ["view", "favorites"]));
    const { view } = await drawAt(library, "f_finance");
    await view.findByText("Plan");
    expect(view.queryByRole("button", { name: "New folder" })).toBeNull();
    expect(view.queryByRole("button", { name: "Import" })).toBeNull();
    const items = await openMenuOf(screen, "Plan");
    expect(items.map((item) => item.textContent?.trim())).toEqual([
      "Add to favorites",
      "Pin to the side bar",
    ]);
  });

  test("nav_18_2_the_trash_link_is_for_a_person_whose_capabilities_hold_delete", async () => {
    const { view } = await drawAt(threeLevels(), "f_sales");
    expect((await view.findByRole("link", { name: "Trash bin" })).getAttribute("href")).toBe(
      "/trash",
    );
    cleanup();
    globalThis.innerWidth = 1440;
    const library = threeLevels();
    const test = new TestPorts(library, ["view"]);
    const reader = render(FolderView, {
      props: {
        ports: test.ports,
        folder: await readFolder(library, "f_sales"),
        visit: new VisitView(),
      },
    });
    await reader.findByRole("tree");
    expect(reader.queryByRole("link", { name: "Trash bin" })).toBeNull();
  });
});

describe("the list in pages (NAV-18.3, NAV-12.3)", () => {
  test("nav_18_3_the_test_case_5_60_entries_give_50_rows_then_load_more_with_no_history_step", async () => {
    const library = threeLevels();
    library.entries = Array.from({ length: 60 }, (_, index) =>
      entry(
        `d_${String(index).padStart(2, "0")}`,
        `Report ${String(index).padStart(2, "0")}`,
        "f_finance",
        ["view"],
      ),
    );
    const { view, test } = await drawAt(library, "f_finance");
    const count = () =>
      view.getByRole("table", { name: "Contents of Finance" }).getAttribute("aria-rowcount");
    await waitFor(() => expect(count()).toBe("50"));
    await fireEvent.click(view.getByRole("button", { name: "Load 50 more" }));
    await waitFor(() => expect(count()).toBe("60"));
    expect(view.queryByRole("button", { name: /^Load/ })).toBeNull();
    expect(test.opened).toEqual([]);
    await waitFor(() => expect(test.said).toContain("10 more loaded"));
  });

  test("nav_18_3_the_test_case_6_sorting_by_last_published_asks_changed_and_folders_stay_first", async () => {
    const library = threeLevels();
    library.entries.push(
      entry("d_a", "Alpha", "f_sales", ["view"]),
      entry("d_b", "Beta", "f_sales", ["view"]),
    );
    const { view, test } = await drawAt(library, "f_sales");
    await view.findByText("Alpha");
    await fireEvent.click(view.getByRole("button", { name: "Last published" }));
    await waitFor(() =>
      expect(library.sent("GET", "/entries").at(-1)?.query.get("order")).toBe("changed"),
    );
    await waitFor(() => expect(rowTexts(screen)).toEqual(["North", "Beta", "Alpha"]));
    expect(test.opened).toEqual([]);
  });

  test("nav_18_3_the_test_case_7_an_endorsed_entry_shows_reviewed_with_its_icon", async () => {
    const library = threeLevels();
    library.entries.push(
      entry("d_ok", "Checked", "f_sales", ["view"], {
        endorsed: {
          by: { issuer: "https://identity.example.invalid", subject: "person-2" },
          at: "2026-12-01T09:00:00Z",
        },
      }),
    );
    const { view } = await drawAt(library, "f_sales");
    await view.findByText("Checked");
    const row = view.getByText("Checked").closest("[role='row']");
    expect(row?.textContent).toContain("Reviewed");
    expect(row?.querySelector("[data-icon='badge-check']")).not.toBeNull();
  });

  test("nav_18_3_beside_the_tree_with_little_room_the_kind_stands_under_the_name", async () => {
    const room = vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(500);
    const library = threeLevels();
    library.entries.push(entry("d_a", "Alpha", "f_sales", ["view"]));
    const { view } = await drawAt(library, "f_sales", 1024);
    const name = await view.findByText("Alpha");
    const headers = view.getAllByRole("columnheader").map((each) => each.textContent?.trim());
    expect(headers).toEqual(["Name", "Last published", "Reviewed"]);
    expect(name.closest(".ceyx-stack")?.textContent).toContain("Dashboard");
    room.mockRestore();
  });

  test("nav_18_3_a_list_answered_after_its_screen_left_draws_nothing", async () => {
    const observed = vi.fn<() => void>();
    vi.stubGlobal(
      "ResizeObserver",
      class {
        observe = observed;
        unobserve(): void {}
        disconnect(): void {}
      },
    );
    const { view } = await drawAt(threeLevels(), "f_sales");
    view.unmount();
    observed.mockClear();
    await new Promise((resolve) => setTimeout(resolve, 50));
    expect(observed).not.toHaveBeenCalled();
    expect(document.querySelector("[role='row']")).toBeNull();
    vi.unstubAllGlobals();
  });

  test("nav_18_3_the_name_of_a_folder_is_a_link_and_of_an_entry_text_never_published", async () => {
    const library = threeLevels();
    library.entries.push(entry("d_a", "Alpha", "f_sales", ["view"]));
    const { view } = await drawAt(library, "f_sales");
    await view.findByText("Alpha");
    expect(view.getByRole("link", { name: "North" }).getAttribute("href")).toBe("/folders/f_north");
    expect(view.queryByRole("link", { name: "Alpha" })).toBeNull();
    expect(view.getByText("Alpha").closest("[role='row']")?.textContent).toContain("Not published");
  });

  test("nav_18_3_an_empty_folder_shows_its_line_and_import_when_it_may_create", async () => {
    const { view } = await drawAt(threeLevels(), "f_retail");
    await waitFor(() => expect(view.queryByText("Budget review")).not.toBeNull());
    cleanup();
    const library = threeLevels();
    library.entries = [];
    const empty = await drawAt(library, "f_retail");
    const line = await empty.view.findByText("This folder is empty.");
    expect(line.closest("[data-state='error']")).toBeNull();
    expect(empty.view.getAllByRole("button", { name: "Import" }).length).toBe(2);
  });

  test("nav_18_3_a_library_without_folders_offers_no_import", async () => {
    const { view } = await drawAt(new Library([]), undefined);
    await view.findByText("This folder is empty.");
    expect(view.queryByRole("button", { name: "Import" })).toBeNull();
  });

  test("nav_12_3_choosing_cards_draws_the_items_as_cards_for_the_visit", async () => {
    const library = threeLevels();
    const visit = new VisitView();
    globalThis.innerWidth = 1440;
    const test = new TestPorts(library);
    const view = render(FolderView, {
      props: { ports: test.ports, folder: await readFolder(library, "f_north"), visit },
    });
    await view.findByRole("table");
    await fireEvent.click(view.getByRole("radio", { name: "Cards" }));
    await waitFor(() => expect(view.getAllByRole("article").length).toBe(1));
    expect(visit.view).toBe("cards");
    expect(test.opened).toEqual([]);
  });
});

describe("the menu of an item (NAV-18.4)", () => {
  test("nav_18_4_its_items_in_their_order_with_separators", async () => {
    const library = threeLevels();
    library.entries.push(
      entry("d_all", "All", "f_sales", ["view", "favorites", "organize", "endorse", "delete"]),
    );
    const { view } = await drawAt(library, "f_sales");
    await view.findByText("All");
    await fireEvent.click(view.getByRole("button", { name: "Actions for All" }));
    const menu = await view.findByRole("menu");
    const order = [...menu.querySelectorAll("[role='separator'], [role='menuitem']")].map(
      (element) =>
        element.getAttribute("role") === "separator" ? "|" : (element.textContent ?? "").trim(),
    );
    expect(order).toEqual([
      "Add to favorites",
      "Pin to the side bar",
      "|",
      "Rename",
      "Tags",
      "Move",
      "Mark as reviewed",
      "|",
      "Move to the trash bin",
    ]);
  });

  test("nav_18_4_a_shared_folder_whose_may_holds_grant_offers_who_can_view", async () => {
    const { view } = await drawAt(threeLevels(), undefined, 900);
    await view.findByText("Sales");
    const items = await openMenuOf(screen, "Sales");
    expect(items.map((item) => item.textContent?.trim())).toContain(
      "Who can view, edit and manage",
    );
  });

  test("nav_18_4_the_test_case_8_with_20_pinned_pin_is_disabled_with_its_tooltip", async () => {
    const { view, test } = await drawAt(threeLevels(), "f_retail");
    test.pinned = Array.from({ length: 20 }, (_, index) => id(`f_pin_${String(index)}`));
    await view.findByText("Budget review");
    const items = await openMenuOf(screen, "Budget review");
    const pin = items.find((item) => item.textContent?.trim() === "Pin to the side bar");
    expect(pin?.getAttribute("aria-disabled")).toBe("true");
    expect(
      document.getElementById(pin?.getAttribute("aria-describedby") ?? "")?.textContent,
    ).toContain("You can pin up to 20 items. Unpin one first.");
  });

  test("nav_18_4_the_test_case_9_add_to_favorites_sends_the_whole_list_and_says_it", async () => {
    const { view, test } = await drawAt(threeLevels(), "f_retail");
    test.favorites = [id("f_sales")];
    await view.findByText("Budget review");
    const items = await openMenuOf(screen, "Budget review");
    const add = items.find((item) => item.textContent?.trim() === "Add to favorites");
    if (add === undefined) {
      throw new Error("no favorite");
    }
    await fireEvent.click(add);
    await waitFor(() => expect(test.changes).toHaveLength(1));
    expect(test.changes[0]?.favorites?.map((each) => each.text)).toEqual(["f_sales", "d_budget"]);
    expect(test.said).toContain("Budget review added to favorites.");
  });

  test("nav_18_4_mark_as_reviewed_sends_its_act_at_once_and_says_it", async () => {
    const library = threeLevels();
    library.entries.push(entry("d_all", "All", "f_sales", ["view", "endorse"]));
    const { view, test } = await drawAt(library, "f_sales");
    await view.findByText("All");
    const items = await openMenuOf(screen, "All");
    const endorse = items.find((item) => item.textContent?.trim() === "Mark as reviewed");
    if (endorse === undefined) {
      throw new Error("no endorse");
    }
    await fireEvent.click(endorse);
    await waitFor(() => expect(test.said).toContain("All marked as reviewed."));
    expect(library.sent("POST", "/entries/d_all/acts")[0]?.body["request"]).toBe("endorse");
  });

  test("nav_18_4_shift_f10_on_a_row_opens_its_menu", async () => {
    const { view } = await drawAt(threeLevels(), "f_retail");
    const name = await view.findByText("Budget review");
    await fireEvent.keyDown(name, { key: "F10", shiftKey: true });
    expect(await view.findByRole("menu")).toBeTruthy();
  });
});

describe("the states of Folders (NAV-18.5, NAV-18.7)", () => {
  test("nav_18_5_a_failed_tree_shows_retry_in_its_place_and_the_list_stays_usable", async () => {
    const library = threeLevels();
    library.refuse(
      (request) => request.path === "/folders",
      () => "network",
      1,
    );
    const { view } = await drawAt(library, "f_retail");
    const retry = await view.findByRole("button", { name: "Retry" });
    expect(retry.closest("[data-state='error']")?.textContent).toContain(
      "The connection was lost.",
    );
    expect(await view.findByText("Budget review")).toBeTruthy();
    await fireEvent.click(retry);
    expect(await view.findByRole("tree")).toBeTruthy();
  });

  test("nav_18_5_under_1024_px_a_failed_tree_shows_retry_above_the_list", async () => {
    const library = threeLevels();
    library.refuse(
      (request) => request.path === "/folders",
      () => "network",
      1,
    );
    await drawAt(library, "f_sales", 900);
    await fireEvent.click(await screen.findByRole("button", { name: "Retry" }));
    await waitFor(() => expect(rowTexts(screen)[0]).toContain("North"));
  });

  test("nav_18_5_a_failed_list_shows_its_code_and_request_identifier", async () => {
    const library = threeLevels();
    library.refuse(
      (request) => request.path === "/entries",
      () => errorAnswer("CYX_LIB_NOT_ALLOWED", "not_allowed", 403),
    );
    const { view } = await drawAt(library, "f_retail");
    const state = await waitFor(() => {
      const found = view.container.querySelector(".main [data-state='error']");
      expect(found).not.toBeNull();
      return found;
    });
    expect(state?.textContent).toContain("Request identifier:");
    expect(
      within(state as HTMLElement).getByText("0194c3d2-1a2b-7c3d-8e4f-5a6b7c8d9e03"),
    ).toBeTruthy();
    expect(await view.findByRole("tree")).toBeTruthy();
  });

  test("nav_18_7_opening_a_folder_moves_the_focus_to_its_h1", async () => {
    const { view } = await drawAt(threeLevels(), "f_north");
    const heading = view.getByRole("heading", { level: 1 });
    await waitFor(() => expect(document.activeElement).toBe(heading));
  });
});

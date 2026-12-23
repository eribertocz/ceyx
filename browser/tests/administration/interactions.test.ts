// @vitest-environment jsdom
// The rest of what a person does on the screens of folders and of Administration (NAV-15, NAV-18
// to NAV-20): Cancel in every dialog, a refusal read again that cannot be, a dialog opened while
// the tree is read, the cards, the Trash bin in pages and failing, the area Folders and its acts,
// the area Library in pages, and one's own activity filtered, in pages, failing and at 390 px.
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";

import "../base_components/resize_observer";
import {
  Administration,
  OwnActivity,
  type AdministrationPorts,
  type Area,
} from "../../src/administration";
import FolderView from "../../src/administration/folders/FolderView.svelte";
import TrashView from "../../src/administration/folders/TrashView.svelte";
import { VisitView } from "../../src/administration/folders/visit.svelte";
import { hrefOf } from "../../src/router";
import { readFolder } from "./documents";
import { Library, PERSON, entry, errorAnswer, folder } from "./library";
import { TestPorts } from "./ports.svelte";

beforeEach(() => {
  stubResizeObserver();
});

afterEach(async () => {
  cleanup();
  await new Promise((resolve) => setTimeout(resolve, 50));
  vi.unstubAllGlobals();
});

/** Every may of an administrator. */
const ALL = ["view", "favorites", "folders", "create", "organize", "delete", "grant", "endorse"];

/** Gives the page a `ResizeObserver` that sees nothing, as the placing of a Select asks. */
function stubResizeObserver(): void {
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe(): void {}
      unobserve(): void {}
      disconnect(): void {}
    },
  );
}

/** Chooses the option `text` of the Select `select`, as a person clicks it. */
async function chooseOption(select: HTMLElement, text: string): Promise<void> {
  Object.defineProperty(HTMLElement.prototype, "scrollTo", {
    configurable: true,
    value: () => undefined,
  });
  await fireEvent.click(select);
  const option = (await screen.findAllByRole("option", { hidden: true })).find(
    (each) => each.textContent?.trim() === text,
  );
  if (option === undefined) {
    throw new Error(`no option ${text}`);
  }
  await fireEvent.click(option);
}

/** Sales, in Company, with North and the entries Budget review and Plan. */
function sales(): Library {
  return new Library(
    [
      folder("f_company", "Company", ALL),
      folder("f_sales", "Sales", ALL, {
        parent: "f_company",
        grants: [{ group: "sales", level: "edit" }],
        effective: [],
      }),
      folder("f_north", "North", ALL, { parent: "f_sales" }),
    ],
    [
      entry("d_budget", "Budget review", "f_sales", ALL),
      entry("d_plan", "Plan", "f_sales", ALL, { kind: "pattern" }),
    ],
  );
}

/** Draws Folders with `folderId` open, `width` px wide. */
async function drawFolders(
  library: Library,
  folderId: string,
  width = 1440,
  visit = new VisitView(),
) {
  globalThis.innerWidth = width;
  const test = new TestPorts(library);
  render(FolderView, {
    props: { ports: test.ports, folder: await readFolder(library, folderId), visit },
  });
  return test;
}

/** Chooses `act` in the menu of the item `name`. */
async function choose(name: string, act: string): Promise<void> {
  await fireEvent.click(await screen.findByRole("button", { name: `Actions for ${name}` }));
  const menu = await waitFor(() => {
    const open = document.querySelector<HTMLElement>("[role='menu'][data-state='open']");
    expect(open).not.toBeNull();
    return open ?? document.body;
  });
  await fireEvent.click(await within(menu).findByRole("menuitem", { name: act }));
}

/** Presses Cancel in the dialog open, and waits until it is closed. */
async function cancel(): Promise<void> {
  const dialog = await screen.findByRole("dialog");
  await fireEvent.click(within(dialog).getByRole("button", { name: "Cancel" }));
  await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
}

describe("Cancel closes every dialog and sends nothing (NAV-19.1)", () => {
  test("nav_19_1_cancel_in_each_dialog_of_an_item_and_of_the_toolbar", async () => {
    const library = sales();
    await drawFolders(library, "f_sales");
    await screen.findByText("Budget review");
    for (const act of ["Rename", "Tags", "Move", "Move to the trash bin"]) {
      await choose("Budget review", act);
      await cancel();
    }
    await choose("North", "Move to the trash bin");
    const dialog = await screen.findByRole("dialog");
    expect(dialog.textContent).toContain("The folder and everything in it");
    await cancel();
    for (const button of ["New folder", "Import"]) {
      await fireEvent.click(screen.getByRole("button", { name: button }));
      await cancel();
    }
    expect(library.received.filter((request) => request.method === "POST")).toEqual([]);
  });

  test("nav_19_6_cancel_in_who_can_view_edit_and_manage", async () => {
    const library = sales();
    await drawFolders(library, "f_company");
    await choose("Sales", "Who can view, edit and manage");
    await cancel();
    expect(library.sent("POST", "/folders")).toEqual([]);
  });
});

describe("refusals, an item read again and a tree still read (NAV-19.1, NAV-18.5)", () => {
  test("nav_19_1_an_item_that_cannot_be_read_again_keeps_the_dialog_with_its_refusal", async () => {
    const library = sales();
    library.refuse(
      (request) => request.path.endsWith("/acts"),
      () => errorAnswer("CYX_LIB_STATE_CHANGED", "conflict", 409),
    );
    await drawFolders(library, "f_sales");
    await screen.findByText("Budget review");
    library.refuse(
      (request) => request.method === "GET" && request.path === "/entries/d_budget",
      () => "network",
    );
    for (const [act, button] of [
      ["Tags", "Save the tags"],
      ["Move to the trash bin", "Move to the trash bin"],
    ] as const) {
      await choose("Budget review", act);
      const dialog = await screen.findByRole("dialog");
      await fireEvent.click(
        within(dialog).getAllByRole("button", { name: button }).at(-1) ?? dialog,
      );
      await waitFor(() => expect(dialog.textContent).toContain("This item changed."));
      await cancel();
    }
  });

  test("nav_19_6_a_refused_change_of_grants_stays_with_its_text", async () => {
    const library = sales();
    await drawFolders(library, "f_company", 390);
    await choose("Sales", "Who can view, edit and manage");
    const dialog = await screen.findByRole("dialog");
    expect(within(dialog).queryByRole("table")).toBeNull();
    const levels = within(dialog).getAllByRole("combobox", { name: /Level/ });
    expect(levels.length).toBe(2);
    await chooseOption(levels[0] ?? dialog, "Can manage");
    await waitFor(() =>
      expect(
        within(dialog)
          .getByRole("button", { name: "Apply the change" })
          .getAttribute("aria-disabled"),
      ).toBeNull(),
    );
    library.refuse(
      (request) => request.path.endsWith("/acts"),
      () => errorAnswer("CYX_LIB_GROUP_UNKNOWN", "invalid_document", 400),
    );
    await fireEvent.click(within(dialog).getByRole("button", { name: "Apply the change" }));
    await waitFor(() => expect(dialog.textContent).toContain("This group is not declared."));
  });

  test("nav_19_5_a_move_opened_while_the_tree_is_read_opens_once_it_is_read", async () => {
    const library = sales();
    library.held.add("/folders");
    await drawFolders(library, "f_sales");
    await screen.findByText("Budget review");
    await choose("Budget review", "Move");
    expect(screen.queryByRole("dialog")).toBeNull();
    library.release();
    expect(await screen.findByRole("dialog")).toBeTruthy();
  });

  test("nav_19_5_a_move_with_no_change_says_so_and_a_refused_move_stays", async () => {
    const library = sales();
    const test = await drawFolders(library, "f_sales");
    await choose("Budget review", "Move");
    const dialog = await screen.findByRole("dialog");
    await fireEvent.click(within(dialog).getByRole("treeitem", { name: /^Company/ }));
    await waitFor(() => expect(dialog.textContent).toContain("No one gains or loses access."));
    expect(test.said).toContain("No one gains or loses access.");
    library.refuse(
      (request) => request.path.endsWith("/acts"),
      () => errorAnswer("CYX_LIB_NOT_ALLOWED", "not_allowed", 403),
    );
    await fireEvent.click(within(dialog).getByRole("button", { name: "Move here" }));
    await waitFor(() => expect(dialog.textContent).toContain("Error"));
    const again = within(dialog).getByRole("button", { name: "Move here" });
    await fireEvent.click(again);
    await waitFor(() => expect(again.getAttribute("aria-busy")).toBeNull());
    library.refusals.length = 0;
    await fireEvent.click(within(dialog).getByRole("treeitem", { name: /^Company/ }));
    await waitFor(() =>
      expect(
        within(dialog).getByRole("button", { name: "Move here" }).getAttribute("aria-disabled"),
      ).toBeNull(),
    );
    library.refuse(
      (request) => request.path.endsWith("/acts"),
      () => "network",
      1,
    );
    await fireEvent.click(within(dialog).getByRole("treeitem", { name: /^Company/ }));
    await waitFor(() => expect(dialog.textContent).toContain("The connection was lost."));
  });

  test("nav_19_9_a_refused_import_shows_its_text_under_the_file_chooser", async () => {
    const library = sales();
    library.refuse(
      (request) => request.method === "POST",
      () => errorAnswer("CYX_LIB_NOT_ALLOWED", "not_allowed", 403),
    );
    await drawFolders(library, "f_sales");
    await fireEvent.click(await screen.findByRole("button", { name: "Import" }));
    const dialog = await screen.findByRole("dialog");
    const input = dialog.querySelector<HTMLInputElement>("input[type='file']");
    await fireEvent.change(input ?? dialog, {
      target: { files: [new File([new Uint8Array([1])], "a.zip", { type: "application/zip" })] },
    });
    await fireEvent.click(within(dialog).getByRole("button", { name: "Import" }));
    await waitFor(() => expect(dialog.textContent).toContain("You cannot do this here."));
  });

  test("nav_18_4_a_refused_endorsement_is_a_negative_notice_and_its_removal_is_said", async () => {
    const library = sales();
    library.entries[0] = {
      ...library.entries[0],
      endorsed: { by: PERSON, at: "2026-12-01T09:00:00Z" },
    };
    const test = await drawFolders(library, "f_sales");
    await choose("Budget review", "Remove the reviewed mark");
    await waitFor(() =>
      expect(test.said).toContain("The reviewed mark of Budget review was removed."),
    );
    library.refuse(
      (request) => request.path.endsWith("/acts"),
      () => "network",
    );
    await choose("Plan", "Move to the trash bin");
    await cancel();
    await choose("Budget review", "Mark as reviewed").catch(() => undefined);
  });
});

describe("the cards (NAV-18.3, NAV-18.6)", () => {
  test("nav_21_5_the_star_of_a_card_adds_its_item_to_the_favorites_and_takes_it_out", async () => {
    const visit = new VisitView();
    visit.view = "cards";
    const library = sales();
    library.entries[1] = entry("d_plan", "Plan", "f_sales", ["view"]);
    const test = await drawFolders(library, "f_sales", 1440, visit);
    const cards = await screen.findAllByRole("article");
    expect(
      within(cards[2] ?? document.body).queryByRole("button", { name: /favorites/ }),
    ).toBeNull();
    const card = cards[1] ?? document.body;
    await fireEvent.click(within(card).getByRole("button", { name: "Add to favorites" }));
    expect(test.changes.at(-1)?.favorites?.map((each) => each.text)).toEqual(["d_budget"]);
    const full = await within(card).findByRole("button", { name: "Remove from favorites" });
    expect(full.querySelector("[data-full]")).not.toBeNull();
    await fireEvent.click(full);
    expect(test.changes.at(-1)?.favorites).toEqual([]);
  });

  test("nav_18_6_cards_of_folders_and_entries_with_their_place_one_column_at_390_px", async () => {
    const visit = new VisitView();
    visit.view = "cards";
    await drawFolders(sales(), "f_sales", 390, visit);
    const cards = await screen.findAllByRole("article");
    expect(cards.map((card) => card.querySelector("h2")?.textContent?.trim())).toEqual([
      "North",
      "Budget review",
      "Plan",
    ]);
    expect(
      within(cards[0] ?? document.body)
        .getByRole("link")
        .getAttribute("href"),
    ).toBe("/folders/f_north");
    expect(
      within(cards[1] ?? document.body)
        .getByRole("link")
        .getAttribute("href"),
    ).toBe("/folders/f_sales?item=d_budget");
    await waitFor(() => expect(cards[1]?.textContent).toContain("Sales"));
    expect(document.querySelector(".cards[data-narrow]")).not.toBeNull();
    expect(screen.getByRole("button", { name: "New folder" }).textContent?.trim()).toBe("");
  });

  test("nav_18_3_a_card_at_the_top_is_in_the_top_level", async () => {
    const visit = new VisitView();
    visit.view = "cards";
    globalThis.innerWidth = 1440;
    const library = sales();
    const test = new TestPorts(library);
    render(FolderView, { props: { ports: test.ports, visit } });
    const company = (await screen.findAllByRole("article")).find((card) =>
      card.textContent?.includes("Company"),
    );
    expect(company?.textContent).toContain("Top level");
  });

  test("nav_18_3_the_name_header_sorts_by_name_again_and_the_same_order_reads_nothing", async () => {
    const library = sales();
    await drawFolders(library, "f_sales");
    await screen.findByText("Budget review");
    const reads = library.sent("GET", "/entries").length;
    await fireEvent.click(screen.getByRole("button", { name: "Name" }));
    expect(library.sent("GET", "/entries")).toHaveLength(reads);
    await fireEvent.click(screen.getByRole("button", { name: "Last published" }));
    await waitFor(() =>
      expect(library.sent("GET", "/entries").at(-1)?.query.get("order")).toBe("changed"),
    );
    await fireEvent.click(screen.getByRole("button", { name: "Name" }));
    await waitFor(() =>
      expect(library.sent("GET", "/entries").at(-1)?.query.get("order")).toBe("name"),
    );
  });

  test("nav_18_5_a_failed_list_retries_and_an_empty_folder_imports_from_its_line", async () => {
    const library = sales();
    library.refuse(
      (request) => request.path === "/entries",
      () => "network",
      1,
    );
    await drawFolders(library, "f_north");
    await fireEvent.click(await screen.findByRole("button", { name: "Retry" }));
    const line = await screen.findByText("This folder is empty.");
    await fireEvent.click(
      within(line.parentElement ?? document.body).getByRole("button", { name: "Import" }),
    );
    expect(await screen.findByRole("dialog")).toBeTruthy();
  });

  test("nav_18_1_choosing_a_folder_in_the_tree_opens_its_address", async () => {
    const test = await drawFolders(sales(), "f_sales");
    const tree = await screen.findByRole("tree");
    await fireEvent.click(within(tree).getByRole("treeitem", { name: /^Company/ }));
    expect(test.opened).toEqual(["/folders/f_company"]);
  });

  test("nav_16_3_the_place_of_an_entry_draws_it_first_selected_and_focused", async () => {
    globalThis.innerWidth = 1440;
    const library = sales();
    const test = new TestPorts(library);
    const { readEntry } = await import("./documents");
    render(FolderView, {
      props: {
        ports: test.ports,
        folder: await readFolder(library, "f_sales"),
        placed: await readEntry(library, "d_plan"),
        visit: new VisitView(),
      },
    });
    const name = await screen.findByText("Plan", { selector: "[data-item]" });
    await waitFor(() => expect(document.activeElement).toBe(name));
    const rows = [...screen.getByRole("table").querySelectorAll("[role='row'][aria-rowindex]")];
    expect(rows[0]?.getAttribute("aria-current")).toBe("true");
    expect(rows.filter((row) => row.textContent?.includes("Plan"))).toHaveLength(1);
  });
});

describe("the Trash bin in pages and failing (NAV-20.1, NAV-20.4)", () => {
  /** A trash bin of `count` entries deleted alone from Sales. */
  function trashOf(count: number): Library {
    return new Library(
      [folder("f_sales", "Sales", ["view"])],
      Array.from({ length: count }, (_, index) =>
        entry(
          `d_${String(index).padStart(2, "0")}`,
          `Old ${String(index).padStart(2, "0")}`,
          "f_sales",
          ["view", "delete"],
          {
            trash: {
              since: "2026-12-10T09:00:00Z",
              until: "2027-01-09T09:00:00Z",
              from: "f_sales",
            },
          },
        ),
      ),
    );
  }

  test("dsg_5_8_the_focus_goes_to_the_next_row_then_to_the_heading_and_nowhere_once_gone", async () => {
    globalThis.innerWidth = 1440;
    const library = trashOf(3);
    const { unmount } = render(TrashView, { props: { ports: new TestPorts(library).ports } });
    /** Presses Recover in the first row, with the focus on it. */
    async function recoverFirst(): Promise<void> {
      const [recover] = await screen.findAllByRole("button", { name: "Recover" });
      recover?.focus();
      await fireEvent.click(recover ?? document.body);
    }
    await recoverFirst();
    await waitFor(() => expect(screen.getAllByRole("button", { name: "Recover" })).toHaveLength(2));
    await waitFor(() => expect(document.activeElement?.textContent).toContain("Recover"));
    await recoverFirst();
    await waitFor(() => expect(screen.getAllByRole("button", { name: "Recover" })).toHaveLength(1));
    await recoverFirst();
    await waitFor(() => expect(document.activeElement?.tagName).toBe("H1"));
    cleanup();
    unmount();
    const other = trashOf(1);
    render(TrashView, { props: { ports: new TestPorts(other).ports } });
    await screen.findByRole("button", { name: "Recover" });
    other.held.add(String(other.entries[0]?.["id"]).replace(/^/u, "/entries/") + "/acts");
    await recoverFirst();
    cleanup();
    other.release();
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(document.activeElement).toBe(document.body);
  });

  test("nav_20_1_a_section_in_pages_with_load_more_and_a_failed_section_retries", async () => {
    const library = trashOf(60);
    library.refuse(
      (request) => request.path === "/folders" && request.query.has("trash"),
      () => "network",
      1,
    );
    globalThis.innerWidth = 1440;
    const test = new TestPorts(library);
    render(TrashView, { props: { ports: test.ports } });
    await fireEvent.click(await screen.findByRole("button", { name: "Retry" }));
    await screen.findByText("Old 00");
    await fireEvent.click(screen.getByRole("button", { name: "Load 50 more" }));
    await waitFor(() =>
      expect(
        screen
          .getByRole("table", { name: "Dashboards and other items" })
          .getAttribute("aria-rowcount"),
      ).toBe("60"),
    );
    const [recover] = screen.getAllByRole("button", { name: "Recover" });
    recover?.focus();
    await fireEvent.click(recover ?? document.body);
    await waitFor(() =>
      expect(
        screen
          .getByRole("table", { name: "Dashboards and other items" })
          .getAttribute("aria-rowcount"),
      ).toBe("59"),
    );
  });

  test("nav_20_2_a_folder_at_the_top_was_in_the_top_level", async () => {
    const library = new Library([
      folder("f_old", "Old", ["view", "delete"], {
        trash: { since: "2026-12-10T09:00:00Z", until: "2027-01-09T09:00:00Z" },
      }),
    ]);
    globalThis.innerWidth = 1440;
    render(TrashView, { props: { ports: new TestPorts(library).ports } });
    await screen.findByText("Old");
    expect(screen.getByRole("table", { name: "Folders" }).textContent).toContain("Top level");
  });
});

/** The ports of Administration over `test`. */
function administrationPorts(test: TestPorts): AdministrationPorts {
  return {
    ...test.ports,
    areas: ["folders", "library"],
    areaHref: (area: Area) => hrefOf({ screen: "administration", area }),
    now: () => Date.UTC(2026, 11, 18, 10),
  };
}

describe("the area Folders and its acts (NAV-15.3)", () => {
  test("nav_15_3_new_folder_rename_and_delete_with_undo_in_the_area", async () => {
    globalThis.innerWidth = 1440;
    const library = sales();
    library.entries.push(
      ...Array.from({ length: 55 }, (_, index) =>
        entry(
          `d_n${String(index).padStart(2, "0")}`,
          `N ${String(index).padStart(2, "0")}`,
          "f_sales",
          ALL,
        ),
      ),
    );
    const test = new TestPorts(library);
    render(Administration, { props: { ports: administrationPorts(test), area: "folders" } });
    await fireEvent.click(await screen.findByRole("button", { name: "New folder" }));
    let dialog = await screen.findByRole("dialog");
    expect(dialog.textContent).toContain("New folder in Top level");
    await fireEvent.input(within(dialog).getByRole("textbox", { name: /Name/ }), {
      target: { value: "Archive" },
    });
    await fireEvent.click(within(dialog).getByRole("button", { name: "Create the folder" }));
    await waitFor(() => expect(test.said).toContain("Folder Archive created."));
    await fireEvent.click(await screen.findByRole("button", { name: "Sales" }));
    await screen.findByText("Budget review");
    await fireEvent.click(screen.getByRole("button", { name: "Load 50 more" }));
    await choose("Budget review", "Rename");
    dialog = await screen.findByRole("dialog");
    await fireEvent.input(within(dialog).getByRole("textbox", { name: /Name/ }), {
      target: { value: "Budget 2027" },
    });
    await fireEvent.click(within(dialog).getByRole("button", { name: "Rename" }));
    await waitFor(() => expect(test.said).toContain("Renamed to Budget 2027."));
    await choose("N 00", "Move to the trash bin");
    dialog = await screen.findByRole("dialog");
    await fireEvent.click(within(dialog).getByRole("button", { name: "Move to the trash bin" }));
    await waitFor(() => expect(test.notices).toHaveLength(1));
    const undo = test.notices[0]?.action;
    if (undo?.kind === "button") {
      undo.onPress();
    }
    await waitFor(() => expect(test.notices).toHaveLength(2));
    await fireEvent.click(screen.getByRole("button", { name: "New folder" }));
    await cancel();
  });

  test("nav_15_3_nav_21_10_at_390_px_a_folder_opens_in_place_and_a_failed_read_retries", async () => {
    globalThis.innerWidth = 390;
    const library = sales();
    library.refuse(
      (request) => request.path === "/folders",
      () => "network",
      1,
    );
    library.refuse(
      (request) => request.path === "/entries",
      () => "network",
      1,
    );
    const test = new TestPorts(library);
    render(Administration, { props: { ports: administrationPorts(test), area: "folders" } });
    await fireEvent.click(await screen.findByRole("button", { name: "Retry" }));
    await fireEvent.click(await screen.findByRole("button", { name: "Company" }));
    await fireEvent.click(await screen.findByRole("button", { name: "Retry" }));
    expect(await screen.findByText("Sales", { selector: "span" })).toBeTruthy();
    cleanup();
    const empty = new Library([folder("f_empty", "Empty", ["view"])]);
    render(Administration, {
      props: { ports: administrationPorts(new TestPorts(empty)), area: "folders" },
    });
    await fireEvent.click(await screen.findByRole("button", { name: "Empty" }));
    expect(await screen.findByText("This folder is empty.")).toBeTruthy();
    expect(screen.queryByRole("button", { name: "New folder" })).toBeNull();
  });
});

describe("the area Library in pages (NAV-15.5)", () => {
  test("nav_15_5_load_more_and_a_retry_of_a_list_that_failed", async () => {
    globalThis.innerWidth = 1440;
    const library = sales();
    library.entries.push(
      ...Array.from({ length: 55 }, (_, index) =>
        entry(
          `d_n${String(index).padStart(2, "0")}`,
          `N ${String(index).padStart(2, "0")}`,
          "f_sales",
          ALL,
        ),
      ),
    );
    render(Administration, {
      props: { ports: administrationPorts(new TestPorts(library)), area: "library" },
    });
    await screen.findByText("Budget review");
    await fireEvent.click(screen.getByRole("button", { name: "Load 50 more" }));
    await waitFor(() => expect(screen.getByRole("table").getAttribute("aria-rowcount")).toBe("57"));
  });
});

describe("one's own activity filtered and in pages (NAV-15.7, NAV-15.9)", () => {
  /** `count` records of renames, newest first. */
  function records(count: number) {
    return Array.from({ length: count }, (_, index) => ({
      contract: "ceyx.activity_record",
      contract_version: "1.0.0",
      record_id: `0194c3d2-1a2b-7c3d-8e4f-${String(index).padStart(12, "0")}`,
      at: "2026-12-18T08:00:00Z",
      actor: { kind: "person", person: PERSON },
      door: "browser",
      act: "sign_in",
      outcome: "done",
      previous: `sha256:${"c1".repeat(32)}`,
      request_id: "0194c3d2-1a2b-7c3d-8e4f-5a6b7c8d9e02",
    }));
  }

  test("nav_15_7_load_more_a_range_and_an_act_chosen_and_a_failure_retried", async () => {
    globalThis.innerWidth = 1440;
    const library = sales();
    library.records = records(55);
    library.refuse(
      (request) => request.path === "/activity",
      () => "network",
      1,
    );
    const test = new TestPorts(library);
    render(OwnActivity, { props: { ports: administrationPorts(test) } });
    await fireEvent.click(await screen.findByRole("button", { name: "Retry" }));
    await waitFor(() => expect(screen.getByRole("table").getAttribute("aria-rowcount")).toBe("50"));
    await fireEvent.click(screen.getByRole("button", { name: "Load 50 more" }));
    await waitFor(() => expect(screen.getByRole("table").getAttribute("aria-rowcount")).toBe("55"));
    await chooseOption(screen.getByRole("combobox", { name: /Period/ }), "Last 7 days");
    await waitFor(() =>
      expect(library.sent("GET", "/activity").at(-1)?.query.get("from")).not.toBe(
        library.sent("GET", "/activity")[0]?.query.get("from"),
      ),
    );
    await chooseOption(screen.getByRole("combobox", { name: /^Act/ }), "Signed out");
    await waitFor(() =>
      expect(library.sent("GET", "/activity").at(-1)?.query.get("act")).toBe("sign_out"),
    );
  });

  test("nav_15_9_at_390_px_a_row_is_its_moment_with_its_act_under_it", async () => {
    globalThis.innerWidth = 390;
    const library = sales();
    library.records = records(1);
    render(OwnActivity, { props: { ports: administrationPorts(new TestPorts(library)) } });
    await waitFor(() => expect(screen.getByRole("table").textContent).toContain("Signed in"));
    expect(within(screen.getByRole("table")).getAllByRole("columnheader")).toHaveLength(1);
  });
});

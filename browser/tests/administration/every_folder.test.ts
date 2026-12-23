// @vitest-environment jsdom
// Every folder in the area Folders (NAV-21.10): the order of the tree with its depth, who has
// access to each, read only for the rows that stay in view, at most 4 at a time, and kept until the
// folder or one above it changes; and a personal folder given to another person from its menu.
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, assert, beforeEach, describe, expect, test, vi } from "vitest";

import { Administration, type AdministrationPorts } from "../../src/administration";
import { folderTreeOf, foldersInOrder } from "../../src/administration/folders/tree";
import { FolderAccess } from "../../src/administration/folders/who.svelte";
import { REST_DELAY } from "../../src/base_components";
import { ServerCalls } from "../../src/server_client/calls/index";
import { person, personId, personalFolder } from "./administration";
import { readFolder } from "./documents";
import { Library, PERSON, folder } from "./library";
import { TestPorts } from "./ports.svelte";

beforeEach(() => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

/** The grants of a folder whose `effective` says who has access. */
function grants(...given: readonly (readonly [group: string, level: string])[]) {
  return { effective: given.map(([group, level]) => ({ group, level, from: "f_sales" })) };
}

/** Company, with Sales and North under it, one folder of nobody and the folder of Ana. */
function company(): Library {
  const library = new Library([
    folder("f_company", "Company", ["view", "folders"], grants(["everyone", "view"])),
    folder("f_sales", "Sales", ["view", "folders"], {
      parent: "f_company",
      ...grants(["sales", "edit"], ["everyone", "view"]),
    }),
    folder("f_north", "North", ["view", "folders"], {
      parent: "f_sales",
      ...grants(["sales", "edit"]),
    }),
    folder("f_old", "Old", ["view", "folders"], grants()),
    folder("p_ana", "Ana Ruiz", ["view"], { owner: personId("ana") }),
  ]);
  library.installation.people = [
    person("ana", "a1", { name: "Ana Ruiz" }),
    person("luis", "b2", { name: "Luis Peña" }),
  ];
  library.installation.personalFolders = [
    personalFolder("p_ana", "ana", "a1", { name: "Ana Ruiz" }),
  ];
  return library;
}

/** Draws the area Folders over `library`, `width` px wide. */
function draw(library: Library, width = 1440): void {
  globalThis.innerWidth = width;
  const ports: AdministrationPorts = {
    ...new TestPorts(library).ports,
    areas: ["folders"],
    areaHref: (area) => `/admin/${area}`,
    now: () => 0,
  };
  render(Administration, { props: { ports, area: "folders" } });
}

/** The row of the folder `name`. */
async function rowOf(name: string): Promise<HTMLElement> {
  const button = await screen.findByRole("button", { name });
  const row = button.closest<HTMLElement>("[role='row']");
  if (row === null) {
    throw new Error("no row");
  }
  return row;
}

/** How many reads of one folder `library` received. */
function reads(library: Library): string[] {
  return library.received
    .filter(({ method, path }) => method === "GET" && /^\/folders\/./u.test(path))
    .map(({ path }) => path.slice("/folders/".length));
}

describe("the list of every folder (NAV-21.10)", () => {
  test("nav_21_10_the_order_of_the_tree_with_the_depth_of_each", async () => {
    draw(company());
    await rowOf("Company");
    const shown = [...document.querySelectorAll("[data-item]")].map((each) => [
      each.querySelector("button")?.textContent?.trim(),
      each.querySelector(".ceyx-hidden")?.textContent?.trim(),
    ]);
    expect(shown).toEqual([
      ["Company", "Level 1"],
      ["Sales", "Level 2"],
      ["North", "Level 3"],
      ["Old", "Level 1"],
      ["Ana Ruiz", "Level 1"],
    ]);
  });

  test("nav_21_10_the_test_case_11_who_has_access_nobody_and_a_personal_folder", async () => {
    const library = company();
    draw(library);
    const sales = await rowOf("Sales");
    expect(sales.querySelector(".ceyx-skeleton")).not.toBeNull();
    expect(reads(library)).toEqual([]);
    await waitFor(() => expect(sales.textContent).toContain("sales: Can edit"));
    expect(sales.textContent).toContain("sales: Can edit and everyone: Can view");
    await waitFor(async () => expect((await rowOf("Old")).textContent).toContain("No group"));
    expect((await rowOf("Ana Ruiz")).textContent).toContain("Personal folder");
    expect(reads(library).toSorted()).toEqual(["f_company", "f_north", "f_old", "f_sales"]);
  });

  test("nav_21_10_at_390_px_who_has_access_stands_under_the_name", async () => {
    draw(company(), 390);
    expect(within(await screen.findByRole("table")).getAllByRole("columnheader")).toHaveLength(1);
    const cell = (await rowOf("Ana Ruiz")).querySelector("[data-item]");
    expect(cell?.textContent).toContain("Personal folder");
  });

  test("nav_18_4_shift_f10_on_a_row_opens_its_menu_and_another_key_does_not", async () => {
    vi.stubGlobal(
      "ResizeObserver",
      class {
        observe(): void {}
        unobserve(): void {}
        disconnect(): void {}
      },
    );
    draw(company());
    const button = await screen.findByRole("button", { name: "Sales" });
    await fireEvent.keyDown(button, { key: "a" });
    expect(screen.queryByRole("menu")).toBeNull();
    await fireEvent.keyDown(button, { key: "F10", shiftKey: true });
    expect(await screen.findByRole("menuitem", { name: "Rename" })).toBeTruthy();
    vi.unstubAllGlobals();
  });

  test("nav_21_10_the_menu_of_a_personal_folder_gives_it_to_another_person", async () => {
    const library = company();
    draw(library);
    /** Opens the dialog that gives the folder of Ana. */
    async function giving(): Promise<HTMLElement> {
      await fireEvent.click(await screen.findByRole("button", { name: "Actions for Ana Ruiz" }));
      await fireEvent.click(await screen.findByRole("menuitem", { name: "Reassign" }));
      return screen.findByRole("dialog", { name: "Reassign the folder of Ana Ruiz" });
    }
    await rowOf("Ana Ruiz");
    await fireEvent.keyDown(await giving(), { key: "Escape" });
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    const before = library.sent("GET", "/folders").length;
    const dialog = await giving();
    await fireEvent.input(within(dialog).getByRole("searchbox"), { target: { value: "Luis" } });
    await fireEvent.keyDown(within(dialog).getByRole("searchbox"), { key: "Enter" });
    await fireEvent.click(await within(dialog).findByText("Luis Peña"));
    await fireEvent.click(within(dialog).getByRole("button", { name: "Reassign to Luis Peña" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    await waitFor(() => expect(library.sent("GET", "/folders").length).toBeGreaterThan(before));
  });
});

describe("the reads of who has access (NAV-21.10, navigation-depth test case 11)", () => {
  beforeEach(() => {
    vi.useFakeTimers({ shouldAdvanceTime: false });
  });

  /** `count` folders at the top, read, with the tree of them all. */
  async function many(count: number) {
    const library = new Library(
      Array.from({ length: count }, (_, index) =>
        folder(
          `f_${String(index)}`,
          `Folder ${String(index)}`,
          ["view"],
          grants(["sales", "view"]),
        ),
      ),
    );
    const folders = await Promise.all(
      library.folders.map((each) => readFolder(library, String(each["id"]))),
    );
    library.received.length = 0;
    const access = new FolderAccess(new ServerCalls(library.ports()));
    access.follow(folderTreeOf(folders, PERSON));
    return { library, folders, access };
  }

  test("nav_21_10_the_test_case_11_no_read_for_the_rows_passed_by_and_at_most_4_at_a_time", async () => {
    const { library, folders, access } = await many(30);
    access.view(folders.slice(0, 10));
    await vi.advanceTimersByTimeAsync(REST_DELAY - 1);
    access.view(folders.slice(10, 20));
    await vi.advanceTimersByTimeAsync(REST_DELAY - 1);
    expect(reads(library)).toEqual([]);
    for (let index = 20; index < 30; index += 1) {
      library.held.add(`/folders/f_${String(index)}`);
    }
    access.view(folders.slice(20, 30));
    await vi.advanceTimersByTimeAsync(REST_DELAY);
    expect(reads(library)).toEqual(["f_20", "f_21", "f_22", "f_23"]);
    library.release();
    await vi.waitFor(() => expect(reads(library)).toHaveLength(10));
    const [last] = folders.slice(29);
    assert(last !== undefined);
    await vi.waitFor(() => expect(access.of(last)).toHaveLength(1));
    access.view(folders.slice(20, 30));
    await vi.advanceTimersByTimeAsync(REST_DELAY);
    expect(reads(library)).toHaveLength(10);
  });

  test("nav_21_10_what_was_read_is_kept_until_the_folder_or_one_above_it_changes", async () => {
    const library = company();
    const ids = ["f_company", "f_sales", "f_old"];
    const [top, under, other] = await Promise.all(ids.map((id) => readFolder(library, id)));
    if (top === undefined || under === undefined || other === undefined) {
      throw new Error("not read");
    }
    const access = new FolderAccess(new ServerCalls(library.ports()));
    access.view([top, under, other]);
    access.follow(folderTreeOf([top, under, other], PERSON));
    await vi.advanceTimersByTimeAsync(REST_DELAY);
    await vi.waitFor(() => expect(access.of(other)).toEqual([]));
    expect(access.of(under)).toHaveLength(2);
    const changed = { ...top, identity: `sha256:${"9".repeat(64)}` } as typeof top;
    access.follow(folderTreeOf([changed, under, other], PERSON));
    expect(access.of(top)).toBeUndefined();
    expect(access.of(under)).toBeUndefined();
    expect(access.of(other)).toEqual([]);
    access.follow(folderTreeOf([changed, under], PERSON));
    expect(access.of(other)).toBeUndefined();
  });

  test("nav_21_10_a_read_that_fails_is_asked_again_when_its_row_is_in_view_again", async () => {
    const { library, folders, access } = await many(1);
    library.refuse(
      () => true,
      () => "network",
      1,
    );
    access.view(folders);
    await vi.advanceTimersByTimeAsync(REST_DELAY);
    await vi.waitFor(() => expect(reads(library)).toHaveLength(1));
    const [only] = folders;
    expect(only === undefined ? [] : access.of(only)).toBeUndefined();
    access.view(folders);
    await vi.advanceTimersByTimeAsync(REST_DELAY);
    await vi.waitFor(() =>
      expect(only === undefined ? undefined : access.of(only)).toHaveLength(1),
    );
  });

  test("nav_21_10_a_folder_that_does_not_say_who_has_access_has_nobody_and_one_out_of_the_tree_its_own_state", async () => {
    const library = new Library([folder("f_bare", "Bare", ["view"])]);
    const bare = await readFolder(library, "f_bare");
    const access = new FolderAccess(new ServerCalls(library.ports()));
    access.view([bare]);
    await vi.advanceTimersByTimeAsync(REST_DELAY);
    await vi.waitFor(() => expect(access.of(bare)).toEqual([]));
    access.view([bare]);
    access.stop();
    await vi.advanceTimersByTimeAsync(REST_DELAY);
    expect(reads(library)).toHaveLength(2);
    expect(foldersInOrder(folderTreeOf([bare], PERSON))).toEqual([{ folder: bare, level: 1 }]);
  });
});

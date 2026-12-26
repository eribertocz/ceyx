// The folders of the library, kept for the visit (NAV-18.1): what the screen shows is read first, the
// pages of every folder follow behind and stop when the person leaves, what an act or an event
// changed is read again and nothing else, and no page is read twice.
import { describe, expect, test, vi } from "vitest";

import { LibraryTree } from "../../src/administration/folders/library_tree.svelte";
import {
  type FolderTree,
  NOTHING_READ,
  pathTo,
  treeNodesOf,
  wholeTree,
  withPage,
  withWay,
} from "../../src/administration/folders/tree";
import { type FolderDocument, ServerCalls } from "../../src/server_client/calls/index";
import { Library, PERSON, errorAnswer, folder, identity } from "./library";
import { id } from "./ports.svelte";

/** The folders of a page (CON-64.2). */
const PAGE = 200;

/** Many folders in the last of three at the top, so that every folder takes three pages. */
const MANY = 2 * PAGE;

/** Three folders at the top, one with a folder under it that holds another, and `MANY` more. */
function large(): Library {
  const under = Array.from({ length: MANY }, (_, number) =>
    folder(`f_many_${String(number)}`, `Many ${String(number)}`, ["view"], { parent: "f_zeta" }),
  );
  return new Library([
    folder("f_alpha", "Alpha", ["view"]),
    folder("f_beta", "Beta", ["view"]),
    folder("f_deep", "Deep", ["view"], { parent: "f_low" }),
    folder("f_low", "Low", ["view"], { parent: "f_alpha" }),
    ...under,
    folder("f_zeta", "Zeta", ["view"]),
  ]);
}

/** The tree of the visit over `library`. */
function treeOf(library: Library): LibraryTree {
  return new LibraryTree(new ServerCalls(library.ports()), PERSON);
}

/** The folder `text` as its address reads it. */
async function read(library: Library, text: string): Promise<FolderDocument> {
  const called = await new ServerCalls(library.ports()).library().folder(id(text), "act");
  if (called.kind !== "document") {
    throw new Error(`${text} is not in the library`);
  }
  return called.value;
}

/** What was asked of the folders: a level by its `parent`, a page by its cursor, or one folder. */
function asked(library: Library): string[] {
  return library.sent("GET", "/folders").map(({ path, query }) => {
    if (path !== "/folders") {
      return `one ${path.slice("/folders/".length)}`;
    }
    return query.has("parent") ? `level ${query.get("parent") ?? ""}` : "page";
  });
}

/** Waits until every folder is in `tree`. */
async function whole(tree: LibraryTree): Promise<void> {
  await vi.waitFor(() => expect(tree.tree.isWhole).toBe(true));
}

/** The names at the top of `tree`. */
function tops(tree: FolderTree): string[] {
  return tree.roots.map(({ name }) => name);
}

/** The names in `tree` of the folders directly in `parent`. */
function under(tree: FolderTree, parent: string): string[] {
  return (tree.children.get(parent) ?? []).map(({ name }) => name);
}

describe("what the screen shows comes first (NAV-18.1)", () => {
  test("nav_18_1_the_folders_of_the_open_folder_are_asked_for_before_the_second_page", async () => {
    const library = large();
    const open = await read(library, "f_low");
    library.received.length = 0;
    const tree = treeOf(library);
    await tree.open(open, true);
    await whole(tree);
    const order = asked(library);
    expect(order.filter((each) => each === "page")).toHaveLength(3);
    expect(order.indexOf("level f_low")).toBeLessThan(order.lastIndexOf("page") - 1);
    expect(under(tree.tree, "f_low")).toEqual(["Deep"]);
  });

  test("nav_18_1_without_a_tree_below_the_top_no_page_is_asked_for", async () => {
    const library = large();
    const open = await read(library, "f_deep");
    library.received.length = 0;
    const tree = treeOf(library);
    await tree.open(open, false);
    expect(asked(library).toSorted()).toEqual(["level f_deep", "one f_alpha", "one f_low"]);
    expect(pathTo(tree.tree, open.id).map(({ name }) => name)).toEqual(["Alpha", "Low", "Deep"]);
  });

  test("nav_18_1_a_folder_whose_folders_are_not_known_keeps_its_mark_and_asks_when_opened", async () => {
    const library = large();
    const tree = treeOf(library);
    await tree.open(await read(library, "f_beta"), false);
    const [first] = treeNodesOf(tree.tree);
    expect(first).toMatchObject({ id: "f_beta", hasChildren: false });
    await tree.open(await read(library, "f_deep"), false);
    const alpha = treeNodesOf(tree.tree).find((node) => node.id === "f_alpha");
    expect(alpha).toMatchObject({ hasChildren: true });
    expect(alpha?.children).toBeUndefined();
    library.received.length = 0;
    await tree.foldersOf(id("f_alpha"));
    await tree.foldersOf(id("f_alpha"));
    expect(asked(library)).toEqual(["level f_alpha"]);
    const known = treeNodesOf(tree.tree).find((node) => node.id === "f_alpha");
    expect(known?.children?.map((node) => node.id)).toEqual(["f_low"]);
  });

  test("nav_18_1_the_way_stops_at_a_folder_the_person_may_not_view", async () => {
    const library = new Library([folder("f_seen", "Seen", ["view"], { parent: "f_hidden" })]);
    const tree = treeOf(library);
    const open = await read(library, "f_seen");
    await tree.open(open, true);
    await whole(tree);
    expect(tops(tree.tree)).toEqual(["Seen"]);
    expect(tree.failure).toBeUndefined();
  });

  test("rol_9_6_the_personal_folder_of_another_person_is_never_in_the_tree", async () => {
    const owner = { issuer: PERSON.issuer, subject: "someone-else" };
    const library = new Library([
      folder("p_other", "Other", ["view"], { owner }),
      folder("p_under", "Under", ["view"], { parent: "p_other", kind: "shared", owner: undefined }),
      folder("p_own", "Own", ["view"]),
    ]);
    const tree = treeOf(library);
    await tree.open(await read(library, "p_other"), true);
    await whole(tree);
    expect(tree.tree.byId.has("p_other")).toBe(false);
    expect(tops(tree.tree)).toEqual(["Own", "Under"]);
  });
});

describe("every folder is read behind, once (NAV-18.1)", () => {
  test("rol_9_6_nor_is_it_the_way_to_a_folder_under_it", async () => {
    const owner = { issuer: PERSON.issuer, subject: "someone-else" };
    const library = new Library([
      folder("p_other", "Other", ["view"], { owner }),
      folder("f_under", "Under", ["view"], { parent: "p_other" }),
    ]);
    const tree = treeOf(library);
    const open = await read(library, "f_under");
    await tree.open(open, false);
    expect(pathTo(tree.tree, open.id).map(({ name }) => name)).toEqual(["Under"]);
  });

  test("nav_18_1_the_way_to_a_folder_the_whole_tree_does_not_hold_asks_nothing", async () => {
    const library = new Library([folder("f_alpha", "Alpha", ["view"])]);
    const tree = treeOf(library);
    await tree.open(undefined, true);
    await whole(tree);
    library.folders = [folder("f_late", "Late", ["view"], { parent: "f_unknown" })];
    const open = await read(library, "f_late");
    library.received.length = 0;
    await tree.open(open, false);
    expect(asked(library)).toEqual([]);
    expect(pathTo(tree.tree, open.id).map(({ name }) => name)).toEqual(["Late"]);
  });

  test("nav_18_1_a_level_asked_for_twice_at_once_is_one_read", async () => {
    const library = large();
    const tree = treeOf(library);
    await Promise.all([tree.foldersOf(id("f_alpha")), tree.foldersOf(id("f_alpha"))]);
    expect(asked(library)).toEqual(["level f_alpha"]);
    expect(under(tree.tree, "f_alpha")).toEqual(["Low"]);
  });

  test("nav_18_1_leaving_stops_the_pages_and_coming_back_goes_on_from_there", async () => {
    const library = large();
    const tree = treeOf(library);
    library.held.add("/folders");
    void tree.open(undefined, false);
    await vi.waitFor(() => expect(asked(library)).toHaveLength(1));
    tree.leave();
    library.release();
    await vi.waitFor(() => expect(tree.tree.roots).not.toHaveLength(0));
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(asked(library)).toEqual(["page"]);
    void tree.open(undefined, false);
    await whole(tree);
    const cursors = library.sent("GET", "/folders").map(({ query }) => query.get("after"));
    expect(cursors).toHaveLength(3);
    expect(new Set(cursors).size).toBe(3);
    library.received.length = 0;
    await tree.open(await read(library, "f_low"), true);
    expect(asked(library)).toEqual(["one f_low"]);
  });

  test("nav_18_1_the_top_is_in_order_while_the_pages_come_and_the_personal_folder_first", async () => {
    const library = new Library([
      folder("f_alpha", "Alpha", ["view"]),
      folder("f_beta", "Beta", ["view"]),
      folder("p_own", "Own", ["view"]),
      folder("f_zeta", "Zeta", ["view"]),
    ]);
    const [alpha, beta, own, zeta] = await Promise.all(
      ["f_alpha", "f_beta", "p_own", "f_zeta"].map((each) => read(library, each)),
    );
    if (alpha === undefined || beta === undefined || own === undefined || zeta === undefined) {
      throw new Error("the four folders");
    }
    const way = withWay(NOTHING_READ, zeta, true);
    const one = withPage(way, [alpha], PERSON);
    const two = withPage(one, [beta, own], PERSON);
    const last = withPage(two, [zeta], PERSON);
    expect([one, two, last].map(tops)).toEqual([
      ["Alpha", "Zeta"],
      ["Own", "Alpha", "Beta", "Zeta"],
      ["Own", "Alpha", "Beta", "Zeta"],
    ]);
    expect(tops(wholeTree(last, [alpha, beta, own, zeta]))).toEqual(tops(last));
  });

  test("nav_18_1_a_page_without_a_folder_at_the_top_leaves_the_top_as_it_is", async () => {
    const library = large();
    const [alpha, low] = await Promise.all([read(library, "f_alpha"), read(library, "f_low")]);
    const tree = withPage(NOTHING_READ, [alpha], PERSON);
    // The same list, so that nothing on the screen is drawn again.
    expect(withPage(tree, [low], PERSON).roots).toBe(tree.roots);
  });

  test("nav_18_5_a_read_that_fails_says_so_and_retry_goes_on_from_there", async () => {
    const library = large();
    library.refuse(
      ({ path, query }) => path === "/folders" && query.has("after"),
      () => errorAnswer("CYX_STO_UNAVAILABLE", "unavailable", 503),
      1,
    );
    const tree = treeOf(library);
    void tree.open(undefined, false);
    await vi.waitFor(() => expect(tree.failure).toBeDefined());
    expect(tree.tree.isWhole).toBe(false);
    await tree.retry();
    expect(tree.failure).toBeUndefined();
    expect(tree.tree.isWhole).toBe(true);
    const first = library.sent("GET", "/folders").filter(({ query }) => !query.has("after"));
    expect(first).toHaveLength(1);
  });

  test("err_1_1_what_is_no_refusal_of_a_read_is_not_shown_as_one", async () => {
    /** Calls with a defect, which is no answer of the server. */
    class Defective extends ServerCalls {
      override library(): never {
        throw new RangeError("a defect");
      }
    }
    const tree = new LibraryTree(new Defective(large().ports()), PERSON);
    await expect(tree.foldersOf(id("f_alpha"))).rejects.toThrow(RangeError);
    expect(tree.failure).toBeUndefined();
  });
});

/** Gives the folder `text` of `library` another name, as another person does. */
function rename(library: Library, text: string, name: string): void {
  library.folders = library.folders.map((each) =>
    each["id"] === text ? { ...each, name, identity: identity("b2") } : each,
  );
}

describe("what changed is read again, and nothing else (NAV-18.1)", () => {
  /** The tree of every folder of a large library, which has received nothing yet. */
  async function read3(): Promise<{ library: Library; tree: LibraryTree }> {
    const library = large();
    const tree = treeOf(library);
    void tree.open(undefined, true);
    await whole(tree);
    library.received.length = 0;
    return { library, tree };
  }

  test("nav_18_1_an_act_reads_again_the_folders_it_touched", async () => {
    const { library, tree } = await read3();
    rename(library, "f_low", "Lower");
    await tree.touched([id("f_alpha")]);
    expect(asked(library)).toEqual(["level f_alpha"]);
    expect(under(tree.tree, "f_alpha")).toEqual(["Lower"]);
    expect(tree.tree.byId.get("f_low")?.name).toBe("Lower");
  });

  test("nav_18_1_an_act_during_a_read_of_the_same_folder_is_read_after_it", async () => {
    const { library, tree } = await read3();
    library.held.add("/folders");
    const first = tree.touched([id("f_alpha")]);
    await vi.waitFor(() => expect(asked(library)).toHaveLength(1));
    rename(library, "f_low", "Lower");
    const second = tree.touched([id("f_alpha")]);
    library.release();
    await Promise.all([first, second]);
    expect(asked(library)).toEqual(["level f_alpha", "level f_alpha"]);
    expect(under(tree.tree, "f_alpha")).toEqual(["Lower"]);
  });

  test("nav_18_1_a_folder_that_left_is_not_in_the_tree", async () => {
    const { library, tree } = await read3();
    library.folders = library.folders.filter((each) => each["id"] !== "f_low");
    await tree.touched([id("f_alpha")]);
    expect(under(tree.tree, "f_alpha")).toEqual([]);
    expect(tree.tree.byId.has("f_low")).toBe(false);
  });

  test("nav_18_1_a_change_at_the_top_reads_the_pages_again_and_the_tree_stays_until_then", async () => {
    const { library, tree } = await read3();
    library.folders = [folder("f_aaa", "Aaa", ["view"]), ...library.folders];
    const touched = tree.touched([undefined]);
    expect(tops(tree.tree)).toEqual(["Alpha", "Beta", "Zeta"]);
    await touched;
    expect(asked(library)).toEqual(["page", "page", "page"]);
    expect(tops(tree.tree)).toEqual(["Aaa", "Alpha", "Beta", "Zeta"]);
  });

  test("nav_18_1_an_event_changes_nothing_until_a_folder_is_opened", async () => {
    const { library, tree } = await read3();
    const open = await read(library, "f_beta");
    library.received.length = 0;
    rename(library, "f_low", "Lower");
    tree.mark(id("f_alpha"));
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(asked(library)).toEqual([]);
    expect(under(tree.tree, "f_alpha")).toEqual(["Low"]);
    await tree.open(open, true);
    expect(asked(library)).toEqual(["one f_alpha", "level f_alpha"]);
    expect(under(tree.tree, "f_alpha")).toEqual(["Lower"]);
  });

  test("nav_18_1_an_event_that_names_the_open_folder_reads_its_level_again", async () => {
    const { library, tree } = await read3();
    const open = await read(library, "f_alpha");
    library.received.length = 0;
    tree.mark(open.id);
    await tree.open(open, true);
    expect(asked(library)).toEqual(["level f_alpha"]);
  });

  test("nav_18_1_a_folder_at_the_top_another_person_renamed_reads_the_pages_again", async () => {
    const { library, tree } = await read3();
    const open = await read(library, "f_beta");
    library.received.length = 0;
    rename(library, "f_alpha", "Alpine");
    tree.mark(id("f_alpha"));
    await tree.open(open, true);
    await vi.waitFor(() => expect(tops(tree.tree)).toEqual(["Alpine", "Beta", "Zeta"]));
    expect(asked(library).filter((each) => each === "page")).toHaveLength(3);
  });

  test("nav_18_1_the_open_folder_renamed_at_the_top_reads_the_pages_again", async () => {
    const { library, tree } = await read3();
    rename(library, "f_beta", "Better");
    await tree.open(await read(library, "f_beta"), true);
    await vi.waitFor(() => expect(tops(tree.tree)).toEqual(["Alpha", "Better", "Zeta"]));
  });

  test("nav_18_1_a_page_read_before_the_top_changed_is_left_out", async () => {
    const library = new Library([folder("f_alpha", "Alpha", ["view"])]);
    const tree = treeOf(library);
    library.held.add("/folders");
    void tree.open(undefined, true);
    await vi.waitFor(() => expect(asked(library)).toEqual(["page"]));
    const touched = tree.touched([undefined]);
    library.release();
    await touched;
    expect(asked(library)).toEqual(["page", "page"]);
    expect(tops(tree.tree)).toEqual(["Alpha"]);
  });

  test("nav_18_1_a_folder_an_event_named_that_is_gone_or_was_not_read_asks_no_level", async () => {
    const library = large();
    const tree = treeOf(library);
    const open = await read(library, "f_beta");
    await tree.open(open, false);
    library.received.length = 0;
    tree.mark(id("f_low"));
    tree.mark(id("f_gone"));
    await tree.open(open, false);
    expect(asked(library)).toEqual(["one f_low", "one f_gone"]);
    expect(tree.failure).toBeUndefined();
  });

  test("nav_18_1_a_screen_that_asks_as_the_last_read_ends_has_its_pages_read", async () => {
    /** A library whose pages hold one folder, so that a read is made of short moments only. */
    class ShortPages extends Library {
      override fetch(url: string, init: RequestInit): Promise<Response> {
        return super.fetch(url.replace(/limit=\d+/u, "limit=1"), init);
      }
    }
    for (let moment = 0; moment < 80; moment += 1) {
      const names = ["Alpha", "Beta", "Zeta"];
      const library = new ShortPages(
        names.map((name) => folder(`f_${name.toLowerCase()}`, name, ["view"])),
      );
      const tree = treeOf(library);
      tree.follow();
      tree.leave();
      // The read ends after the page under way: the person comes back in each moment around it.
      for (let passed = 0; passed < moment; passed += 1) {
        await Promise.resolve();
      }
      tree.follow();
      await new Promise((resolve) => setTimeout(resolve, 5));
      expect(tree.tree.isWhole, `back after ${String(moment)} moments`).toBe(true);
    }
  });

  test("con_14_9_events_missed_mark_every_folder", async () => {
    const { library, tree } = await read3();
    const open = await read(library, "f_alpha");
    library.received.length = 0;
    tree.mark(undefined);
    tree.mark(id("f_beta"));
    expect(asked(library)).toEqual([]);
    await tree.open(open, true);
    await vi.waitFor(() =>
      expect(asked(library).toSorted()).toEqual(["level f_alpha", "page", "page", "page"]),
    );
  });
});

describe("what a tree on the screen draws (NAV-18.1, UXQ-1.2)", () => {
  /** The names at the top of what `tree` draws; none while it draws nothing. */
  function drawn(tree: LibraryTree): string[] | undefined {
    return tree.drawn === undefined ? undefined : tops(tree.drawn);
  }

  /** A large library whose person has a folder of their own, `name`. */
  function withOwn(name: string): Library {
    const library = large();
    library.folders = [...library.folders, folder("p_own", name, ["view"])].sort((one, other) =>
      String(one["name"]) < String(other["name"]) ? -1 : 1,
    );
    return library;
  }

  test("uxq_1_2_nothing_comes_over_a_folder_drawn_before", async () => {
    const library = withOwn("Ana Ruiz");
    const tree = treeOf(library);
    const seen: string[][] = [];
    /** Keeps what is drawn now, when it is another thing than before. */
    const look = (): void => {
      const names = drawn(tree);
      if (names !== undefined && names.join() !== seen.at(-1)?.join()) {
        seen.push(names);
      }
    };
    // It is looked at before each answer.
    library.refusals.push(() => {
      look();
      return undefined;
    });
    await tree.open(await read(library, "f_zeta"), true);
    await whole(tree);
    look();
    expect(seen.length).toBeGreaterThan(1);
    expect(seen.at(-1)).toEqual(["Ana Ruiz", "Alpha", "Beta", "Zeta"]);
    for (const [index, names] of seen.entries()) {
      expect(names.slice(0, seen[index - 1]?.length ?? 0)).toEqual(seen[index - 1] ?? []);
    }
  });
});

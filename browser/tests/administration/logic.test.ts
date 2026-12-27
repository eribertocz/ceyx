// The logic of the screens of folders, one function at a time (NAV-15.7, NAV-18, NAV-19, NAV-20):
// the menu of an item and its lists, the tree, the preview, the grants, the tags, the refusals,
// the lists in pages, the trash bin and the records of the activity log.
import { describe, expect, test } from "vitest";

import {
  readAgain,
  createFolder,
  plainAct,
  rename,
  move,
  tryMove,
} from "../../src/administration/folders/acts";
import { failureText, refusalOf, shownFailure } from "../../src/administration/folders/failure";
import {
  chosenLevel,
  effectiveRows,
  grantsOf,
  withGrant,
  withLevel,
  withoutGrant,
} from "../../src/administration/folders/grants";
import {
  entryItem,
  folderItem,
  iconOf,
  kindTextOf,
  placeOf,
} from "../../src/administration/folders/items";
import { itemMenuOf, listChangeOf } from "../../src/administration/folders/menu";
import { mayMoveInto } from "../../src/administration/folders/move";
import { PagedList } from "../../src/administration/folders/paged.svelte";
import { shownPreview } from "../../src/administration/folders/preview";
import { publishedText } from "../../src/administration/folders/published";
import { ActRun } from "../../src/administration/folders/run.svelte";
import { tagsFull, tagsOf, withTag, withoutTag } from "../../src/administration/folders/tags";
import { whereItWas } from "../../src/administration/folders/trash.svelte";
import {
  folderAndUnder,
  folderTreeOf,
  pathTo,
  readEveryFolder,
} from "../../src/administration/folders/tree";
import {
  chosenAct,
  chosenOutcome,
  chosenRange,
} from "../../src/administration/areas/activity.svelte";
import {
  actIcon,
  actText,
  doorText,
  objectText,
  outcomeText,
} from "../../src/administration/areas/records";
import {
  ServerCalls,
  type ActivityRecordDocument,
  type Called,
  type Page,
} from "../../src/server_client/calls/index";
import { entryOf, folderOf } from "./documents";
import { Library, PERSON, entry, folder } from "./library";
import { id } from "./ports.svelte";

/** No list of the person. */
const NO_LISTS = { favorites: [], pinned: [] };

describe("the menu of an item and the person's lists (NAV-18.4)", () => {
  test("nav_18_4_a_pinned_favorite_offers_to_remove_both", async () => {
    const item = entryItem(await entryOf("d_a", "A", "f_sales", ["view", "favorites"]));
    const menu = itemMenuOf({
      item,
      parentMay: [],
      lists: { favorites: [id("d_a")], pinned: [id("d_a")] },
    });
    expect(menu.map((each) => each.value)).toEqual(["unfavorite", "unpin"]);
  });

  test("nav_18_4_a_folder_is_renamed_moved_and_deleted_with_folders_on_its_parent", async () => {
    const item = folderItem(await folderOf("f_north", "North", ["view", "grant"]));
    expect(
      itemMenuOf({ item, parentMay: ["folders"], lists: NO_LISTS }).map((each) => each.value),
    ).toEqual(["rename", "move", "access", "delete"]);
    expect(itemMenuOf({ item, parentMay: [], lists: NO_LISTS }).map((each) => each.value)).toEqual([
      "access",
    ]);
    const personal = folderItem(await folderOf("p_own", "Mine", ["view", "grant"]));
    expect(itemMenuOf({ item: personal, parentMay: [], lists: NO_LISTS })).toEqual([]);
  });

  test("nav_18_4_an_endorsed_dashboard_offers_to_remove_the_mark_and_a_pattern_neither", async () => {
    const endorsed = entryItem(
      await entryOf("d_a", "A", "f_sales", ["view", "endorse"], {
        endorsed: { by: PERSON, at: "2026-12-01T09:00:00Z" },
      }),
    );
    expect(
      itemMenuOf({ item: endorsed, parentMay: [], lists: NO_LISTS }).map((each) => each.value),
    ).toEqual(["unendorse"]);
    const pattern = entryItem(
      await entryOf("d_p", "P", "f_sales", ["view", "endorse"], { kind: "pattern" }),
    );
    expect(itemMenuOf({ item: pattern, parentMay: [], lists: NO_LISTS })).toEqual([]);
  });

  test("nav_18_4_each_change_of_a_list_is_the_whole_list_and_says_what_was_done", () => {
    const lists = { favorites: [id("d_a"), id("d_b")], pinned: [id("d_a")] };
    expect(listChangeOf("unfavorite", id("d_a"), lists)).toMatchObject({
      list: "favorites",
      said: "item.favorite.removed",
    });
    expect(listChangeOf("unfavorite", id("d_a"), lists).items.map((each) => each.text)).toEqual([
      "d_b",
    ]);
    expect(listChangeOf("pin", id("d_b"), lists).items.map((each) => each.text)).toEqual([
      "d_a",
      "d_b",
    ]);
    expect(listChangeOf("unpin", id("d_a"), lists)).toMatchObject({
      list: "pinned",
      items: [],
      said: "item.pin.removed",
    });
    expect(listChangeOf("pin", id("d_b"), lists).said).toBe("item.pin.added");
  });
});

describe("the items and the tree (NAV-18.1, NAV-16.4, NAV-19.5)", () => {
  test("nav_16_4_the_icon_and_the_kind_of_each_item", async () => {
    const own = folderItem(await folderOf("p_own", "Mine", ["view"]));
    const shared = folderItem(
      await folderOf("f_sales", "Sales", ["view"], { parent: "f_company" }),
    );
    const panel = entryItem(
      await entryOf("d_l", "L", "f_sales", ["view"], { kind: "library_panel" }),
    );
    expect([iconOf(own), iconOf(shared), iconOf(panel)]).toEqual([
      "folder-lock",
      "folder",
      "layout-dashboard",
    ]);
    expect([kindTextOf(shared), kindTextOf(panel)]).toEqual(["kind.folder", "kind.library_panel"]);
    expect(placeOf(shared)?.text).toBe("f_company");
    expect(publishedText(shared)).toBeUndefined();
    expect(publishedText(panel)).toBe("folders.never_published");
  });

  test("nav_18_1_the_tree_is_read_from_every_page_and_knows_paths_and_what_is_under", async () => {
    const many = Array.from({ length: 210 }, (_, index) =>
      folder(
        `f_${String(index).padStart(3, "0")}`,
        `Folder ${String(index).padStart(3, "0")}`,
        ["view"],
        index > 0 ? { parent: "f_000" } : {},
      ),
    );
    const library = new Library([
      ...many,
      folder("f_lost", "Lost", ["view"], { parent: "f_gone" }),
    ]);
    const reading = await readEveryFolder(new ServerCalls(library.ports()));
    if (reading.kind !== "read") {
      throw new Error("not read");
    }
    expect(reading.folders).toHaveLength(211);
    expect(library.sent("GET", "/folders")).toHaveLength(2);
    const tree = folderTreeOf(reading.folders, PERSON);
    expect(tree.roots.map((each) => each.name)).toEqual(["Folder 000", "Lost"]);
    expect(pathTo(tree, id("f_005")).map((each) => each.name)).toEqual([
      "Folder 000",
      "Folder 005",
    ]);
    expect(pathTo(tree, id("f_none"))).toEqual([]);
    expect(folderAndUnder(tree, id("f_000")).size).toBe(210);
    const failed = new Library([]);
    failed.refuse(
      () => true,
      () => "network",
    );
    expect((await readEveryFolder(new ServerCalls(failed.ports()))).kind).toBe("failed");
  });

  test("nav_19_5_an_entry_moves_into_a_folder_whose_may_holds_organize", async () => {
    const item = entryItem(await entryOf("d_a", "A", "f_sales", ["view"]));
    expect(mayMoveInto(item, undefined)).toBe(false);
    expect(mayMoveInto(item, await folderOf("f_sales", "Sales", ["organize"]))).toBe(false);
    expect(mayMoveInto(item, await folderOf("f_north", "North", ["organize"]))).toBe(true);
    expect(mayMoveInto(item, await folderOf("f_east", "East", ["folders"]))).toBe(false);
  });
});

describe("see before doing and the grants (NAV-19.6, NAV-19.7)", () => {
  test("nav_19_7_the_test_case_16_lose_change_and_changes_omitted", async () => {
    const shown = shownPreview(
      {
        contract: "ceyx.access_preview",
        contract_version: "1.0.0",
        act: "set_grants",
        changes: [
          { group: "sales", folder: id("f_sales"), before: "edit" },
          { group: "audit", entry: id("d_a"), before: "view", after: "edit" },
        ],
        changes_omitted: 12,
      },
      { nameOf: (each) => `name of ${each}`, levelName: (level) => level, formats: "en-US" },
    );
    expect(shown.lists.map((list) => list.kind)).toEqual(["lose", "change"]);
    expect(shown.lists[0]?.rows[0]).toEqual({
      group: "sales",
      name: "name of f_sales",
      levels: "access.level.edit",
    });
    expect(shown.lists[1]?.rows[0]?.name).toBe("name of d_a");
    expect(shown.omitted).toEqual({
      key: "preview.omitted",
      arguments: { count: { count: 12, shown: "12" } },
    });
    expect(shown.none).toBe(false);
  });

  test("nav_19_6_effective_grants_say_where_they_come_from", async () => {
    const sales = await folderOf("f_sales", "Sales", ["view"], {
      effective: [
        { group: "a", level: "view", from: "f_sales" },
        { group: "b", level: "edit", from: "f_company" },
        { group: "c", level: "manage", from: "f_gone" },
      ],
    });
    const rows = effectiveRows(folderItem(sales), (each) =>
      each === "f_company" ? "Company" : undefined,
    );
    expect(rows.map((row) => row.from)).toEqual([
      { kind: "here" },
      { kind: "from", name: "Company" },
      { kind: "from", name: "f_gone" },
    ]);
    expect(
      effectiveRows(folderItem(await folderOf("f_none", "None", ["view"])), () => undefined),
    ).toEqual([]);
    const plan = entryItem(await entryOf("d_a", "A", "f_sales", ["view"], { tags: ["x"] }));
    expect(effectiveRows(plan, () => undefined)).toEqual([]);
    expect(grantsOf(plan)).toEqual([]);
    expect(grantsOf(folderItem(sales))).toEqual([]);
    expect(tagsOf(plan)).toEqual(["x"]);
    expect(tagsOf(folderItem(sales))).toEqual([]);
    expect(tagsOf(entryItem(await entryOf("d_b", "B", "f_sales", ["view"])))).toEqual([]);
    expect(chosenLevel("edit", "view")).toBe("edit");
    expect(chosenLevel("owner", "view")).toBe("view");
  });

  test("nav_19_6_a_group_added_changed_and_removed_and_at_most_100", () => {
    const one = withGrant([], "  finance ", "view");
    expect(one).toEqual([{ group: "finance", level: "view" }]);
    expect(withGrant(one, "finance", "edit")).toBe(one);
    expect(withGrant(one, "  ", "edit")).toBe(one);
    const full = Array.from({ length: 100 }, (_, index) => ({
      group: `g${String(index)}`,
      level: "view" as const,
    }));
    expect(withGrant(full, "more", "view")).toBe(full);
    expect(withLevel([...one, { group: "x", level: "view" }], "finance", "manage")).toEqual([
      { group: "finance", level: "manage" },
      { group: "x", level: "view" },
    ]);
    expect(withoutGrant(one, "finance")).toEqual([]);
  });

  test("nav_19_4_tags_are_trimmed_1_to_50_characters_unique_whatever_the_case_and_20_at_most", () => {
    expect(withTag([], "  Budget ")).toEqual(["Budget"]);
    expect(withTag(["Budget"], "budget")).toEqual(["Budget"]);
    expect(withTag([], "x".repeat(51))).toEqual([]);
    expect(withTag([], "   ")).toEqual([]);
    const twenty = Array.from({ length: 20 }, (_, index) => `t${String(index)}`);
    expect(tagsFull(twenty)).toBe(true);
    expect(withTag(twenty, "more")).toBe(twenty);
    expect(withoutTag(["a", "b"], "a")).toEqual(["b"]);
  });
});

describe("refusals and failures (NAV-19.1, NAV-18.5)", () => {
  test("nav_19_1_a_refusal_names_its_field_or_the_top_and_an_unreadable_answer", async () => {
    const library = new Library([folder("f_sales", "Sales", ["view"])]);
    library.refuse(
      () => true,
      () => new Response("{}", { status: 500 }),
    );
    const called = await new ServerCalls(library.ports()).library().folder(id("f_sales"), "act");
    if (called.kind === "document") {
      throw new Error("not refused");
    }
    expect(failureText(called)).toBe("common.error");
    expect(shownFailure(called)).toEqual({ cause: "common.error" });
    expect(refusalOf(called, ["name"])).toEqual({
      text: "common.error",
      field: undefined,
      changed: false,
    });
    expect(refusalOf({ kind: "unreachable" })).toEqual({
      text: "connection.lost",
      field: undefined,
      changed: false,
    });
  });

  test("nav_19_1_a_run_sends_once_and_keeps_its_refusal_at_the_top", async () => {
    const run = new ActRun([]);
    const refused: Called<number> = { kind: "unreachable" };
    expect(await run.send(() => Promise.resolve(refused))).toBeUndefined();
    expect(run.atTop).toBe("connection.lost");
    expect(run.under("name")).toBeUndefined();
    run.clear();
    expect(run.atTop).toBeUndefined();
    expect(await run.send(() => Promise.resolve({ kind: "document", value: 3 }))).toBe(3);
  });
});

describe("the lists in pages (CON-31)", () => {
  test("nav_18_3_an_older_read_is_left_aside_when_a_newer_one_started", async () => {
    const answers: ((called: Called<Page<number>>) => void)[] = [];
    const list = new PagedList<number>(
      () =>
        new Promise((resolve) => {
          answers.push(resolve);
        }),
    );
    const first = list.load();
    const second = list.load();
    answers[0]?.({ kind: "document", value: { items: [1], after: "1" } });
    answers[1]?.({ kind: "document", value: { items: [2] } });
    await Promise.all([first, second]);
    expect(list.items).toEqual([2]);
    const more = list.more();
    void list.load();
    answers[2]?.({ kind: "document", value: { items: [3] } });
    answers[3]?.({ kind: "unreachable" });
    expect(await more).toBe(0);
  });

  test("nav_18_5_a_next_page_that_fails_keeps_what_was_read", async () => {
    const answers: Called<Page<number>>[] = [
      { kind: "document", value: { items: [1], after: "1" } },
      { kind: "unreachable" },
    ];
    const list = new PagedList<number>(() =>
      Promise.resolve(answers.shift() ?? { kind: "unreachable" }),
    );
    await list.load();
    expect(await list.more()).toBe(0);
    expect(list.items).toEqual([1]);
    expect(list.failure?.cause).toBe("connection.lost");
  });
});

describe("the acts (CON-62)", () => {
  test("nav_19_3_a_folder_is_renamed_and_read_again_and_an_entry_without_description", async () => {
    const library = new Library(
      [
        folder("f_sales", "Sales", ["view"]),
        folder("f_north", "North", ["view"], { parent: "f_sales" }),
      ],
      [entry("d_a", "A", "f_sales", ["view"])],
    );
    const calls = new ServerCalls(library.ports());
    const north = folderItem(await folderOf("f_north", "North", ["view"], { parent: "f_sales" }));
    expect((await rename(calls, north, "South")).kind).toBe("document");
    expect(library.sent("POST", "/folders/f_north/acts")[0]?.body).toMatchObject({
      request: "rename_folder",
      name: "South",
    });
    const again = await readAgain(calls, north);
    expect(
      again.kind === "document" && again.value.kind === "folder" ? again.value.folder.name : "",
    ).toBe("South");
    const a = entryItem(await entryOf("d_a", "A", "f_sales", ["view"]));
    await rename(calls, a, "B");
    expect(library.sent("POST", "/entries/d_a/acts")[0]?.body["description"]).toBeUndefined();
    expect((await createFolder(calls, "Top", undefined)).kind).toBe("document");
    expect(library.sent("POST", "/folders")[0]?.body["parent"]).toBeUndefined();
  });

  test("nav_19_5_a_folder_is_moved_with_move_folder_and_tried_first", async () => {
    const library = new Library([
      folder("f_sales", "Sales", ["view"]),
      folder("f_north", "North", ["view"]),
    ]);
    const calls = new ServerCalls(library.ports());
    const north = folderItem(await folderOf("f_north", "North", ["view"]));
    expect((await tryMove(calls, north, id("f_sales"))).kind).toBe("document");
    expect((await move(calls, north, id("f_sales"))).kind).toBe("document");
    expect(
      library
        .sent("POST", "/folders/f_north/acts")
        .map((each) => [each.body["request"], each.body["try"]]),
    ).toEqual([
      ["move_folder", true],
      ["move_folder", undefined],
    ]);
    const deleted = await plainAct(calls, north, "delete");
    expect(deleted.kind).toBe("document");
    expect(library.sent("POST", "/folders/f_north/acts")[2]?.body["request"]).toBe("delete_folder");
  });
});

describe("the trash bin (NAV-20.2)", () => {
  test("nav_20_2_where_an_item_was", async () => {
    const top = folderItem(
      await folderOf("f_old", "Old", ["view"], {
        trash: { since: "2026-12-10T09:00:00Z", until: "2027-01-09T09:00:00Z" },
      }),
    );
    expect(whereItWas(top)).toEqual({ kind: "top" });
    const alone = entryItem(
      await entryOf("d_a", "A", "f_sales", ["view"], {
        trash: { since: "2026-12-10T09:00:00Z", until: "2027-01-09T09:00:00Z", from: "f_sales" },
      }),
    );
    expect(whereItWas(alone)).toMatchObject({ kind: "folder" });
    const live = entryItem(await entryOf("d_b", "B", "f_sales", ["view"]));
    expect(whereItWas(live)).toEqual({ kind: "top" });
  });
});

describe("the filters of one's own activity (NAV-15.7)", () => {
  test("nav_15_7_each_filter_reads_what_its_control_chose", () => {
    expect(chosenRange("7_days", "today")).toBe("7_days");
    expect(chosenRange("year", "today")).toBe("today");
    expect(chosenAct("rename")).toBe("rename");
    expect(chosenAct("publish")).toBe("all");
    expect(chosenOutcome("failed")).toBe("failed");
    expect(chosenOutcome("all")).toBe("all");
  });
});

describe("the records of the activity log (NAV-15.7)", () => {
  /** A record of `act` on `object`, with `outcome`. */
  function record(changes: Partial<ActivityRecordDocument>): ActivityRecordDocument {
    return {
      contract: "ceyx.activity_record",
      contract_version: "1.0.0",
      record_id: "0194c3d2-1a2b-7c3d-8e4f-5a6b7c8d9e01",
      at: "2026-12-18T08:00:00Z",
      actor: { kind: "person", person: PERSON },
      door: "browser",
      act: "sign_in",
      outcome: "done",
      request_id: "0194c3d2-1a2b-7c3d-8e4f-5a6b7c8d9e02",
      ...changes,
    } as ActivityRecordDocument;
  }

  test("nav_15_7_the_act_the_object_the_outcome_and_the_door_of_a_record", () => {
    expect(actText("set_grants")).toBe("activity.act.set_grants");
    expect(actIcon("set_grants")).toBe("users");
    expect(actIcon("publish")).toBe("activity");
    expect(objectText(record({}))).toBeUndefined();
    expect(objectText(record({ object: { kind: "person", person: PERSON } }))).toBe(
      "activity.object.person",
    );
    expect(objectText(record({ object: { kind: "session" } }))).toEqual({
      key: "activity.object.session",
      arguments: { id: "" },
    });
    expect(objectText(record({ object: { kind: "folder", id: "f_sales" } }))).toEqual({
      key: "activity.object.folder",
      arguments: { id: "f_sales" },
    });
    expect(outcomeText(record({ outcome: "refused" }))).toBe("activity.outcome.refused");
    expect(outcomeText(record({ outcome: "attempted" }))).toBe("activity.outcome.not_done");
    expect(doorText(record({ door: "mcp" }))).toBe("activity.door.mcp");
  });
});

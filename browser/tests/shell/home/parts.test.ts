// @vitest-environment jsdom
// The parts of Home of 0.3.0 one by one (NAV-17.2, NAV-12.2, NAV-16.3): what a failed
// read shows, what an item leads to, and a page of Favorites
// that fails after the first.
import { describe, expect, test } from "vitest";

import { ServerCalls } from "../../../src/server_client/calls/index";
import { Favorites, homeHref, readItem } from "../../../src/shell/home";
import { shownHomeFailure } from "../../../src/shell/home/failure";
import { homeFolder, homeIcon, homeKey, homeKind } from "../../../src/shell/home/items";
import { HomeFolderNames, placeText } from "../../../src/shell/home/names.svelte";
import { Library, entry, errorAnswer, folder } from "../../administration/library";
import { id } from "../../administration/ports.svelte";

/** A library of `count` dashboards in Finance. */
function library(count: number): Library {
  return new Library(
    [folder("f_finance", "Finance", ["view"]), folder("p_own", "Mariana Rojas", ["view"])],
    Array.from({ length: count }, (_, index) =>
      entry(
        `d_${String(index).padStart(2, "0")}`,
        `Sales ${String(index).padStart(2, "0")}`,
        "f_finance",
        ["view"],
      ),
    ),
  );
}

describe("what a failed read shows (NAV-17.2, ERR-5.10)", () => {
  test("nav_17_2_an_error_answer_shows_its_title_and_its_request_identifier", async () => {
    const refused = library(1);
    refused.refuse(
      () => true,
      () => errorAnswer("CYX_LIB_NOT_ALLOWED", "not_allowed", 403),
    );
    const called = await new ServerCalls(refused.ports()).library().entry(id("d_00"), "act");
    if (called.kind === "document") {
      throw new Error("not refused");
    }
    expect(shownHomeFailure(called)).toEqual({
      cause: "error.lib_not_allowed.title",
      requestId: "0194c3d2-1a2b-7c3d-8e4f-5a6b7c8d9e03",
    });
  });

  test("nav_17_2_a_code_without_texts_no_answer_and_an_unreadable_answer", () => {
    const error = {
      kind: "error",
      status: 400,
      error: {
        error: { code: "CYX_CHK_SOMETHING", request_id: "r-1" },
        texts: undefined,
      },
    } as unknown as Parameters<typeof shownHomeFailure>[0];
    expect(shownHomeFailure(error)).toEqual({ cause: "common.error", requestId: "r-1" });
    expect(shownHomeFailure({ kind: "unreachable" })).toEqual({ cause: "connection.lost" });
    expect(shownHomeFailure({ kind: "unreadable", status: 200 })).toEqual({
      cause: "common.error",
    });
  });
});

describe("the items of Home (NAV-16.3)", () => {
  test("nav_16_3_an_entry_leads_to_its_place_and_a_folder_to_itself", async () => {
    const calls = new ServerCalls(library(1).ports());
    const folderRead = await readItem(calls, id("p_own"));
    const entryRead = await readItem(calls, id("d_00"));
    if (folderRead.kind !== "document" || entryRead.kind !== "document") {
      throw new Error("not read");
    }
    expect(homeHref(folderRead.value)).toBe("/folders/p_own");
    expect(homeIcon(folderRead.value)).toBe("folder-lock");
    expect(homeKind(folderRead.value)).toBe("kind.folder");
    expect(homeFolder(folderRead.value)).toBeUndefined();
    expect(homeHref(entryRead.value)).toBe("/folders/f_finance?item=d_00");
    if (entryRead.value.kind !== "entry") {
      throw new Error("not an entry");
    }
    const { folder: _folder, ...loose } = entryRead.value.entry;
    expect(_folder?.text).toBe("f_finance");
    expect(homeHref({ kind: "entry", entry: loose })).toBe("/folders");
    const names = new HomeFolderNames(calls);
    expect(placeText({ kind: "entry", entry: loose }, names, "Top level")).toBe("Top level");
    expect(placeText(entryRead.value, names, "Top level")).toBe("");
    const missing = await readItem(calls, id("d_99"));
    expect(missing.kind).toBe("error");
    const missingFolder = await readItem(calls, id("f_none"));
    expect(missingFolder.kind).toBe("error");
  });

  test("nav_17_2_a_folder_whose_read_fails_has_no_name", async () => {
    const refused = library(1);
    refused.refuse(
      () => true,
      () => "network",
    );
    const names = new HomeFolderNames(new ServerCalls(refused.ports()));
    expect(names.of(id("f_finance"))).toBeUndefined();
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(names.of(id("f_finance"))).toBeUndefined();
    expect(refused.received).toHaveLength(1);
  });
});

describe("pages that fail after the first (NAV-17.2)", () => {
  test("nav_17_2_a_next_page_of_favorites_that_fails_keeps_what_was_read", async () => {
    const shelf = library(25);
    const ids = shelf.entries.map((each) => id(String(each["id"])));
    const favorites = new Favorites(new ServerCalls(shelf.ports()), () => ids);
    await favorites.load();
    shelf.refuse(
      () => true,
      () => "network",
    );
    expect(await favorites.more()).toBe(0);
    expect(favorites.state).toBe("ready");
    expect(favorites.items).toHaveLength(20);
    expect(favorites.failure?.cause).toBe("connection.lost");
  });

  test("nav_21_5_a_favorite_added_while_the_list_is_read_or_read_again_is_read_too", async () => {
    const shelf = library(3);
    let ids = [id("d_00")];
    const favorites = new Favorites(new ServerCalls(shelf.ports()), () => ids);
    const first = favorites.load();
    ids = [id("d_01"), id("d_00")];
    await favorites.follow();
    await first;
    expect(favorites.items.map(homeKey)).toEqual(["entry d_01", "entry d_00"]);
    const again = favorites.refresh();
    ids = [id("d_02"), id("d_01"), id("d_00")];
    await again;
    expect(favorites.items.map(homeKey)).toEqual(["entry d_02", "entry d_01", "entry d_00"]);
    expect(shelf.sent("GET", "/entries/d_02")).toHaveLength(1);
  });

  test("nav_21_5_a_list_that_changes_is_read_only_for_what_is_new_and_only_once_it_was_read", async () => {
    const shelf = library(2);
    let ids = [id("d_00")];
    const favorites = new Favorites(new ServerCalls(shelf.ports()), () => ids);
    await favorites.follow();
    expect(shelf.received).toHaveLength(0);
    await favorites.load();
    ids = [id("d_00"), id("d_01")];
    await favorites.follow();
    expect(shelf.sent("GET", "/entries/d_00")).toHaveLength(1);
    expect(shelf.sent("GET", "/entries/d_01")).toHaveLength(1);
  });
});

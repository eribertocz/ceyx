// @vitest-environment jsdom
// The parts of Home of 0.3.0 one by one (NAV-17.2, NAV-17.3, NAV-12.2, NAV-16.3): what a failed
// read shows, what an item leads to, Favorites and the results of a search in pages, and a page
// that fails after the first.
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { afterEach, describe, expect, test } from "vitest";

import type { Text } from "../../../src/base_components";
import { ServerCalls } from "../../../src/server_client/calls/index";
import type { Words } from "../../../src/shell/announce";
import { Favorites, SearchResults, homeHref, readItem } from "../../../src/shell/home";
import { shownHomeFailure } from "../../../src/shell/home/failure";
import { homeFolder, homeIcon, homeKind } from "../../../src/shell/home/items";
import { HomeFolderNames, placeText } from "../../../src/shell/home/names.svelte";
import Home from "../../../src/shell/Home.svelte";
import { Library, entry, errorAnswer, folder } from "../../administration/library";
import { english, id } from "../../administration/ports.svelte";

afterEach(() => {
  cleanup();
});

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

describe("pages that fail after the first (NAV-17.2, NAV-17.3)", () => {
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

  test("nav_17_3_a_next_page_of_results_that_fails_keeps_what_was_read", async () => {
    const shelf = library(60);
    const results = new SearchResults(new ServerCalls(shelf.ports()), "sales");
    expect(await results.load()).toBe(50);
    shelf.refuse(
      () => true,
      () => "network",
    );
    expect(await results.more()).toBe(0);
    expect(results.state).toBe("ready");
    expect(results.items).toHaveLength(50);
  });

  test("nav_17_3_the_results_load_more_say_their_count_and_a_failed_search_offers_retry", async () => {
    globalThis.innerWidth = 1440;
    const shelf = library(60);
    shelf.refuse(
      (request) => request.path === "/search",
      () => "network",
      1,
    );
    const said: string[] = [];
    render(Home, {
      props: {
        source: {
          calls: new ServerCalls(shelf.ports()),
          favorites: () => [],
          search: "sales",
          formats: "en-US",
          say: (words: Text | Words) =>
            said.push(
              typeof words === "object" && "kind" in words
                ? String(Reflect.get(words, "heading") ?? "")
                : english(words),
            ),
          open: () => undefined,
        },
      },
    });
    await fireEvent.click(await screen.findByRole("button", { name: "Retry" }));
    await screen.findByRole("link", { name: "Sales 00" });
    await fireEvent.click(screen.getByRole("button", { name: "Load 50 more" }));
    await waitFor(() => expect(said).toContain("60 results shown"));
    expect(screen.queryByRole("button", { name: /^Load/ })).toBeNull();
  });

  test("nav_17_3_escape_on_home_without_a_search_opens_nothing", async () => {
    const opened: string[] = [];
    render(Home, {
      props: {
        source: {
          calls: new ServerCalls(library(1).ports()),
          favorites: () => [id("d_00")],
          search: undefined,
          formats: "en-US",
          say: () => undefined,
          open: (href: string) => opened.push(href),
        },
      },
    });
    const box = screen.getByRole("searchbox");
    await fireEvent.input(box, { target: { value: "x" } });
    await fireEvent.keyDown(box, { key: "Escape" });
    expect(opened).toEqual([]);
    expect((await screen.findByRole("article")).querySelector(".menu")).toBeNull();
  });
});

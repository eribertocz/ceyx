// @vitest-environment jsdom
// Search (NAV-21.4, NAV-17.3, NAV-17.4, NAV-12.6): the screen and its field, the results that
// follow what is typed, one search after a rest or at once with Enter, the answer of an earlier
// text never shown, the part of a name that matches, and what a failure keeps.
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { tick } from "svelte";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";

import { REST_DELAY, type Text } from "../../../src/base_components";
import { ServerCalls } from "../../../src/server_client/calls/index";
import type { Words } from "../../../src/shell/announce";
import { Search, SearchScreen, matchIn, searchHref } from "../../../src/shell/search";
import { Library, entry, folder } from "../../administration/library";
import { english } from "../../administration/ports.svelte";

beforeEach(() => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

/** A library of `count` dashboards in Finance, and one about a store. */
function shelf(count: number): Library {
  return new Library(
    [folder("f_finance", "Finance", ["view"])],
    [
      ...Array.from({ length: count }, (_, index) =>
        entry(
          `d_${String(index).padStart(2, "0")}`,
          `Sales ${String(index).padStart(2, "0")}`,
          "f_finance",
          ["view"],
        ),
      ),
      entry("d_store", "Store margin", "f_finance", ["view"]),
    ],
  );
}

/** Draws Search over `library` at the address of `text`, `width` px wide. */
function drawSearch(library: Library, text: string, width = 1440) {
  globalThis.innerWidth = width;
  const said: string[] = [];
  const opened: string[] = [];
  const replaced: string[] = [];
  const source = {
    calls: new ServerCalls(library.ports()),
    favorites: () => [],
    installation: undefined,
    formats: "en-US",
    say: (words: Text | Words) => {
      said.push(
        typeof words === "object" && "kind" in words
          ? words.kind === "heading"
            ? words.heading
            : english(words.text)
          : english(words),
      );
    },
    open: (href: string) => opened.push(href),
    replace: (searched: string) => replaced.push(searched),
  };
  const { rerender } = render(SearchScreen, { props: { source, text } });
  return { said, opened, replaced, rerender, field: screen.getByRole("searchbox") };
}

/** Types `text` in `field`, over what it holds. */
async function type(field: HTMLElement, text: string): Promise<void> {
  await fireEvent.input(field, { target: { value: text } });
}

/** The texts searched in `library`, in their order. */
function searched(library: Library): unknown[] {
  return library.sent("POST", "/search").map((request) => request.body["text"]);
}

describe("the address of a search (NAV-17.3)", () => {
  test("nav_17_3_the_text_without_its_spaces_and_none_for_no_text_or_one_too_long", () => {
    expect(searchHref("  sales ")).toBe("/?search=sales");
    expect(searchHref("   ")).toBeUndefined();
    expect(searchHref("x".repeat(201))).toBeUndefined();
  });
});

describe("the results (NAV-17.3, NAV-17.4, NAV-12.6)", () => {
  test("nav_17_3_the_test_case_12_the_results_in_a_list_with_columns_and_their_count_said", async () => {
    const library = shelf(3);
    const drawn = drawSearch(library, "sales");
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("Search");
    expect(drawn.field).toHaveProperty("value", "sales");
    await screen.findByRole("link", { name: "Sales 00" });
    expect(screen.getByRole("heading", { level: 2 }).textContent).toContain("Results for “sales”");
    expect(
      within(screen.getByRole("table"))
        .getAllByRole("columnheader")
        .map((each) => each.textContent?.trim()),
    ).toEqual(["Name", "Kind", "Folder", "Last published"]);
    expect(screen.getByRole("link", { name: "Sales 02" }).getAttribute("href")).toBe(
      "/folders/f_finance?item=d_02",
    );
    await waitFor(() => expect(drawn.said).toContain("3 results shown"));
    expect(searched(library)).toEqual(["sales"]);
  });

  test("nav_12_6_search_sends_its_text_to_post_search_in_pages_and_loads_the_next", async () => {
    const library = shelf(60);
    const { said } = drawSearch(library, "sales");
    await screen.findByRole("link", { name: "Sales 00" });
    expect(library.sent("POST", "/search")[0]?.body).toMatchObject({
      request: "search",
      text: "sales",
      limit: 50,
    });
    await fireEvent.click(screen.getByRole("button", { name: "Load 50 more" }));
    await waitFor(() => expect(said).toContain("60 results shown"));
    await waitFor(() => expect(said).toContain("10 more loaded"));
    expect(screen.queryByRole("button", { name: /^Load/ })).toBeNull();
  });

  test("nav_17_3_the_test_case_13_nav_21_4_no_result_no_link_back_then_escape_opens_home", async () => {
    const drawn = drawSearch(shelf(1), "nothing");
    expect(
      await screen.findByText(
        "Nothing matches “nothing”. Check the spelling or search for fewer words.",
      ),
    ).toBeTruthy();
    expect(screen.queryByRole("link")).toBeNull();
    await fireEvent.keyDown(drawn.field, { key: "Escape" });
    expect(drawn.opened).toEqual(["/"]);
  });

  test("nav_17_4_the_test_case_14_at_390_px_each_row_is_the_name_with_its_folder_under_it", async () => {
    drawSearch(shelf(2), "sales", 390);
    const link = await screen.findByRole("link", { name: "Sales 00" });
    expect(within(screen.getByRole("table")).getAllByRole("columnheader")).toHaveLength(1);
    await waitFor(() => expect(link.closest("[role='row']")?.textContent).toContain("Finance"));
  });

  test("nav_17_3_a_failed_search_offers_retry_and_a_failed_next_page_keeps_the_results", async () => {
    const library = shelf(60);
    library.refuse(
      (request) => request.path === "/search",
      () => "network",
      1,
    );
    drawSearch(library, "sales");
    await fireEvent.click(await screen.findByRole("button", { name: "Retry" }));
    await screen.findByRole("link", { name: "Sales 00" });
    library.refuse(
      (request) => request.path === "/search",
      () => "network",
      1,
    );
    await fireEvent.click(screen.getByRole("button", { name: "Load 50 more" }));
    await waitFor(() => expect(searched(library)).toHaveLength(3));
    expect(screen.getByRole("link", { name: "Sales 00" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Load 50 more" })).toBeTruthy();
  });
});

describe("what is typed (NAV-21.4)", () => {
  test("nav_21_4_the_test_case_4_one_search_after_the_rest_of_the_last_text_with_its_match_marked", async () => {
    const library = shelf(2);
    const { field, replaced } = drawSearch(library, "");
    expect(screen.queryByRole("table")).toBeNull();
    for (const text of ["s", "sto", "stor", "store"]) {
      await type(field, text);
      await vi.advanceTimersByTimeAsync(REST_DELAY - 50);
    }
    expect(searched(library)).toEqual([]);
    await vi.advanceTimersByTimeAsync(50);
    expect(searched(library)).toEqual(["store"]);
    expect(replaced).toEqual(["store"]);
    const link = await screen.findByRole("link", { name: "Store margin" });
    expect(link.querySelector("mark")?.textContent).toBe("Store");
  });

  test("nav_21_4_from_2_characters_and_enter_searches_at_once_and_the_same_text_once", async () => {
    const library = shelf(2);
    const { field } = drawSearch(library, "");
    await type(field, "s");
    await vi.advanceTimersByTimeAsync(REST_DELAY * 2);
    expect(searched(library)).toEqual([]);
    await fireEvent.keyDown(field, { key: "Enter" });
    expect(searched(library)).toEqual(["s"]);
    await fireEvent.keyDown(field, { key: "Enter" });
    await type(field, " s ");
    await type(field, "x".repeat(201));
    await vi.advanceTimersByTimeAsync(REST_DELAY * 2);
    expect(searched(library)).toEqual(["s"]);
  });

  test("nav_21_4_the_test_case_5_the_answer_to_an_earlier_text_is_never_shown", async () => {
    const library = shelf(2);
    library.held.add("/search");
    const { field, said } = drawSearch(library, "sto");
    await waitFor(() => expect(searched(library)).toEqual(["sto"]));
    await type(field, "sales");
    await vi.advanceTimersByTimeAsync(REST_DELAY);
    expect(searched(library)).toEqual(["sto", "sales"]);
    library.release();
    await screen.findByRole("link", { name: "Sales 00" });
    expect(screen.queryByRole("link", { name: "Store margin" })).toBeNull();
    expect(said).toEqual(["2 results shown"]);
  });

  test("nav_21_4_the_results_on_screen_stay_until_the_new_ones_arrive", async () => {
    const library = shelf(2);
    const { field } = drawSearch(library, "sales");
    await screen.findByRole("link", { name: "Sales 00" });
    library.held.add("/search");
    await type(field, "store");
    await vi.advanceTimersByTimeAsync(REST_DELAY);
    expect(searched(library)).toEqual(["sales", "store"]);
    expect(screen.getByRole("link", { name: "Sales 00" })).toBeTruthy();
    library.release();
    expect(await screen.findByRole("link", { name: "Store margin" })).toBeTruthy();
    expect(screen.queryByRole("link", { name: "Sales 00" })).toBeNull();
  });

  test("nav_21_4_a_field_emptied_shows_no_result_and_takes_the_text_out_of_the_address", async () => {
    const { field, replaced } = drawSearch(shelf(1), "sales");
    await screen.findByRole("link", { name: "Sales 00" });
    await type(field, "");
    expect(replaced).toEqual([""]);
    expect(screen.queryByRole("table")).toBeNull();
  });

  test("nav_21_4_an_address_shown_again_fills_the_field_and_an_empty_one_clears_it", async () => {
    const library = shelf(2);
    const { field, rerender } = drawSearch(library, "sales");
    await screen.findByRole("link", { name: "Sales 00" });
    await rerender({ text: "store" });
    expect(field).toHaveProperty("value", "store");
    expect(await screen.findByRole("link", { name: "Store margin" })).toBeTruthy();
    await rerender({ text: "" });
    expect(field).toHaveProperty("value", "");
    expect(screen.queryByRole("link")).toBeNull();
  });

  test("nav_21_4_leaving_the_screen_sends_nothing_more", async () => {
    const library = shelf(2);
    const { field } = drawSearch(library, "");
    await type(field, "store");
    cleanup();
    await vi.advanceTimersByTimeAsync(REST_DELAY * 2);
    expect(searched(library)).toEqual([]);
  });

  test("nav_21_4_more_of_no_search_adds_nothing", async () => {
    const search = new Search(new ServerCalls(shelf(0).ports()), {
      searched: () => undefined,
      arrived: () => undefined,
    });
    search.open("nothing");
    await vi.waitFor(() => expect(search.isRunning).toBe(false));
    expect(search.text).toBe("nothing");
    expect(await search.more()).toBe(0);
    await tick();
  });
});

describe("the part of a name that matches (NAV-21.4, CNV-4)", () => {
  test("nav_21_4_case_and_marks_do_not_count_and_an_n_with_tilde_is_another_letter", () => {
    expect(matchIn("Store margin", "store")).toEqual([0, 5]);
    expect(matchIn("Análisis de línea", "LINEA")).toEqual([12, 5]);
    expect(matchIn("Ano", "año")).toBeUndefined();
    expect(matchIn("Año nuevo", "AÑO")).toEqual([0, 3]);
  });

  test("nav_21_4_a_mark_after_its_letter_and_a_letter_of_two_are_kept_whole", () => {
    expect(matchIn("Cafe\u0301 noir", "cafe")).toEqual([0, 5]);
    expect(matchIn("Pro\uFB01t", "fi")).toEqual([3, 1]);
    expect(matchIn("\u0301a", "a")).toEqual([1, 1]);
  });

  test("nav_21_4_no_match_and_no_text_mark_nothing", () => {
    expect(matchIn("Sales", "margin")).toBeUndefined();
    expect(matchIn("Sales", "")).toBeUndefined();
  });
});

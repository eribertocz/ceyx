// @vitest-environment jsdom
// Home of 0.3.0 (NAV-17, NAV-12): its parts, Favorites in pages of 20 with what is no longer seen
// left out, search from its field and its results, and the phone; with the test cases of NAV-17.
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, describe, expect, test } from "vitest";

import type { Text } from "../../../src/base_components";
import type { Identifier } from "../../../src/contracts";
import { ServerCalls } from "../../../src/server_client/calls/index";
import type { Words } from "../../../src/shell/announce";
import { searchHref } from "../../../src/shell/home";
import Home from "../../../src/shell/Home.svelte";
import { Library, entry, folder, notFound } from "../../administration/library";
import { english, id } from "../../administration/ports.svelte";
import HomeHarness from "./HomeHarness.svelte";

afterEach(() => {
  cleanup();
});

/** A library of `count` dashboards in Finance, and the folders Company and Finance. */
function withDashboards(count: number): Library {
  return new Library(
    [
      folder("f_company", "Company", ["view"]),
      folder("f_finance", "Finance", ["view"], { parent: "f_company" }),
    ],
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

/** What a drawn Home said and opened. */
interface Drawn {
  readonly said: string[];
  readonly opened: string[];
}

/** Draws Home over `library`, with `favorites`, on `search` when given, `width` px wide. */
function drawHome(
  library: Library,
  favorites: readonly Identifier[],
  search?: string,
  width = 1440,
): Drawn {
  globalThis.innerWidth = width;
  const said: string[] = [];
  const opened: string[] = [];
  render(HomeHarness, {
    props: {
      source: {
        calls: new ServerCalls(library.ports()),
        favorites: () => favorites,
        search,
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
        open: (href: string) => {
          opened.push(href);
        },
      },
    },
  });
  return { said, opened };
}

describe("the parts of Home (NAV-17.1, NAV-12.1)", () => {
  test("nav_17_1_the_hidden_h1_the_search_field_then_favorites_and_no_other_section", async () => {
    drawHome(withDashboards(1), []);
    const heading = screen.getByRole("heading", { level: 1 });
    expect(heading.textContent?.trim()).toBe("Home");
    expect(screen.getByRole("searchbox", { name: "Search the library" })).toBeTruthy();
    expect(screen.getByRole("heading", { level: 2 }).textContent?.trim()).toBe("Favorites");
    expect(screen.getByRole("heading", { level: 2 }).id).toBe("favorites");
    expect(document.body.textContent).not.toContain(english("home.empty"));
    await screen.findByText(english("home.favorites.empty"));
  });

  test("nav_12_1_home_of_0_2_0_without_a_source_keeps_its_title", () => {
    render(Home);
    expect(screen.getByRole("heading", { level: 1 }).textContent?.trim()).toBe("Home");
    expect(screen.queryByRole("searchbox")).toBeNull();
  });
});

describe("Favorites (NAV-17.2, NAV-12.2)", () => {
  test("nav_17_2_the_test_case_10_23_favorites_give_20_cards_then_load_3_more", async () => {
    const library = withDashboards(23);
    const favorites = library.entries.map((each) => id(String(each["id"])));
    const drawn = drawHome(library, favorites);
    await waitFor(() => expect(screen.getAllByRole("article")).toHaveLength(20));
    for (const absent of ["Recent", "Shared with me", "To repair"]) {
      expect(document.body.textContent).not.toContain(absent);
    }
    await fireEvent.click(screen.getByRole("button", { name: "Load 3 more" }));
    await waitFor(() => expect(screen.getAllByRole("article")).toHaveLength(23));
    expect(screen.queryByRole("button", { name: /^Load/ })).toBeNull();
    await waitFor(() => expect(drawn.said).toContain("3 more loaded"));
  });

  test("nav_17_2_the_test_case_11_no_favorites_is_a_muted_line_not_an_error", async () => {
    drawHome(withDashboards(0), []);
    const line = await screen.findByText(english("home.favorites.empty"));
    expect(line.closest("[data-state='error']")).toBeNull();
    expect(line.className).toContain("empty");
  });

  test("nav_17_2_a_card_has_its_icon_name_link_place_and_menu", async () => {
    const library = withDashboards(1);
    drawHome(library, [id("f_finance"), id("d_00"), id("f_company")]);
    const cards = await screen.findAllByRole("article");
    expect(cards).toHaveLength(3);
    const [financeCard, salesCard, companyCard] = cards;
    expect(
      within(financeCard ?? document.body)
        .getByRole("link", { name: "Finance" })
        .getAttribute("href"),
    ).toBe("/folders/f_finance");
    expect(
      within(salesCard ?? document.body)
        .getByRole("link", { name: "Sales 00" })
        .getAttribute("href"),
    ).toBe("/folders/f_finance?item=d_00");
    await waitFor(() => expect(salesCard?.textContent).toContain("Finance"));
    expect(companyCard?.textContent).toContain("Top level");
    expect(salesCard?.querySelector("[data-icon='layout-dashboard']")).not.toBeNull();
    expect(financeCard?.querySelector("[data-icon='folder']")).not.toBeNull();
    expect(salesCard?.querySelector("[data-menu='d_00']")).not.toBeNull();
    expect(library.sent("GET", "/folders/f_finance").length).toBeLessThanOrEqual(2);
  });

  test("nav_12_2_an_item_no_longer_seen_is_left_out_without_a_count", async () => {
    const library = withDashboards(2);
    library.refuse((request) => request.path === "/entries/d_01", notFound);
    drawHome(library, [id("d_00"), id("d_01")]);
    await waitFor(() => expect(screen.getAllByRole("article")).toHaveLength(1));
    expect(document.body.textContent).not.toMatch(/\b1\b.*hidden/);
  });

  test("nav_17_2_a_failed_read_is_the_error_state_with_retry", async () => {
    const library = withDashboards(1);
    library.refuse(
      (request) => request.path === "/entries/d_00",
      () => "network",
      1,
    );
    drawHome(library, [id("d_00")]);
    await fireEvent.click(await screen.findByRole("button", { name: "Retry" }));
    expect(await screen.findByRole("article")).toBeTruthy();
  });
});

describe("search (NAV-17.3, NAV-17.4, NAV-12.6)", () => {
  test("nav_17_3_enter_opens_the_search_with_its_spaces_removed_and_no_text_does_nothing", async () => {
    expect(searchHref("  sales ")).toBe("/?search=sales");
    expect(searchHref("   ")).toBeUndefined();
    expect(searchHref("x".repeat(201))).toBeUndefined();
    const drawn = drawHome(withDashboards(1), []);
    const box = screen.getByRole("searchbox", { name: "Search the library" });
    await fireEvent.keyDown(box, { key: "Enter" });
    expect(drawn.opened).toEqual([]);
    await fireEvent.input(box, { target: { value: "  sales " } });
    await fireEvent.keyDown(box, { key: "Enter" });
    expect(drawn.opened).toEqual(["/?search=sales"]);
  });

  test("nav_17_3_the_test_case_12_the_results_in_a_list_with_columns_and_their_count_said", async () => {
    const library = withDashboards(3);
    const drawn = drawHome(library, [], "sales");
    expect(screen.getByRole("searchbox")).toHaveProperty("value", "sales");
    expect(screen.getByRole("heading", { level: 2 }).textContent).toContain("Results for “sales”");
    await screen.findByRole("link", { name: "Sales 00" });
    const table = screen.getByRole("table");
    expect(
      within(table)
        .getAllByRole("columnheader")
        .map((each) => each.textContent?.trim()),
    ).toEqual(["Name", "Kind", "Folder", "Last published"]);
    expect(screen.getByRole("link", { name: "Sales 02" }).getAttribute("href")).toBe(
      "/folders/f_finance?item=d_02",
    );
    await waitFor(() => expect(drawn.said).toContain("3 results shown"));
    expect(library.sent("POST", "/search")[0]?.body["text"]).toBe("sales");
  });

  test("nav_12_6_search_sends_its_text_to_post_search_in_pages", async () => {
    const library = withDashboards(60);
    drawHome(library, [], "sales");
    await screen.findByRole("link", { name: "Sales 00" });
    const sent = library.sent("POST", "/search");
    expect(sent).toHaveLength(1);
    expect(sent[0]?.body).toMatchObject({ request: "search", text: "sales", limit: 50 });
  });

  test("nav_17_3_the_test_case_13_no_result_then_escape_opens_home", async () => {
    const drawn = drawHome(withDashboards(1), [], "nothing");
    expect(
      await screen.findByText(
        "Nothing matches “nothing”. Check the spelling or search for fewer words.",
      ),
    ).toBeTruthy();
    expect(screen.getByRole("link", { name: "Back to Home" }).getAttribute("href")).toBe("/");
    const box = screen.getByRole("searchbox");
    await fireEvent.keyDown(box, { key: "Escape" });
    expect(drawn.opened).toEqual(["/"]);
  });

  test("nav_17_4_the_test_case_14_at_390_px_each_row_is_the_name_with_its_folder_under_it", async () => {
    drawHome(withDashboards(2), [], "sales", 390);
    const link = await screen.findByRole("link", { name: "Sales 00" });
    expect(within(screen.getByRole("table")).getAllByRole("columnheader")).toHaveLength(1);
    await waitFor(() => expect(link.closest("[role='row']")?.textContent).toContain("Finance"));
  });

  test("nav_17_4_at_390_px_the_cards_of_favorites_are_one_column", async () => {
    drawHome(withDashboards(1), [id("d_00")], undefined, 390);
    await screen.findByRole("article");
    expect(document.querySelector(".cards[data-narrow]")).not.toBeNull();
  });
});

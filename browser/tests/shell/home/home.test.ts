// @vitest-environment jsdom
// Home (NAV-17, NAV-12, NAV-21.3, NAV-21.5): its parts, Favorites in pages of 20 with what is no longer seen
// left out, its star, search from its field, and the phone; with the test cases of NAV-17.
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, describe, expect, test } from "vitest";

import type { Text } from "../../../src/base_components";
import type { Identifier } from "../../../src/contracts";
import { ServerCalls } from "../../../src/server_client/calls/index";
import type { Words } from "../../../src/shell/announce";
import { Library, entry, folder, notFound } from "../../administration/library";
import { english, id } from "../../administration/ports.svelte";
import { homeKey, type HomeItem } from "../../../src/shell/home/items";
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
  /** The identifiers of the items whose star was pressed. */
  readonly starred: string[];
  /** Draws it again with other properties. */
  readonly rerender: (properties: { readonly round: number }) => Promise<void>;
}

/** Draws Home over `library`, with `favorites`, `width` px wide, of `installation`. */
function drawHome(
  library: Library,
  favorites: readonly Identifier[],
  width = 1440,
  installation?: string,
): Drawn {
  globalThis.innerWidth = width;
  const said: string[] = [];
  const opened: string[] = [];
  const starred: string[] = [];
  const { rerender } = render(HomeHarness, {
    props: {
      source: {
        calls: new ServerCalls(library.ports()),
        installation,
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
        replace: () => undefined,
      },
      favorites,
      onStar: (item: HomeItem) => starred.push(homeKey(item)),
    },
  });
  return { said, opened, starred, rerender };
}

describe("the parts of Home (NAV-17.1, NAV-12.1)", () => {
  test("nav_12_1_nav_17_1_nav_21_3_the_question_the_search_field_then_favorites_and_no_other_section", async () => {
    drawHome(withDashboards(1), []);
    const heading = screen.getByRole("heading", { level: 1 });
    expect(heading.textContent?.trim()).toBe("What do you want to find?");
    expect(screen.getByRole("searchbox", { name: "Search the library" })).toBeTruthy();
    expect(screen.getByRole("heading", { level: 2 }).textContent?.trim()).toBe("Favorites");
    expect(screen.getByRole("heading", { level: 2 }).id).toBe("favorites");
    expect(document.body.textContent).not.toContain(english("home.empty"));
    await screen.findByText(english("home.favorites.empty"));
  });

  test("nav_21_3_under_the_question_the_name_of_the_installation_and_without_one_no_line", () => {
    drawHome(withDashboards(1), [], 1440, "Andina");
    const what = english({ key: "home.question.what", arguments: { name: "Andina" } });
    expect(screen.getByText(what)).toBeTruthy();
    cleanup();
    drawHome(withDashboards(1), []);
    expect(document.querySelector("h1 + p")).toBeNull();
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
    expect(line.className).toContain("ceyx-muted");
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
    expect(salesCard?.querySelector("[data-kind='dashboard']")).not.toBeNull();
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

describe("the star of a card (NAV-21.5) and what changed elsewhere", () => {
  /** The stars of the cards, in their order. */
  function stars(): HTMLElement[] {
    return screen.queryAllByRole("button", { name: english("item.favorite.remove") });
  }

  test("nav_21_5_a_star_takes_its_item_out_and_the_focus_goes_to_the_next_one_then_to_favorites", async () => {
    const library = withDashboards(2);
    const drawn = drawHome(library, [id("d_00"), id("d_01")]);
    await waitFor(() => expect(stars()).toHaveLength(2));
    await fireEvent.click(stars()[1] ?? document.body);
    await waitFor(() => expect(drawn.starred).toEqual(["entry d_01"]));
    await waitFor(() => expect(document.activeElement).toBe(stars()[0]));
    expect(stars()).toHaveLength(1);
    await fireEvent.click(stars()[0] ?? document.body);
    await waitFor(() => expect(document.activeElement?.id).toBe("favorites"));
    expect(screen.getByText(english("home.favorites.empty"))).toBeTruthy();
  });

  test("nav_21_3_the_count_of_favorites_beside_the_heading_once_every_one_was_read", async () => {
    const library = withDashboards(23);
    drawHome(
      library,
      library.entries.map((each) => id(String(each["id"]))),
    );
    await waitFor(() => expect(screen.getAllByRole("article")).toHaveLength(20));
    const heading = screen.getByRole("heading", { level: 2 });
    expect(heading.nextElementSibling).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Load 3 more" }));
    await waitFor(() => expect(heading.nextElementSibling?.textContent).toBe("23"));
  });

  test("nav_18_4_an_act_on_an_item_reads_the_favorites_again_while_they_stay", async () => {
    const library = withDashboards(1);
    const { rerender } = drawHome(library, [id("d_00")]);
    await screen.findByRole("link", { name: "Sales 00" });
    const renamed = library.entries[0];
    if (renamed !== undefined) {
      renamed["name"] = "Margin";
    }
    await rerender({ round: 1 });
    expect(screen.getByRole("link", { name: "Sales 00" })).toBeTruthy();
    expect(await screen.findByRole("link", { name: "Margin" })).toBeTruthy();
    library.refuse(
      (request) => request.path === "/entries/d_00",
      () => "network",
    );
    await rerender({ round: 2 });
    await waitFor(() => expect(library.sent("GET", "/entries/d_00")).toHaveLength(3));
    expect(screen.getByRole("link", { name: "Margin" })).toBeTruthy();
  });
});

describe("the hero of Home (NAV-21.3, NAV-17.3)", () => {
  test("nav_21_3_nav_17_3_enter_in_the_field_of_the_hero_opens_search_and_no_text_does_nothing", async () => {
    const { opened } = drawHome(withDashboards(1), []);
    const box = screen.getByRole("searchbox", { name: "Search the library" });
    await fireEvent.keyDown(box, { key: "Enter" });
    expect(opened).toEqual([]);
    await fireEvent.input(box, { target: { value: "  sales " } });
    await fireEvent.keyDown(box, { key: "Enter" });
    expect(opened).toEqual(["/?search=sales"]);
  });

  test("nav_17_4_at_390_px_the_cards_of_favorites_are_one_column", async () => {
    drawHome(withDashboards(1), [id("d_00")], 390);
    await screen.findByRole("article");
    expect(screen.getByRole("list").getAttribute("data-narrow")).toBe("");
  });
});

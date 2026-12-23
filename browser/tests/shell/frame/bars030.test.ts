// @vitest-environment jsdom
// The bars of 0.3.0 (NAV-16.2, NAV-16.4, NAV-2.6, NAV-2.1): the items of the left bar and of the
// bottom bar and More, the pinned items with those no longer seen left out and their error line,
// the search field of the top bar, the person's menu of 0.3.0, and the read tried again after the
// limit (NAV-16.5), with the test cases of NAV-16 they cover.
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { createRawSnippet } from "svelte";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";

import type { Text } from "../../../src/base_components";
import type { Identifier } from "../../../src/contracts";
import { ServerCalls } from "../../../src/server_client/calls/index";
import { currentOf, leftItems, moreItems } from "../../../src/shell/frame/items";
import { personMenuOf030 } from "../../../src/shell/frame/menu";
import { retryingListener, retryingText } from "../../../src/shell/frame/retrying";
import { Library, entry, errorAnswer, folder, notFound } from "../../administration/library";
import { english, id } from "../../administration/ports.svelte";
import Frame030 from "./Frame030.svelte";

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

/** A library with a folder, a personal folder and two dashboards. */
function pinnable(): Library {
  return new Library(
    [folder("f_sales", "Sales", ["view"]), folder("p_own", "Mariana Rojas", ["view"])],
    [
      entry("d_budget", "Budget review", "f_sales", ["view"]),
      entry("d_cash", "Cash", "f_sales", ["view"]),
    ],
  );
}

beforeEach(() => {
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe(): void {}
      disconnect(): void {}
    },
  );
});

/** The screen of the harness. */
const SCREEN = createRawSnippet(() => ({ render: () => "<p>Screen</p>" }));

/** Draws the frame of 0.3.0 `width` px wide over `library`. */
function drawFrame(
  library: Library,
  pinned: readonly Identifier[],
  width: number,
  areas: readonly string[] = [],
  path = "/folders",
  isTrashOpen = false,
) {
  globalThis.innerWidth = width;
  const opened: string[] = [];
  render(Frame030, {
    props: {
      calls: new ServerCalls(library.ports()),
      pinned,
      areas,
      isTrashOpen,
      path,
      onOpen: (href: string) => opened.push(href),
      children: SCREEN,
    },
  });
  return opened;
}

describe("the items of the bars (NAV-16.2, NAV-2.7)", () => {
  test("nav_16_2_the_test_case_4_an_author_has_home_folders_favorites_and_no_administration", () => {
    const author = { areas: [], isTrashOpen: false };
    expect(leftItems(author).map((link) => [english(link.text), link.icon])).toEqual([
      ["Home", "house"],
      ["Dashboards", "layout-dashboard"],
      ["Favorites", "star"],
    ]);
    expect(moreItems(author).map((link) => english(link.text))).toEqual(["Favorites"]);
    const administrator = { areas: ["people"], isTrashOpen: true };
    expect(moreItems(administrator).map((link) => link.href)).toEqual([
      "/#favorites",
      "/trash",
      "/admin",
    ]);
    expect(leftItems(administrator).map((link) => link.href)).toEqual([
      "/",
      "/folders",
      "/#favorites",
      "/admin",
    ]);
  });

  test("nav_16_2_the_left_bar_expands_and_its_pinned_items_show_their_names", async () => {
    drawFrame(pinnable(), [id("f_sales")], 834);
    const bar = screen.getByRole("navigation", { name: "Main navigation" });
    expect(bar.getAttribute("data-width")).toBe("collapsed");
    await fireEvent.click(within(bar).getByRole("button", { name: "Expand the bar" }));
    expect(bar.getAttribute("data-width")).toBe("expanded");
    const list = await screen.findByRole("list", { name: "Pinned" });
    const link = await within(list).findByRole("link", { name: "Sales" });
    expect(link.closest("li")?.getAttribute("data-width")).toBe("expanded");
    expect(link.closest("li")?.querySelector("[data-icon='folder']")).not.toBeNull();
  });

  test("nav_16_2_the_item_of_the_screen_shown_is_the_current_one", () => {
    expect(currentOf("/")).toBe("home");
    expect(currentOf("/", "", "#favorites")).toBe("favorites");
    expect(currentOf("/folders/f_sales")).toBe("folders");
    expect(currentOf("/admin/folders")).toBe("administration");
    expect(currentOf("/preferences")).toBeUndefined();
    expect(currentOf("/trash")).toBe("trash");
    expect(currentOf("/", "?search=")).toBe("search");
  });

  test("nav_16_2_at_1440_px_the_left_bar_and_the_search_field_of_the_top_bar", async () => {
    const opened = drawFrame(pinnable(), [], 1440);
    const bar = screen.getByRole("navigation", { name: "Main navigation" });
    expect(
      within(bar)
        .getAllByRole("link")
        .map((link) => link.textContent?.trim()),
    ).toEqual(["Home", "Dashboards", "Favorites"]);
    expect(within(bar).queryByRole("link", { name: "Trash bin" })).toBeNull();
    expect(within(bar).getByRole("link", { name: "Dashboards" }).getAttribute("aria-current")).toBe(
      "page",
    );
    expect(within(bar).getByRole("link", { name: "Home" }).getAttribute("aria-current")).toBeNull();
    const field = within(screen.getByRole("banner")).getByRole("searchbox", {
      name: "Search the library",
    });
    await fireEvent.input(field, { target: { value: "  sales " } });
    await fireEvent.keyDown(field, { key: "Enter" });
    expect(opened).toEqual(["/?search=sales"]);
    await fireEvent.input(field, { target: { value: "   " } });
    await fireEvent.keyDown(field, { key: "Enter" });
    expect(opened).toEqual(["/?search=sales"]);
  });

  test("nav_16_2_the_test_case_4_at_390_px_nav_21_2_home_dashboards_search_and_more_holding_favorites", async () => {
    drawFrame(pinnable(), [], 390, [], "/");
    const bar = screen.getByRole("navigation", { name: "Main navigation" });
    expect(within(bar).getByRole("link", { name: "Home" }).getAttribute("aria-current")).toBe(
      "page",
    );
    expect(within(screen.getByRole("banner")).queryByRole("searchbox")).toBeNull();
    expect(
      within(bar)
        .getAllByRole("link")
        .map((link) => [link.textContent?.trim(), link.getAttribute("href")]),
    ).toEqual([
      ["Home", "/"],
      ["Dashboards", "/folders"],
      ["Search", "/?search="],
    ]);
    await fireEvent.click(within(bar).getByRole("button", { name: "More" }));
    const menu = await screen.findByRole("menu");
    expect(
      within(menu)
        .getAllByRole("menuitem")
        .map((item) => item.textContent?.trim()),
    ).toEqual(["Favorites"]);
  });

  test("nav_16_2_at_390_px_nav_21_2_the_test_case_2_more_holds_the_trash_bin_and_the_pinned_items_after_favorites", async () => {
    drawFrame(pinnable(), [id("d_budget")], 390, ["folders"], "/trash", true);
    const bar = screen.getByRole("navigation", { name: "Main navigation" });
    await waitFor(() => expect(document.body.textContent).toContain("Budget review"));
    await fireEvent.click(within(bar).getByRole("button", { name: "More" }));
    const menu = await screen.findByRole("menu");
    const items = within(menu).getAllByRole("menuitem");
    expect(items.map((item) => item.textContent?.trim())).toEqual([
      "Favorites",
      "Trash bin",
      "Administration",
      "Budget review",
    ]);
    expect(within(bar).getByRole("button", { name: "More" }).getAttribute("aria-current")).toBe(
      "true",
    );
    expect(items[3]?.getAttribute("href")).toBe("/folders/f_sales?item=d_budget");
  });

  test("nav_16_2_at_390_px_home_is_not_current_on_another_screen", () => {
    drawFrame(pinnable(), [], 390, [], "/folders");
    const home = within(screen.getByRole("navigation", { name: "Main navigation" })).getByRole(
      "link",
      {
        name: "Home",
      },
    );
    expect(home.getAttribute("aria-current")).toBeNull();
  });

  test("nav_16_2_the_persons_menu_holds_your_activity_after_preferences", () => {
    expect(personMenuOf030("https://help.example.org").map((item) => english(item.text))).toEqual([
      "Preferences",
      "Your activity",
      "Help",
      "Keyboard shortcuts",
      "Sign out",
    ]);
    expect(personMenuOf030(undefined)[1]).toEqual({
      href: "/activity",
      text: "screen.activity",
      icon: "activity",
    });
  });
});

describe("the pinned items (NAV-16.4, NAV-2.6, NAV-16.3)", () => {
  test("nav_16_4_the_test_case_6_three_pinned_one_no_longer_visible_gives_two_links", async () => {
    const library = pinnable();
    library.refuse((request) => request.path === "/entries/d_cash", notFound);
    drawFrame(library, [id("d_budget"), id("d_cash"), id("p_own")], 1440);
    const list = await screen.findByRole("list", { name: "Pinned" });
    await waitFor(() => expect(within(list).getAllByRole("link")).toHaveLength(2));
    const [budget, own] = within(list).getAllByRole("link");
    expect(budget?.getAttribute("href")).toBe("/folders/f_sales?item=d_budget");
    expect(own?.getAttribute("href")).toBe("/folders/p_own");
    expect(own?.closest("li")?.querySelector("[data-icon='folder-lock']")).not.toBeNull();
    expect(document.body.textContent).not.toContain(english("frame.pinned.error"));
  });

  test("nav_16_4_a_collapsed_pinned_item_shows_its_name_as_its_tooltip", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    drawFrame(pinnable(), [id("f_sales"), id("d_cash")], 834);
    const list = await screen.findByRole("list", { name: "Pinned" });
    const link = await within(list).findByRole("link", { name: "Cash" });
    const tooltip = within(list).getByText("Cash", { selector: '[role="tooltip"]' });
    expect(tooltip.hidden).toBe(true);
    link.focus();
    await vi.advanceTimersByTimeAsync(1_000);
    expect(tooltip.hidden).toBe(false);
    await fireEvent.keyDown(window, { key: "Escape" });
    expect(tooltip.hidden).toBe(true);
    vi.useRealTimers();
  });

  test("nav_2_6_the_pinned_items_are_in_the_persons_order_and_one_no_longer_seen_is_left_out", async () => {
    const library = pinnable();
    library.refuse((request) => request.path === "/folders/p_own", notFound);
    drawFrame(library, [id("d_cash"), id("p_own"), id("f_sales"), id("d_budget")], 1440);
    const list = await screen.findByRole("list", { name: "Pinned" });
    await waitFor(() =>
      expect(
        within(list)
          .getAllByRole("link")
          .map((link) => link.textContent?.trim()),
      ).toEqual(["Cash", "Sales", "Budget review"]),
    );
    expect(screen.queryByRole("status")).toBeNull();
  });

  test("nav_16_4_a_read_that_fails_otherwise_is_one_line_and_retry", async () => {
    const library = pinnable();
    library.refuse(
      (request) => request.path === "/entries/d_budget",
      () => "network",
      1,
    );
    drawFrame(library, [id("d_budget")], 1440);
    expect(await screen.findByText(english("frame.pinned.error"))).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Retry" }));
    expect(await screen.findByRole("link", { name: "Budget review" })).toBeTruthy();
  });

  test("nav_16_4_while_read_one_skeleton_row_per_item", () => {
    const library = pinnable();
    library.held.add("/entries/d_budget");
    drawFrame(library, [id("d_budget"), id("f_sales")], 1440);
    const list = screen.getByRole("list", { name: "Pinned" });
    expect(list.getAttribute("aria-busy")).toBe("true");
    expect(list.querySelectorAll(".ceyx-skeleton")).toHaveLength(2);
  });
});

describe("a read tried again after the limit (NAV-16.5)", () => {
  test("nav_16_5_the_seconds_are_whole_rounded_up", () => {
    expect(english(retryingText(3, String))).toBe(
      "Too many requests at once. Trying again in 3 seconds.",
    );
    expect(english(retryingText(0.2, String))).toBe(
      "Too many requests at once. Trying again in 1 second.",
    );
  });

  test("nav_16_5_the_test_case_7_said_once_then_the_read_succeeds_and_nothing_more", async () => {
    const library = pinnable();
    library.refuse(
      (request) => request.path === "/folders/f_sales",
      () => errorAnswer("CYX_ADM_TOO_MANY_REQUESTS", "too_many_requests", 429, 3),
      1,
    );
    const said: string[] = [];
    const calls = new ServerCalls(
      library.ports(),
      retryingListener((text: Text) => said.push(english(text)), "en-US"),
    );
    const called = await calls.library().folder(id("f_sales"), "act");
    expect(called.kind).toBe("document");
    expect(said).toEqual(["Too many requests at once. Trying again in 3 seconds."]);
  });

  test("nav_16_5_the_test_case_8_a_second_refusal_is_the_error_with_its_code", async () => {
    const library = pinnable();
    library.refuse(
      (request) => request.path === "/folders/f_sales",
      () => errorAnswer("CYX_ADM_TOO_MANY_REQUESTS", "too_many_requests", 429, 3),
    );
    const said: string[] = [];
    const calls = new ServerCalls(
      library.ports(),
      retryingListener((text: Text) => said.push(english(text)), "en-US"),
    );
    const called = await calls.library().folder(id("f_sales"), "act");
    expect(called.kind === "error" ? called.error.error.code : called.kind).toBe(
      "CYX_ADM_TOO_MANY_REQUESTS",
    );
    expect(said).toHaveLength(1);
  });
});

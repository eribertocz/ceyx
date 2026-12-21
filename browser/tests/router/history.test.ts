// The navigation without loading the page (NAV-1.7, NAV-16.1): opening a folder, a place or a
// search adds a step to the history; sorting a list, choosing list or cards and "Load more" add
// none (NAV-8.2), so Back returns to the screen before the folder (navigation-library test case
// 3). A press on a link of a screen of the same origin is opened by the router.
import { describe, expect, test } from "vitest";

import {
  type Address,
  type HistoryPort,
  type LinkPress,
  type Location,
  Router,
  locationOf,
  memoryHistory,
  routedHref,
} from "../../src/router";

/** A history of steps that the person moves through with `back`. */
function steppedHistory(start: string): HistoryPort & {
  readonly back: () => void;
  readonly steps: () => readonly string[];
} {
  const steps: Location[] = [locationOf(start)];
  let current = 0;
  const listeners = new Set<() => void>();
  return {
    location: () => steps[current] ?? locationOf("/"),
    push: (href) => {
      steps.splice(current + 1, steps.length, locationOf(href));
      current = steps.length - 1;
    },
    replace: (href) => {
      steps[current] = locationOf(href);
    },
    listen: (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    back: () => {
      current = Math.max(0, current - 1);
      for (const listener of listeners) {
        listener();
      }
    },
    steps: () => steps.map((step) => step.path + step.query),
  };
}

describe("the history of the screens (NAV-16.1, NAV-8.2)", () => {
  test("nav_16_1_test_case_3_sorting_and_cards_add_no_step_and_back_returns_before_the_folder", () => {
    const history = steppedHistory("/");
    const router = new Router(history);
    const shown: Address[] = [];
    const stop = router.listen((address) => shown.push(address));
    router.open("/folders/f_sales");
    router.replace("/folders/f_sales");
    router.replace("/folders/f_sales");
    expect(history.steps()).toEqual(["/", "/folders/f_sales"]);
    history.back();
    expect(router.address).toEqual({ screen: "home" });
    expect(shown.map((address) => address.screen)).toEqual([
      "folders",
      "folders",
      "folders",
      "home",
    ]);
    stop();
  });

  test("nav_16_1_opening_a_folder_a_place_and_a_search_each_add_a_step", () => {
    const history = steppedHistory("/");
    const router = new Router(history);
    router.open("/folders/f_sales");
    router.open("/folders/f_sales?item=d_q3");
    router.open({ screen: "home", search: "margin" });
    expect(history.steps()).toEqual([
      "/",
      "/folders/f_sales",
      "/folders/f_sales?item=d_q3",
      "/?search=margin",
    ]);
  });

  test("nav_1_7_a_router_without_the_history_api_keeps_the_address_in_memory", () => {
    const router = new Router(memoryHistory({ path: "/preferences", query: "" }));
    expect(router.address).toEqual({ screen: "preferences" });
    const heard: string[] = [];
    const stop = router.listen((address) => heard.push(address.screen));
    router.open("/trash");
    stop();
    router.replace("/?search=sales");
    expect(router.location).toEqual({ path: "/", query: "?search=sales" });
    expect(heard).toEqual(["trash"]);
  });

  test("nav_8_2_two_listeners_are_told_and_one_stopped_leaves_the_other", () => {
    const history = steppedHistory("/");
    const router = new Router(history);
    const first: string[] = [];
    const second: string[] = [];
    const stopFirst = router.listen((address) => first.push(address.screen));
    router.listen((address) => second.push(address.screen));
    stopFirst();
    router.replace({ screen: "trash" });
    history.back();
    expect([first, second]).toEqual([[], ["trash", "trash"]]);
  });

  test("nav_1_7_a_listener_stopped_is_told_nothing_more", () => {
    const history = steppedHistory("/");
    const router = new Router(history);
    const shown: Address[] = [];
    router.listen((address) => shown.push(address))();
    router.open("/trash");
    history.back();
    expect(shown).toEqual([]);
  });
});

/** A main press on a link to `href` of `https://ceyx.example.org`. */
function press(href: string, changes: Partial<LinkPress> = {}): LinkPress {
  return {
    button: 0,
    modified: false,
    handled: false,
    link: { href: new URL(href, "https://ceyx.example.org"), target: "", download: false },
    ...changes,
  };
}

describe("a link opened without loading the page (NAV-1.7)", () => {
  const origin = "https://ceyx.example.org";

  test("nav_1_7_a_link_to_a_screen_of_the_same_origin_is_opened_by_the_router", () => {
    expect(routedHref(press("/folders/f_sales?item=d_q3"), origin)).toBe(
      "/folders/f_sales?item=d_q3",
    );
    expect(routedHref(press("/"), origin)).toBe("/");
  });

  test("nav_1_7_the_browser_follows_every_other_press", () => {
    const link = press("/folders").link;
    expect(routedHref(press("https://help.example.org/folders"), origin)).toBeUndefined();
    expect(routedHref(press("/signin"), origin)).toBeUndefined();
    expect(routedHref(press("/api/v1/me"), origin)).toBeUndefined();
    expect(routedHref(press("/folders", { modified: true }), origin)).toBeUndefined();
    expect(routedHref(press("/folders", { button: 1 }), origin)).toBeUndefined();
    expect(routedHref(press("/folders", { handled: true }), origin)).toBeUndefined();
    if (link !== undefined) {
      expect(routedHref({ ...press("/"), link: { ...link, target: "_blank" } }, origin)).toBe(
        undefined,
      );
      expect(routedHref({ ...press("/"), link: { ...link, download: true } }, origin)).toBe(
        undefined,
      );
    }
    expect(routedHref({ button: 0, modified: false, handled: false }, origin)).toBeUndefined();
  });
});

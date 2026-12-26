// @vitest-environment jsdom
// What decides a form by the room there is, and what a keyboard leaves of a window (DSG-10.3, DSG-10.4,
// DSG-5.8), with the measures a browser gives written by the test: the page of these tests has none.
import { flushSync } from "svelte";
import { afterEach, describe, expect, test, vi } from "vitest";

import {
  ColumnsRoom,
  KeptFocus,
  columnsTemplate,
  leastTemplate,
} from "../../src/base_components/columns.svelte";
import {
  besideKeyboard,
  keepFieldOverKeyboard,
  standOverKeyboard,
} from "../../src/base_components/device_keyboard";

/** What a stubbed `ResizeObserver` was given to run. */
let resized: (() => void)[] = [];

/** Gives the page a `ResizeObserver` that the test runs. */
function stubResizes(): void {
  vi.stubGlobal(
    "ResizeObserver",
    class {
      constructor(act: () => void) {
        resized.push(act);
      }
      observe(): void {
        // The test says when a size changes.
      }
      disconnect(): void {
        resized = [];
      }
    },
  );
}

/** Gives `element` the measures `values`, as the browser would. */
function measure(element: Element, values: Readonly<Record<string, number>>): void {
  for (const [name, value] of Object.entries(values)) {
    Object.defineProperty(element, name, { configurable: true, get: () => value });
  }
}

/** Gives `element` the box from `top` to `bottom`. */
function box(element: Element, top: number, bottom: number): void {
  element.getBoundingClientRect = () => new DOMRect(0, top, 100, bottom - top);
}

/** Puts `html` in the page and gives what `selector` finds there. */
function drawn(html: string, selector: string): HTMLElement {
  document.body.innerHTML = html;
  const found = document.querySelector<HTMLElement>(selector);
  if (found === null) {
    throw new Error(`no ${selector}`);
  }
  return found;
}

afterEach(() => {
  vi.unstubAllGlobals();
  document.body.innerHTML = "";
  document.body.style.cssText = "";
  resized = [];
});

describe("the columns of a list in its own room (DSG-10.3)", () => {
  test("dsg_10_3_a_column_has_its_least_width_or_the_longest_word_of_its_header", () => {
    expect(columnsTemplate([{ width: "wide" }])).toBe("minmax(calc(var(--space-48) * 3), 2fr)");
    expect(leastTemplate([{ width: "wide" }, {}])).toMatch(/^minmax\(.*, min-content\) minmax\(/u);
  });

  test("dsg_10_3_they_fit_when_their_least_is_at_most_the_room_with_a_scroll_bar", async () => {
    stubResizes();
    const room = drawn("<div id='room'></div><div id='least'></div>", "#room");
    const least = document.querySelector<HTMLElement>("#least");
    if (least === null) {
      throw new Error("no copy");
    }
    const columns = new ColumnsRoom();
    const stop = columns.follow(room, least);
    await new Promise(requestAnimationFrame);
    const fitsWith = (needed: number, whole: number, inside: number): boolean => {
      measure(least, { offsetWidth: needed });
      measure(room, { offsetWidth: whole, clientWidth: inside });
      resized.forEach((act) => act());
      flushSync();
      return columns.fits;
    };
    measure(document.documentElement, { clientWidth: innerWidth });
    expect(fitsWith(500, 500, 500)).toBe(true);
    expect(fitsWith(501, 500, 500)).toBe(false);
    // No scroll bar now: its room is counted, as the columns may bring it.
    expect(fitsWith(490, 500, 485)).toBe(false);
    measure(document.documentElement, { clientWidth: innerWidth - 15 });
    expect(fitsWith(490, 500, 485)).toBe(true);
    // A list not laid out keeps its columns.
    expect(fitsWith(490, 0, 0)).toBe(true);
    stop();
  });

  test("dsg_10_3_in_a_dialog_the_scroll_bar_is_that_of_its_body", async () => {
    stubResizes();
    const room = drawn(
      "<div id='body' style='overflow-y: auto'><div id='room'></div><div id='least'></div></div>",
      "#room",
    );
    const [body, least] = ["#body", "#least"].map((each) => document.querySelector(each));
    if (!(body instanceof HTMLElement) || !(least instanceof HTMLElement)) {
      throw new Error("no dialog");
    }
    const columns = new ColumnsRoom();
    const stop = columns.follow(room, least);
    await new Promise(requestAnimationFrame);
    measure(least, { offsetWidth: 490 });
    measure(room, { offsetWidth: 500, clientWidth: 485 });
    body.style.borderInlineWidth = "0px";
    measure(body, { offsetWidth: 515, clientWidth: 500 });
    resized.forEach((act) => act());
    expect(columns.fits).toBe(true);
    measure(body, { offsetWidth: 500, clientWidth: 500 });
    resized.forEach((act) => act());
    expect(columns.fits).toBe(false);
    stop();
  });

  test("dsg_5_8_the_focus_goes_to_what_takes_the_place_of_what_had_it", () => {
    const list = drawn(
      "<div id='list'><div role='row'><a href='/one'>One</a><span class='acts'><button>Old</button></span></div></div>",
      "#list",
    );
    const focus = new KeptFocus();
    const old = list.querySelector("button");
    old?.focus();
    focus.keep(list);
    old?.replaceWith(Object.assign(document.createElement("button"), { textContent: "New" }));
    focus.give();
    expect(document.activeElement?.textContent).toBe("New");
    focus.keep(list);
    list.querySelector(".acts")?.remove();
    focus.give();
    expect(document.activeElement?.textContent).toBe("One");
    focus.keep(list);
    focus.give();
    expect(document.activeElement?.textContent).toBe("One");
    focus.keep(null);
    list.querySelector("a")?.blur();
    focus.give();
    expect(document.activeElement).toBe(document.body);
  });
});

/** Puts a visual viewport in the page, `height` high, and gives what changes it. */
function stubSight(height: number) {
  const sight = Object.assign(new EventTarget(), { height, offsetTop: 0, scale: 1 });
  vi.stubGlobal("visualViewport", sight);
  return (next: Partial<{ height: number; offsetTop: number; scale: number }>): void => {
    Object.assign(sight, next);
    sight.dispatchEvent(new Event("resize"));
  };
}

const DIALOG = `<div class="ceyx-dialog-positioner"><div class="ceyx-dialog"><div class="body">
  <span data-component="text-field"><input /></span></div></div></div>`;

describe("the keyboard of the device (DSG-10.4)", () => {
  test("dsg_10_4_what_it_leaves_is_what_the_browser_says_is_in_sight", () => {
    const whole = { height: 800, offsetTop: 0, scale: 1 };
    expect(besideKeyboard(800, whole)).toEqual({ above: 0, below: 0 });
    expect(besideKeyboard(800, { ...whole, height: 500 })).toEqual({ above: 0, below: 300 });
    expect(besideKeyboard(800, { ...whole, height: 500, offsetTop: 100 })).toEqual({
      above: 100,
      below: 200,
    });
    expect(besideKeyboard(800, { height: 400, offsetTop: 90, scale: 2 })).toEqual({
      above: 0,
      below: 0,
    });
  });

  test("dsg_10_4_a_dialog_stands_in_what_is_left_and_comes_back", () => {
    const change = stubSight(800);
    const body = drawn(DIALOG, ".body");
    const [positioner, content, field] = [
      ".ceyx-dialog-positioner",
      ".ceyx-dialog",
      "[data-component]",
    ].map((each) => document.querySelector<HTMLElement>(each));
    if (!positioner || !content || !field) {
      throw new Error("no dialog");
    }
    Object.defineProperty(positioner, "offsetHeight", {
      get: () => (positioner.style.insetBlock === "" ? 800 : 500),
    });
    measure(content, { scrollHeight: 200, clientHeight: 200 });
    measure(body, { clientHeight: 100 });
    box(body, 0, 100);
    box(field, 60, 130);
    document.querySelector("input")?.focus();
    const { destroy } = standOverKeyboard(body);
    expect(positioner.style.insetBlock).toBe("");
    change({ height: 500 });
    expect(positioner.style.insetBlock).toBe("0px 300px");
    expect(positioner.hasAttribute("data-over-keyboard")).toBe(true);
    expect(positioner.hasAttribute("data-low")).toBe(false);
    expect(body.scrollTop).toBe(30);
    change({ height: 800 });
    expect(positioner.style.insetBlock).toBe("");
    measure(body, { clientHeight: 40 });
    box(body, 50, 90);
    change({ height: 500 });
    expect(positioner.hasAttribute("data-low")).toBe(true);
    destroy();
    change({ height: 800 });
    expect(positioner.hasAttribute("data-low")).toBe(true);
  });

  test("dsg_10_4_uxq_1_5_the_page_scrolls_until_the_field_of_a_screen_is_over_it", () => {
    const change = stubSight(innerHeight);
    const scrollBy = vi.fn<(to: ScrollToOptions) => void>();
    vi.stubGlobal("scrollBy", scrollBy);
    const field = drawn("<main><input /></main>", "input");
    const stop = keepFieldOverKeyboard();
    change({ height: innerHeight - 300 });
    expect(scrollBy).not.toHaveBeenCalled();
    field.focus();
    box(field, 0, 40);
    change({ height: innerHeight - 300 });
    expect(scrollBy).not.toHaveBeenCalled();
    box(field, innerHeight - 60, innerHeight - 20);
    change({ height: innerHeight - 300 });
    expect(scrollBy).toHaveBeenCalledWith({ top: 288, behavior: "instant" });
    expect(document.body.style.paddingBlockEnd).toBe("300px");
    change({ height: innerHeight });
    expect(document.body.style.paddingBlockEnd).toBe("");
    stop();
  });

  test("dsg_10_4_a_browser_without_a_visual_viewport_moves_nothing", () => {
    vi.stubGlobal("visualViewport", undefined);
    standOverKeyboard(drawn(DIALOG, ".body")).destroy();
    keepFieldOverKeyboard()();
    expect(document.querySelector("[data-over-keyboard]")).toBeNull();
  });
});

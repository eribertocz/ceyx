// @vitest-environment jsdom
// The focus after a list showed what another person changed (NAV-21.17): on the first of those in
// sight, or on the first of all once the list draws it, and nowhere when it never does.
import { afterEach, describe, expect, test } from "vitest";

import { focusFirstOf } from "../../src/administration/folders/sight";

/** The height of the bar at the foot of the window, which covers what is under it. */
const FOOT = 100;

/** Draws the items `keys`, one under the other from `top`, 40 px each, and gives what holds them. */
function draw(keys: readonly string[], top = 0): HTMLElement {
  document.body.innerHTML = "";
  document.documentElement.style.scrollPaddingBottom = `${String(FOOT)}px`;
  const content = document.createElement("div");
  document.body.append(content);
  for (const [index, key] of keys.entries()) {
    add(content, key, top + index * 40);
  }
  return content;
}

/** Adds the item `key` to `content`, at `top`. */
function add(content: HTMLElement, key: string, top: number): void {
  const item = document.createElement("div");
  item.dataset["key"] = key;
  const name = document.createElement("a");
  name.href = `/${key}`;
  name.textContent = key;
  name.getBoundingClientRect = () => new DOMRect(0, top, 100, 40);
  item.append(name);
  content.append(item);
}

/** The keys that were sought. */
let sought: string[] = [];

/** Keeps `key` as sought. */
function seek(key: string): void {
  sought.push(key);
}

afterEach(() => {
  sought = [];
  document.documentElement.style.scrollPaddingBottom = "";
  document.body.innerHTML = "";
});

describe("the focus on what another person changed (NAV-21.17)", () => {
  test("nav_21_17_it_goes_to_the_first_in_sight_and_nothing_scrolls", async () => {
    const content = draw(["one", "two", "three"], -40);
    expect(await focusFirstOf(content, ["one", "three"], seek)).toBe(true);
    expect(document.activeElement?.textContent).toBe("three");
    expect(sought).toEqual([]);
  });

  test("nav_21_17_what_a_bar_covers_is_not_in_sight", async () => {
    const content = draw(["one", "two"], innerHeight - FOOT - 60);
    expect(await focusFirstOf(content, ["two"], seek)).toBe(true);
    expect(sought).toEqual(["two"]);
    expect(document.activeElement?.textContent).toBe("two");
  });

  test("nav_21_17_one_the_list_has_not_drawn_is_sought_and_waited_for", async () => {
    const content = draw(["one"]);
    const focused = focusFirstOf(content, ["far"], (key) => {
      seek(key);
      setTimeout(() => {
        add(content, key, 0);
      }, 50);
    });
    expect(await focused).toBe(true);
    expect(sought).toEqual(["far"]);
    expect(document.activeElement?.textContent).toBe("far");
  });

  test("nav_21_17_without_one_to_focus_the_screen_is_told", async () => {
    const content = draw(["one"]);
    content.querySelector("a")?.remove();
    expect(await focusFirstOf(content, [], seek)).toBe(false);
    expect(await focusFirstOf(content, ["one"], seek)).toBe(false);
    expect(document.activeElement).toBe(document.body);
  });
});

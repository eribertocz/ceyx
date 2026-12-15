// @vitest-environment jsdom
// Where the focus goes when the focused element is removed (DSG-5.8), and the scroll padding that
// keeps a focused element clear of the areas that cover an edge (DSG-5.7).
import { afterEach, describe, expect, test } from "vitest";

import { focusAfterRemoval, scrollPaddingOf } from "../../src/base_components";

/** A container with a heading and a list of `count` items, each a button. */
function listOf(count: number): HTMLElement {
  const container = document.createElement("section");
  const heading = document.createElement("h2");
  heading.textContent = "heading";
  const list = document.createElement("ul");
  for (let index = 0; index < count; index += 1) {
    const item = document.createElement("li");
    const button = document.createElement("button");
    button.textContent = `item ${index}`;
    item.append(button);
    list.append(item);
  }
  container.append(heading, list);
  document.body.append(container);
  return container;
}

/** The item `index` of the list of `container`. */
function itemOf(container: HTMLElement, index: number): Element {
  const item = container.querySelectorAll("li")[index];
  if (item === undefined) {
    throw new Error(`no item ${index}`);
  }
  return item;
}

afterEach(() => {
  document.body.replaceChildren();
});

describe("focus after a removal (DSG-5.8)", () => {
  test("dsg_5_8_the_focus_moves_to_the_next_sibling", () => {
    const container = listOf(3);
    expect(focusAfterRemoval(itemOf(container, 1))?.textContent).toBe("item 2");
  });

  test("dsg_5_8_the_last_item_gives_the_focus_to_the_previous_one", () => {
    const container = listOf(3);
    expect(focusAfterRemoval(itemOf(container, 2))?.textContent).toBe("item 1");
  });

  test("dsg_5_8_the_only_item_gives_the_focus_to_the_heading_of_its_container", () => {
    const container = listOf(1);
    const target = focusAfterRemoval(itemOf(container, 0));
    expect(target?.tagName).toBe("H2");
    expect(target?.getAttribute("tabindex")).toBe("-1");
    target?.focus();
    expect(document.activeElement).toBe(target);
  });

  test("dsg_5_8_a_sibling_without_anything_to_focus_is_passed_over", () => {
    const container = listOf(3);
    itemOf(container, 2).querySelector("button")?.setAttribute("disabled", "");
    expect(focusAfterRemoval(itemOf(container, 1))?.textContent).toBe("item 0");
  });
});

describe("the focus is never covered (DSG-5.7)", () => {
  test("dsg_5_7_the_scroll_padding_of_an_edge_is_the_size_of_the_areas_covering_it", () => {
    expect(
      scrollPaddingOf([
        { edge: "top", size: 44 },
        { edge: "top", size: 32 },
        { edge: "bottom", size: 56 },
        { edge: "left", size: 120 },
      ]),
    ).toEqual({ top: 76, right: 0, bottom: 56, left: 120 });
  });

  test("dsg_5_7_a_scrolling_area_without_covering_areas_has_no_scroll_padding", () => {
    expect(scrollPaddingOf([])).toEqual({ top: 0, right: 0, bottom: 0, left: 0 });
  });
});

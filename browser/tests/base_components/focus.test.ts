// @vitest-environment jsdom
// Where the focus goes when the focused element is removed (DSG-5.8), the scroll padding that
// keeps a focused element clear of the areas that cover an edge (DSG-5.7), and the return of the
// focus to what opened a dialog once it closes (DSG-10.3).
import { cleanup, render, waitFor } from "@testing-library/svelte";
import { createRawSnippet } from "svelte";
import { afterEach, describe, expect, test, vi } from "vitest";

import {
  Dialog,
  coveringAreasOf,
  focusAfterRemoval,
  scrollPaddingOf,
} from "../../src/base_components";
import { FocusReturn } from "../../src/base_components/focus";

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

  test("uxq_1_5_a_bar_that_floats_covers_the_room_between_it_and_the_edge_too", () => {
    document.body.innerHTML = `<header data-covers="top"></header>
      <nav data-covers="bottom" style="position: fixed; bottom: 12px"></nav>`;
    const height = vi
      .spyOn(HTMLElement.prototype, "getBoundingClientRect")
      .mockReturnValue(new DOMRect(0, 0, 390, 64));
    expect(coveringAreasOf(document)).toEqual([
      { edge: "top", size: 64 },
      { edge: "bottom", size: 76 },
    ]);
    height.mockRestore();
    document.body.innerHTML = "";
  });

  test("dsg_5_7_a_scrolling_area_without_covering_areas_has_no_scroll_padding", () => {
    expect(scrollPaddingOf([])).toEqual({ top: 0, right: 0, bottom: 0, left: 0 });
  });
});

/** A button named `name`, put in the body. */
function buttonOf(name: string): HTMLButtonElement {
  const button = document.createElement("button");
  button.textContent = name;
  document.body.append(button);
  return button;
}

/**
 * The element that has the focus at the moment the element of `role` leaves the page, read when
 * the page tells its removal.
 */
function focusWhenRemoved(role: string): Promise<Element | null> {
  return new Promise((resolve) => {
    const observer = new MutationObserver(() => {
      if (document.querySelector(`[role=${role}]`) === null) {
        observer.disconnect();
        resolve(document.activeElement);
      }
    });
    observer.observe(document.body, { childList: true, subtree: true });
  });
}

/**
 * The focus returns to what opened a dialog, also when the focus moved before the browser started
 * to hold it inside: the browser's own timing never decides where it returns.
 */
describe("the focus returns to what opened a dialog (DSG-10.3, components test case 2)", () => {
  afterEach(() => {
    cleanup();
  });

  for (const kind of ["dialog", "alertdialog"] as const) {
    test(`dsg_10_3_the_opener_has_the_focus_once_the_${kind}_closes`, async () => {
      const opener = buttonOf("Sign out");
      opener.focus();
      const view = render(Dialog, {
        props: {
          title: "screen.preferences",
          open: true,
          kind,
          onClose: () => undefined,
          children: createRawSnippet(() => ({ render: () => "<button>Continue</button>" })),
        },
      });
      opener.blur();
      await waitFor(() => {
        expect(document.activeElement?.closest(`[role=${kind}]`)).not.toBeNull();
      });
      const focusedWhenGone = focusWhenRemoved(kind);
      await view.rerender({ open: false });
      expect(await focusedWhenGone).toBe(opener);
    });
  }

  test("dsg_10_3_the_focus_is_kept_and_given_back_once", () => {
    const opener = buttonOf("Open");
    const other = buttonOf("Other");
    const focusReturn = new FocusReturn();
    focusReturn.keep(opener);
    other.focus();
    focusReturn.giveBack();
    expect(document.activeElement).toBe(opener);
    other.focus();
    focusReturn.giveBack();
    expect(document.activeElement).toBe(other);
  });

  test("dsg_10_3_an_opener_gone_before_the_dialog_took_the_focus_gives_way_to_what_had_it", () => {
    const opener = buttonOf("Keyboard shortcuts");
    const menuButton = buttonOf("Your menu");
    const focusReturn = new FocusReturn();
    const inside = buttonOf("Close");
    focusReturn.keep(opener);
    focusReturn.taken(null);
    focusReturn.taken(menuButton);
    focusReturn.taken(inside);
    opener.remove();
    focusReturn.giveBack();
    expect(document.activeElement).toBe(menuButton);
  });

  test("dsg_10_3_an_opener_that_cannot_take_the_focus_gives_way_to_what_had_it", () => {
    const menu = document.createElement("div");
    document.body.append(menu);
    const menuButton = buttonOf("Your menu");
    const focusReturn = new FocusReturn();
    focusReturn.keep(menu);
    focusReturn.taken(menuButton);
    focusReturn.giveBack();
    expect(document.activeElement).toBe(menuButton);
  });

  test("dsg_10_3_dsg_5_8_a_menu_on_its_way_out_is_not_given_the_focus_its_button_has", () => {
    const menu = document.createElement("div");
    menu.setAttribute("role", "menu");
    menu.tabIndex = -1;
    menu.dataset["state"] = "closed";
    document.body.append(menu);
    const menuButton = buttonOf("Your menu");
    const focusReturn = new FocusReturn();
    focusReturn.keep(menu);
    menuButton.focus();
    focusReturn.giveBack();
    expect(document.activeElement).toBe(menuButton);
  });

  test("dsg_10_3_an_opener_no_longer_in_the_page_is_not_given_the_focus", () => {
    const opener = buttonOf("Open");
    const other = buttonOf("Other");
    const focusReturn = new FocusReturn();
    focusReturn.keep(opener);
    focusReturn.keep(null);
    other.focus();
    focusReturn.giveBack();
    expect(document.activeElement).toBe(other);
    focusReturn.keep(opener);
    opener.remove();
    focusReturn.giveBack();
    expect(document.activeElement).toBe(other);
  });
});

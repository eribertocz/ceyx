// @vitest-environment jsdom
// The items of a folder on a page that has no `ResizeObserver`, as this one never has: they are
// drawn, and nothing fails (NAV-18.3).
import { cleanup, render, screen } from "@testing-library/svelte";
import { afterEach, expect, test } from "vitest";

import ItemList from "../../src/administration/folders/ItemList.svelte";
import type { LibraryItem } from "../../src/administration/folders/items";
import { Library, folder } from "./library";
import { TestPorts } from "./ports.svelte";

afterEach(() => {
  cleanup();
});

test("nav_18_3_the_list_is_drawn_on_a_page_that_watches_no_size", () => {
  const north = { kind: "folder", folder: folder("f_north", "North", ["view"]) };
  expect(typeof ResizeObserver).toBe("undefined");
  render(ItemList, {
    props: {
      folderName: "Sales",
      items: [north as unknown as LibraryItem],
      order: "name",
      onOrder: () => undefined,
      selected: [],
      narrow: false,
      parentMay: [],
      lists: new TestPorts(new Library([])).ports.lists(),
      onAct: () => undefined,
      loading: false,
    },
  });
  expect(screen.getByText("North")).toBeTruthy();
});

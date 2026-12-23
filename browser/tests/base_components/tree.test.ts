// @vitest-environment jsdom
// The Tree (DSG-10.3): a hierarchy opened level by level, whose children are read when it opens;
// its keys, `aria-level` and `aria-expanded` (components test case 11).
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { tick } from "svelte";
import { afterEach, describe, expect, test, vi } from "vitest";

import { Tree, treeAct, treeRows, type TreeNode } from "../../src/base_components";
import { withExpanded } from "../../src/base_components/catalog/tree";

afterEach(() => {
  cleanup();
});

/** A name of an item of these trees. */
interface Name {
  readonly text: { readonly content: string };
}

/** An item of these trees named `name`. */
function node(id: string, name: string, children?: readonly TreeNode<Name>[]): TreeNode<Name> {
  return {
    id,
    name: { text: { content: name } },
    hasChildren: children !== undefined,
    children,
  };
}

/** Three levels: Sales holds North, which holds Retail; Finance has no children. */
const THREE_LEVELS: readonly TreeNode<Name>[] = [
  node("sales", "Sales", [node("north", "North", [node("retail", "Retail", [])])]),
  node("finance", "Finance"),
];

const nameOf = (name: Name): string => name.text.content;

describe("the rows and keys of a tree (DSG-10.3)", () => {
  test("dsg_10_3_the_rows_in_view_are_the_items_of_the_open_branches_with_their_level", () => {
    const rows = treeRows(THREE_LEVELS, new Set(["sales"]));
    expect(rows.map((row) => (row.kind === "item" ? [row.node.id, row.level] : row.kind))).toEqual([
      ["sales", 1],
      ["north", 2],
      ["finance", 1],
    ]);
  });

  test("dsg_10_3_an_open_item_whose_children_are_not_read_shows_a_loading_row", () => {
    const unread: TreeNode<Name> = { ...node("sales", "Sales"), hasChildren: true };
    const rows = treeRows([unread], new Set(["sales"]));
    expect(rows[1]).toEqual({ kind: "loading", level: 2, parent: "sales" });
  });

  test("dsg_10_3_right_opens_then_moves_to_the_first_child_left_closes_then_moves_up", () => {
    const closed = treeRows(THREE_LEVELS, new Set());
    expect(treeAct(closed, "sales", "ArrowRight", nameOf)).toEqual({ kind: "open", id: "sales" });
    const open = treeRows(THREE_LEVELS, new Set(["sales"]));
    expect(treeAct(open, "sales", "ArrowRight", nameOf)).toEqual({ kind: "focus", id: "north" });
    expect(treeAct(open, "north", "ArrowLeft", nameOf)).toEqual({ kind: "focus", id: "sales" });
    expect(treeAct(open, "sales", "ArrowLeft", nameOf)).toEqual({ kind: "close", id: "sales" });
    expect(treeAct(open, "finance", "ArrowRight", nameOf)).toBeUndefined();
  });

  test("dsg_10_3_arrows_home_end_a_letter_and_enter_in_a_tree", () => {
    const open = treeRows(THREE_LEVELS, new Set(["sales"]));
    expect(treeAct(open, "sales", "ArrowDown", nameOf)).toEqual({ kind: "focus", id: "north" });
    expect(treeAct(open, "north", "ArrowUp", nameOf)).toEqual({ kind: "focus", id: "sales" });
    expect(treeAct(open, "sales", "ArrowUp", nameOf)).toBeUndefined();
    expect(treeAct(open, "sales", "End", nameOf)).toEqual({ kind: "focus", id: "finance" });
    expect(treeAct(open, "finance", "Home", nameOf)).toEqual({ kind: "focus", id: "sales" });
    expect(treeAct(open, "sales", "f", nameOf)).toEqual({ kind: "focus", id: "finance" });
    expect(treeAct(open, "finance", "s", nameOf)).toEqual({ kind: "focus", id: "sales" });
    expect(treeAct(open, "north", "Enter", nameOf)).toEqual({ kind: "choose", id: "north" });
    expect(treeAct(open, "north", " ", nameOf)).toBeUndefined();
  });
});

describe("the Tree through the keyboard (DSG-10.3)", () => {
  /** The item of the tree named `name`. */
  function item(name: string): HTMLElement {
    return screen.getByRole("treeitem", { name: new RegExp(`^${name}`) });
  }

  test("dsg_10_3_the_test_case_11_a_tree_of_three_levels_through_the_keyboard", async () => {
    const onChoose = vi.fn<(value: string) => void>();
    const view = render(Tree, {
      props: {
        label: "frame.more",
        nodes: THREE_LEVELS,
        onChoose,
        onOpen: vi.fn<(id: string) => void>(),
      },
    });
    expect(view.getByRole("tree", { name: "More" })).toBeTruthy();
    const sales = item("Sales");
    expect([sales.getAttribute("aria-level"), sales.getAttribute("aria-expanded")]).toEqual([
      "1",
      "false",
    ]);
    expect(sales.tabIndex).toBe(0);
    sales.focus();
    await fireEvent.keyDown(sales, { key: "ArrowRight" });
    expect(sales.getAttribute("aria-expanded")).toBe("true");
    await fireEvent.keyDown(sales, { key: "ArrowRight" });
    await tick();
    const north = item("North");
    expect(document.activeElement).toBe(north);
    expect([north.getAttribute("aria-level"), north.getAttribute("aria-expanded")]).toEqual([
      "2",
      "false",
    ]);
    await fireEvent.keyDown(north, { key: "ArrowRight" });
    await fireEvent.keyDown(north, { key: "ArrowRight" });
    await tick();
    const retail = item("Retail");
    expect(document.activeElement).toBe(retail);
    expect(retail.getAttribute("aria-level")).toBe("3");
    expect(retail.getAttribute("aria-expanded")).toBe("false");
    await fireEvent.keyDown(retail, { key: "ArrowRight" });
    expect(retail.getAttribute("aria-expanded")).toBe("true");
    await fireEvent.keyDown(retail, { key: "ArrowLeft" });
    expect(retail.getAttribute("aria-expanded")).toBe("false");
    await fireEvent.keyDown(retail, { key: "ArrowLeft" });
    await tick();
    expect(document.activeElement).toBe(north);
    await fireEvent.keyDown(north, { key: "ArrowLeft" });
    expect(north.getAttribute("aria-expanded")).toBe("false");
    await fireEvent.keyDown(north, { key: "Enter" });
    expect(onChoose).toHaveBeenCalledWith("north");
  });

  test("dsg_10_3_an_item_opened_before_its_children_are_read_asks_for_them_and_loads", async () => {
    const onOpen = vi.fn<(id: string) => void>();
    const unread: TreeNode<Name> = { ...node("sales", "Sales"), hasChildren: true };
    const view = render(Tree, {
      props: {
        label: "frame.more",
        nodes: [unread],
        onChoose: vi.fn<(value: string) => void>(),
        onOpen,
      },
    });
    const sales = item("Sales");
    await fireEvent.keyDown(sales, { key: "ArrowRight" });
    expect(onOpen).toHaveBeenCalledWith("sales");
    expect(sales.getAttribute("aria-busy")).toBe("true");
    expect(view.container.querySelector(".loading .ceyx-skeleton")).not.toBeNull();
  });

  test("dsg_10_3_the_chosen_item_is_selected_with_a_check_mark", () => {
    render(Tree, {
      props: {
        label: "frame.more",
        nodes: THREE_LEVELS,
        selected: "finance",
        onChoose: vi.fn<(value: string) => void>(),
        onOpen: vi.fn<(id: string) => void>(),
      },
    });
    const finance = item("Finance");
    expect(finance.getAttribute("aria-selected")).toBe("true");
    expect(finance.tabIndex).toBe(0);
    expect(finance.querySelector("[data-icon='check']")).not.toBeNull();
    expect(item("Sales").querySelector("[data-icon='chevron-right']")).not.toBeNull();
  });
});

describe("the items a screen names open (NAV-18.1)", () => {
  test("nav_18_1_naming_items_opens_them_and_keeps_those_already_open", () => {
    const open = new Set(["finance"]);
    expect([...withExpanded(open, ["sales", "north"])]).toEqual(["finance", "sales", "north"]);
    expect(withExpanded(open, ["finance"])).toBe(open);
  });

  test("nav_18_1_the_ancestors_named_are_expanded_and_the_item_selected", async () => {
    const view = render(Tree, {
      props: {
        label: "folders.tree",
        nodes: THREE_LEVELS,
        selected: "retail",
        expandedItems: ["sales", "north"],
        onChoose: vi.fn<(value: string) => void>(),
        onOpen: vi.fn<(id: string) => void>(),
      },
    });
    await tick();
    const retail = view.getByRole("treeitem", { name: "Retail" });
    expect(retail.getAttribute("aria-selected")).toBe("true");
    expect(view.getByRole("treeitem", { name: /^Sales/ }).getAttribute("aria-expanded")).toBe(
      "true",
    );
  });
});

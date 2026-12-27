// @vitest-environment jsdom
// The List with columns (DSG-10.3): a `table` whose `aria-rowcount` stays true while only the
// rows in view are drawn, each with its `aria-rowindex`; a header that sorts sets `aria-sort`
// (components test case 12, acceptance criterion 3).
import { cleanup, fireEvent, render } from "@testing-library/svelte";
import { tick } from "svelte";
import { afterEach, describe, expect, test, vi } from "vitest";

import { ariaSortOf, nextSort } from "../../src/base_components";
import LongList from "./LongList.svelte";

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  Reflect.deleteProperty(Element.prototype, "animate");
  Reflect.deleteProperty(Element.prototype, "getAnimations");
});

describe("the sort of a list (DSG-10.3)", () => {
  test("dsg_10_3_a_header_sorts_ascending_then_turns_its_direction", () => {
    const first = nextSort(undefined, "name");
    expect(first).toEqual({ column: "name", direction: "ascending" });
    expect(nextSort(first, "name")).toEqual({ column: "name", direction: "descending" });
    expect(nextSort({ column: "name", direction: "descending" }, "name")).toEqual(first);
    expect(nextSort(first, "size")).toEqual({ column: "size", direction: "ascending" });
    expect(ariaSortOf(first, "name")).toBe("ascending");
    expect(ariaSortOf(first, "size")).toBe("none");
  });
});

describe("the List with columns (DSG-10.3)", () => {
  test("dsg_10_3_a_list_of_100_000_rows_draws_only_the_rows_in_view_with_true_counts", async () => {
    const view = render(LongList, { props: { count: 100_000 } });
    await tick();
    const table = view.getByRole("table", { name: "More" });
    expect(table.getAttribute("aria-rowcount")).toBe("100000");
    const rows = Array.from(table.querySelectorAll("[role='row'][aria-rowindex]"));
    expect(rows.length).toBeGreaterThan(0);
    expect(rows.length).toBeLessThanOrEqual(Math.ceil(innerHeight / 44) + 2 * 6);
    rows.forEach((row, index) => {
      expect(row.getAttribute("aria-rowindex")).toBe(String(index + 1));
    });
    expect(rows[0]?.textContent).toContain("Item 0");
  });

  test("dsg_10_3_the_test_case_12_sorting_by_a_header_sets_aria_sort", async () => {
    const onSort = vi.fn<(sort: { column: string; direction: string }) => void>();
    const view = render(LongList, { props: { count: 10_000, onSort } });
    const header = view.getByRole("columnheader", { name: "Language" });
    expect(header.getAttribute("aria-sort")).toBe("none");
    const button = view.getByRole("button", { name: "Language" });
    expect(header.contains(button)).toBe(true);
    await fireEvent.click(button);
    expect(onSort).toHaveBeenCalledWith({ column: "name", direction: "ascending" });
    expect(header.getAttribute("aria-sort")).toBe("ascending");
    await fireEvent.click(button);
    expect(header.getAttribute("aria-sort")).toBe("descending");
    expect(view.getByRole("columnheader", { name: "Density" }).hasAttribute("aria-sort")).toBe(
      false,
    );
  });

  test("dsg_10_3_a_chosen_row_is_selected_with_a_check_mark", async () => {
    const view = render(LongList, { props: { count: 3, selected: ["row-1"] } });
    await tick();
    const rows = view.container.querySelectorAll("[role='row'][aria-rowindex]");
    expect(rows[1]?.getAttribute("aria-current")).toBe("true");
    expect(rows[1]?.querySelector("[data-icon='check']")).not.toBeNull();
    expect(rows[0]?.hasAttribute("aria-current")).toBe(false);
  });

  test("dsg_10_3_a_loading_list_is_busy_with_a_skeleton_of_its_rows", () => {
    const view = render(LongList, { props: { count: 0, loading: true } });
    const table = view.getByRole("table", { name: "More" });
    expect(table.getAttribute("aria-busy")).toBe("true");
    expect(table.querySelectorAll(".ceyx-skeleton").length).toBeGreaterThan(0);
    expect(view.container.querySelector("[data-state='empty']")).toBeNull();
  });

  test("dsg_10_3_dsg_6_3_nav_21_16_an_empty_list_is_the_state_empty_in_its_place_with_its_action", async () => {
    const onEmpty = vi.fn<() => void>();
    const view = render(LongList, { props: { count: 0, onEmpty } });
    expect(view.getByText("No results")).toBeTruthy();
    expect(
      view.getByText("No favorites yet. Add one from the menu of a folder or a dashboard."),
    ).toBeTruthy();
    await fireEvent.click(view.getByRole("button", { name: "Go to Home" }));
    expect(onEmpty).toHaveBeenCalledOnce();
    expect(view.queryByRole("table")).toBeNull();
  });
});

describe("a list that gets longer (PRF-3.26, UXQ-5.1)", () => {
  /** The rows that came in with a fade, by their text. */
  const entered: string[] = [];

  /** The names of the rows of `table`. */
  function namesIn(table: HTMLElement): (string | undefined)[] {
    const rows = table.querySelectorAll("[role='row'][aria-rowindex]:not([data-leaving])");
    return Array.from(rows, (row) => row.querySelector("[role='cell']")?.textContent?.trim());
  }

  /** The rows from `first` to `last`. */
  function names(first: number, last: number): string[] {
    return Array.from({ length: last - first + 1 }, (_, place) => `Item ${String(first + place)}`);
  }

  /** Draws a list of the rows 1 to 4 on a page that is laid out, whole. */
  async function drawnWhole() {
    vi.spyOn(document.documentElement, "clientHeight", "get").mockReturnValue(innerHeight);
    Element.prototype.getAnimations = () => [];
    Element.prototype.animate = function (this: Element, frames) {
      if ((frames as Keyframe[])[0]?.opacity === 0) {
        entered.push(this.querySelector("[role='cell']")?.textContent?.trim() ?? "");
      }
      return Object.assign(new EventTarget(), { cancel: () => undefined }) as unknown as Animation;
    };
    const view = render(LongList, { props: { first: 1, count: 4 } });
    const table = view.getByRole("table");
    await vi.waitFor(() => expect(namesIn(table)).toEqual(names(1, 4)));
    entered.length = 0;
    return { view, table };
  }

  test("prf_3_26_its_new_rows_are_drawn_in_a_task_of_their_own_and_come_in", async () => {
    const { view, table } = await drawnWhole();
    const room = (): number =>
      Number.parseFloat(table.querySelector<HTMLElement>(".rows")?.style.paddingBlockEnd ?? "");
    expect(room()).toBe(0);
    await view.rerender({ count: 7 });
    expect(table.getAttribute("aria-rowcount")).toBe("7");
    expect(namesIn(table)).toEqual(names(1, 4));
    expect(room()).toBeGreaterThan(0);
    await vi.waitFor(() => expect(namesIn(table)).toEqual(names(1, 7)));
    expect(room()).toBe(0);
    await vi.waitFor(() => expect(entered).toEqual(names(5, 7)));
  });

  test("uxq_5_1_a_row_that_enters_above_the_others_takes_none_of_them_away", async () => {
    const { view, table } = await drawnWhole();
    await view.rerender({ first: 0, count: 5 });
    expect(namesIn(table)).toEqual(names(0, 4));
    expect(entered).toEqual(["Item 0"]);
  });
});

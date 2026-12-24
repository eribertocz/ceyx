// @vitest-environment jsdom
// The choices of a screen that asks for one (REL-6.1): which row has the one surface of the card,
// for the pointer, the focus and the press, and that a press acts once.
import { cleanup, fireEvent, render } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";

import { Choices, type LitRow } from "../../src/base_components";
import { PointedRow } from "../../src/base_components/pointed.svelte";

const NAMES = ["Andina Retail", "Norte Foods", "Selva Research"];

const played: { readonly element: Element; readonly frames: readonly Keyframe[] }[] = [];

beforeEach(() => {
  Element.prototype.animate = function (this: Element, frames) {
    played.push({ element: this, frames: frames as Keyframe[] });
    return new EventTarget() as Animation;
  };
});

afterEach(() => {
  cleanup();
  played.length = 0;
  Reflect.deleteProperty(Element.prototype, "animate");
  vi.restoreAllMocks();
});

/** The choices drawn, and what a press told. */
function drawn(more: { disabled?: boolean; onLit?: (row: LitRow | undefined) => void } = {}) {
  const onChoose = vi.fn<(key: string) => void>();
  const choices = NAMES.map((name) => ({
    key: name,
    name,
    text: { key: "signin.with", arguments: { name } } as const,
  }));
  const view = render(Choices, { props: { choices, onChoose, ...more } });
  return { onChoose, view, rows: view.getAllByRole("listitem") };
}

/** The names of the rows that have the surface. */
function lit(): string[] {
  return [...document.querySelectorAll(".item[data-lit]")].map(
    (row) => row.textContent?.trim() ?? "",
  );
}

/** The row `index` of `rows`. */
function at(rows: readonly HTMLElement[], index: number): HTMLElement {
  const row = rows[index];
  if (row === undefined) {
    throw new Error("no row");
  }
  return row;
}

describe("the surface of the choices (REL-6.1, UXQ-5.1)", () => {
  test("rel_6_1_one_surface_follows_the_pointer_and_fades_where_it_was_when_it_leaves", async () => {
    const { view, rows } = drawn();
    expect(lit()).toEqual([]);
    expect(document.querySelector(".mark")).toBeNull();
    await fireEvent.pointerEnter(at(rows, 0), { clientX: 1, clientY: 1 });
    expect(lit()).toEqual([NAMES[0]]);
    await fireEvent.pointerEnter(at(rows, 2), { clientX: 1, clientY: 9 });
    expect(lit()).toEqual([NAMES[2]]);
    expect(document.querySelectorAll(".mark")).toHaveLength(1);
    await fireEvent.pointerLeave(view.getByRole("list"));
    expect(lit()).toEqual([]);
    expect(at(rows, 2).querySelector(".mark")).not.toBeNull();
  });

  test("uxq_5_1_the_surface_fades_in_at_first_and_slides_from_the_row_before", async () => {
    const { rows } = drawn();
    vi.spyOn(Element.prototype, "getBoundingClientRect").mockImplementation(function (
      this: Element,
    ) {
      const index = rows.findIndex((row) => row.contains(this));
      return new DOMRect(0, index * 60, 300, 60);
    });
    vi.spyOn(globalThis, "getComputedStyle").mockReturnValue({
      opacity: "1",
    } as CSSStyleDeclaration);
    await fireEvent.pointerEnter(at(rows, 0));
    expect(played.map(({ frames }) => frames)).toEqual([[{ opacity: 0 }, { opacity: 1 }]]);
    await fireEvent.focusIn(at(rows, 2));
    expect(played[1]?.frames).toEqual([
      { transform: "translate(0px, -120px) scale(1, 1)" },
      { transform: "none" },
    ]);
    expect(played).toHaveLength(2);
  });

  test("rel_6_1_test_case_30a_the_one_pressed_keeps_the_surface_and_acts_once", async () => {
    const { rows, onChoose, view } = drawn();
    const [first, second] = view.getAllByRole("button");
    await fireEvent.click(second as HTMLElement);
    await fireEvent.click(second as HTMLElement);
    await fireEvent.pointerEnter(at(rows, 0));
    expect(onChoose.mock.calls).toEqual([[NAMES[1]]]);
    expect(lit()).toEqual([NAMES[1]]);
    expect(first?.hasAttribute("disabled")).toBe(true);
    expect(second?.getAttribute("aria-busy")).toBe("true");
  });

  test("rel_6_1_when_none_can_be_pressed_none_has_the_surface", async () => {
    const { rows, view } = drawn({ disabled: true });
    await fireEvent.pointerEnter(at(rows, 0));
    expect(lit()).toEqual([]);
    expect(view.getAllByRole("button").every((row) => row.hasAttribute("disabled"))).toBe(true);
  });
});

describe("the light that follows the choice (REL-6.1)", () => {
  test("rel_6_1_the_light_stands_at_the_row_and_is_told_to_who_asks", async () => {
    vi.spyOn(HTMLElement.prototype, "offsetParent", "get").mockReturnValue(document.body);
    vi.spyOn(HTMLElement.prototype, "offsetHeight", "get").mockReturnValue(68);
    let changed: () => void = () => undefined;
    vi.stubGlobal(
      "ResizeObserver",
      class {
        constructor(act: () => void) {
          changed = act;
        }
        observe = vi.fn<() => void>();
        disconnect = vi.fn<() => void>();
      },
    );
    const told: (number | undefined)[] = [];
    const { view, rows } = drawn({ onLit: (row) => told.push(row?.middle) });
    const light = document.querySelector<HTMLElement>(".ceyx-light");
    expect(light?.getAttribute("aria-hidden")).toBe("true");
    expect(light?.hasAttribute("data-lit")).toBe(false);
    await fireEvent.pointerEnter(at(rows, 1));
    expect(light?.hasAttribute("data-lit")).toBe(true);
    expect(light?.style.getPropertyValue("--height")).toBe("34px");
    light?.style.removeProperty("--height");
    changed();
    expect(light?.style.getPropertyValue("--height")).toBe("34px");
    await fireEvent.pointerLeave(view.getByRole("list"));
    expect(light?.hasAttribute("data-lit")).toBe(false);
    expect(told).toEqual([undefined, 34, undefined]);
    vi.unstubAllGlobals();
  });
});

describe("the row pointed at (REL-6.1)", () => {
  test("rel_6_1_the_last_of_the_pointer_and_the_focus_has_the_surface", () => {
    const row = new PointedRow();
    row.enter("a", { clientX: 1, clientY: 1 });
    row.focus("b");
    expect(row.key).toBe("b");
    row.enter("c", { clientX: 1, clientY: 50 });
    expect(row.key).toBe("c");
    row.leave();
    expect(row.key).toBe("b");
    row.focus("b");
    row.enter("a", { clientX: 2, clientY: 1 });
    row.focus("b");
    row.blur();
    expect(row.key).toBe("a");
    row.leave();
    expect(row.key).toBeUndefined();
  });

  test("rel_6_1_a_list_that_scrolls_under_a_pointer_at_rest_leaves_the_surface_with_the_focus", () => {
    const row = new PointedRow();
    row.move({ clientX: 5, clientY: 5 });
    row.focus("a");
    row.enter("b", { clientX: 5, clientY: 5 });
    expect(row.key).toBe("a");
    row.blur();
    expect(row.key).toBe("b");
  });
});

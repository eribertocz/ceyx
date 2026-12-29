// @vitest-environment jsdom
// What the frame does as its bar changes (NAV-21.1, DSG-12.3, UXQ-5.1): the logo that fits in the
// contracted bar, else the mark with the name; and the content that slides to its new place.
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { createRawSnippet } from "svelte";
import { afterEach, describe, expect, test, vi } from "vitest";

import "../../base_components/resize_observer";
import { ServerCalls } from "../../../src/server_client/calls/index";
import type { BrandMark } from "../../../src/shell/frame/brand";
import Logo from "../../../src/shell/frame/Logo.svelte";
import { Library } from "../../administration/library";
import Frame030 from "./Frame030.svelte";

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
  Reflect.deleteProperty(Element.prototype, "animate");
});

const LOGO: BrandMark = { kind: "logo", address: "/brand/one", name: "Andina" };

/** Says that `image` was loaded, `width` by `height` px. */
async function loaded(image: Element | null, width: number, height: number): Promise<void> {
  if (image === null) {
    throw new Error("no image");
  }
  Object.defineProperty(image, "naturalWidth", { value: width });
  Object.defineProperty(image, "naturalHeight", { value: height });
  await fireEvent.load(image);
}

describe("the company in the contracted bar (NAV-21.1)", () => {
  /** The image that is measured, out of sight. */
  function measured(): Element | null {
    return document.querySelector("img.ceyx-hidden");
  }

  test("nav_21_1_a_logo_as_wide_as_tall_fits_and_is_shown", async () => {
    render(Logo, { props: { brand: LOGO, surface: "deep", isCollapsed: true } });
    expect(screen.getByRole("tooltip", { hidden: true }).textContent?.trim()).toBe("Andina");
    await loaded(measured(), 40, 40);
    expect(screen.getByRole("img", { name: "Andina" }).getAttribute("src")).toBe("/brand/one");
    expect(screen.queryByRole("tooltip", { hidden: true })).toBeNull();
  });

  test("nav_21_1_a_wide_logo_does_not_fit_and_the_mark_of_ceyx_has_the_name", async () => {
    render(Logo, { props: { brand: LOGO, surface: "deep", isCollapsed: true } });
    await loaded(measured(), 200, 40);
    const mark = screen.getByRole("img", { name: "Andina" });
    expect(mark.getAttribute("src")).not.toBe("/brand/one");
    expect(screen.getByRole("tooltip", { hidden: true }).textContent?.trim()).toBe("Andina");
  });

  test("nav_21_1_a_name_alone_is_the_mark_of_ceyx_with_that_name", () => {
    render(Logo, {
      props: { brand: { kind: "name", name: "Andina" }, surface: "deep", isCollapsed: true },
    });
    expect(screen.getByRole("img", { name: "Andina" })).toBeTruthy();
    expect(measured()).toBeNull();
  });
});

describe("the left bar expands or contracts (UXQ-5.1, DSG-12.3)", () => {
  /** A movement whose end the test says. */
  class Movement extends EventTarget {
    cancel(): void {}
  }

  test("uxq_5_1_the_content_slides_to_its_new_place_and_the_last_movement_ends_it", async () => {
    globalThis.innerWidth = 1440;
    const movements: Movement[] = [];
    Element.prototype.animate = () => {
      const movement = new Movement();
      movements.push(movement);
      return movement as unknown as Animation;
    };
    let left = 240;
    vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(
      () => new DOMRect(left, 0, 100, 100),
    );
    render(Frame030, {
      props: {
        calls: new ServerCalls(new Library([]).ports()),
        pinned: [],
        areas: [],
        path: "/",
        onOpen: () => undefined,
        children: createRawSnippet(() => ({ render: () => "<p>Screen</p>" })),
      },
    });
    const frame = document.querySelector<HTMLElement>(".frame");
    /** Presses the control of the bar named `name`, after which the content starts at `next`. */
    async function press(name: string, next: number): Promise<void> {
      const pressed = fireEvent.click(screen.getByRole("button", { name }));
      left = next;
      await pressed;
      await waitFor(() => expect(frame?.dataset["moving"]).toBe(""));
    }
    await press("Collapse the bar", 56);
    const [, first] = movements;
    await press("Expand the bar", 240);
    const second = movements.at(-1);
    expect(movements).toHaveLength(4);
    first?.dispatchEvent(new Event("finish"));
    await Promise.resolve();
    expect(frame?.dataset["moving"]).toBe("");
    second?.dispatchEvent(new Event("finish"));
    await waitFor(() => expect(frame?.dataset["moving"]).toBeUndefined());
  });
});

describe("the line of a read-only server comes and goes (REL-6.3)", () => {
  /** Draws the frame `width` px wide, with `more`. */
  function drawFrame(width: number, more: { development?: boolean; readOnly?: boolean } = {}) {
    globalThis.innerWidth = width;
    return render(Frame030, {
      props: {
        calls: new ServerCalls(new Library([]).ports()),
        pinned: [],
        areas: [],
        path: "/",
        onOpen: () => undefined,
        children: createRawSnippet(() => ({ render: () => "<p>Screen</p>" })),
        ...more,
      },
    });
  }

  /** The frame drawn. */
  function frame(): HTMLElement | null {
    return document.querySelector<HTMLElement>(".frame");
  }

  test("rel_6_3_the_content_slides_and_the_last_movement_ends_the_push", async () => {
    const movements: EventTarget[] = [];
    Element.prototype.animate = () => {
      const movement = Object.assign(new EventTarget(), { cancel: () => undefined });
      movements.push(movement);
      return movement as unknown as Animation;
    };
    let top = 68;
    vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(
      () => new DOMRect(0, top, 100, 100),
    );
    const view = drawFrame(1440);
    const change = async (readOnly: boolean, place: number): Promise<void> => {
      const before = movements.length;
      const changed = view.rerender({ readOnly });
      queueMicrotask(() => (top = place));
      await changed;
      await waitFor(() => expect(movements.length).toBeGreaterThan(before));
    };
    await change(true, 120);
    const first = movements.at(-1);
    expect(frame()?.dataset["pushed"]).toBe("");
    await change(false, 68);
    first?.dispatchEvent(new Event("cancel"));
    expect(frame()?.dataset["pushed"]).toBe("");
    movements.at(-1)?.dispatchEvent(new Event("finish"));
    await waitFor(() => expect(frame()?.dataset["pushed"]).toBeUndefined());
  });

  test("uxq_1_5_what_sticks_stands_at_the_height_of_the_top_bar", async () => {
    vi.spyOn(HTMLElement.prototype, "offsetHeight", "get").mockReturnValue(120);
    drawFrame(1440);
    await waitFor(() => expect(frame()?.style.getPropertyValue("--over")).toBe("120px"));
  });

  test("prf_3_26_another_screen_does_not_measure_the_top_bar_again_and_a_change_of_it_does", async () => {
    const height = vi.spyOn(HTMLElement.prototype, "offsetHeight", "get").mockReturnValue(68);
    const changes: (() => void)[] = [];
    vi.stubGlobal(
      "ResizeObserver",
      class {
        #isOfTop = false;
        constructor(act: () => void) {
          changes.push(() => this.#isOfTop && act());
        }
        observe(element: Element): void {
          this.#isOfTop ||= element === screen.getByRole("banner");
        }
        unobserve(): void {}
        disconnect(): void {}
      },
    );
    const view = drawFrame(1440);
    height.mockClear();
    await view.rerender({ path: "/folders" });
    expect(height).not.toHaveBeenCalled();
    height.mockReturnValue(120);
    changes.forEach((change) => change());
    await waitFor(() => expect(frame()?.style.getPropertyValue("--over")).toBe("120px"));
  });

  test("uxq_1_5_on_a_phone_the_notice_of_development_has_its_own_line", () => {
    drawFrame(390, { development: true });
    const notice = screen.getByText("Development mode: not for real use");
    expect(notice.closest(".told")).not.toBeNull();
    expect(screen.getByRole("banner").contains(notice)).toBe(true);
  });
});

// @vitest-environment jsdom
// The one place that asks for the `ResizeObserver` of the browser: what is told of a change, until
// it is stopped, and a page without one, which is told of none (DSG-5.7, DSG-10.3).
import { afterEach, expect, test, vi } from "vitest";

import { keepFocusClear, whenResized } from "../../src/base_components";

afterEach(() => {
  vi.unstubAllGlobals();
});

test("dsg_10_3_each_element_is_watched_until_it_is_stopped", () => {
  const watched: Element[] = [];
  let change = (): void => undefined;
  const stopped = vi.fn<() => void>();
  vi.stubGlobal(
    "ResizeObserver",
    class {
      constructor(act: () => void) {
        change = act;
      }
      observe(element: Element): void {
        watched.push(element);
      }
      disconnect(): void {
        stopped();
      }
    },
  );
  const [one, other] = [document.createElement("div"), document.createElement("div")];
  const act = vi.fn<() => void>();
  const stop = whenResized([one, other], act);
  expect(watched).toEqual([one, other]);
  expect(act).not.toHaveBeenCalled();
  change();
  expect(act).toHaveBeenCalledOnce();
  stop();
  expect(stopped).toHaveBeenCalledOnce();
});

test("dsg_5_7_a_page_without_an_observer_still_keeps_the_focus_clear", () => {
  vi.stubGlobal("ResizeObserver", undefined);
  const scrolling = document.createElement("div");
  keepFocusClear(scrolling)();
  expect(scrolling.style.getPropertyValue("scroll-padding-top")).toBe("0px");
});

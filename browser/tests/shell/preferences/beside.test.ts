// @vitest-environment jsdom
// Where the control of a row of Preferences stands (NAV-14.3), with the lines a browser measures
// written by the test.
import { afterEach, expect, test, vi } from "vitest";

import { followBeside } from "../../../src/shell/preferences/beside";

afterEach(() => {
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
  document.body.innerHTML = "";
});

test("nav_14_3_the_control_goes_under_a_hint_of_more_than_two_lines_and_comes_back", async () => {
  let resized = (): void => undefined;
  vi.stubGlobal(
    "ResizeObserver",
    class {
      constructor(act: () => void) {
        resized = act;
      }
      observe(): void {
        // The test says when a size changes.
      }
      disconnect(): void {
        resized = () => undefined;
      }
    },
  );
  document.body.innerHTML = `<div class="row"><span class="room"></span>
    <span data-part="label" style="line-height: 20px">Label</span>
    <p class="hint" style="line-height: 20px">Hint</p></div>`;
  const [row, room] = [".row", ".room"].map((each) => document.querySelector<HTMLElement>(each));
  if (!row || !room) {
    throw new Error("no row");
  }
  let height = 40;
  for (const text of row.querySelectorAll("[data-part='label'], .hint")) {
    text.getBoundingClientRect = () => new DOMRect(0, 0, 100, height);
  }
  const stop = followBeside(row, room);
  await new Promise(requestAnimationFrame);
  expect(row.hasAttribute("data-stacked")).toBe(false);
  height = 60;
  resized();
  expect(row.hasAttribute("data-stacked")).toBe(true);
  height = 20;
  // Another control takes the place of the one that did not fit.
  row.append(document.createElement("span"));
  await vi.waitFor(() => expect(row.hasAttribute("data-stacked")).toBe(false));
  height = 60;
  resized();
  stop();
  expect(row.hasAttribute("data-stacked")).toBe(false);
});

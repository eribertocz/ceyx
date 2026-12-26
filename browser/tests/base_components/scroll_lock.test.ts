// @vitest-environment jsdom
// The page behind a dialog stays still, and nothing that every element inherits changes, or opening one
// would work out the look of the whole page again (PRF-3.26).
import { afterEach, beforeEach, expect, test, vi } from "vitest";

import { lockScroll } from "../../src/base_components/scroll_lock";

beforeEach(() => {
  vi.spyOn(document.documentElement, "clientWidth", "get").mockReturnValue(1_009);
  globalThis.innerWidth = 1_024;
});

afterEach(() => {
  vi.restoreAllMocks();
});

test("prf_3_26_the_body_is_held_with_the_room_of_the_bar_and_the_root_is_left_alone", () => {
  const release = lockScroll(document);
  expect(document.body.style.overflow).toBe("hidden");
  expect(document.body.style.paddingInlineEnd).toBe("15px");
  expect(document.documentElement.getAttribute("style")).toBeNull();
  release();
  expect(document.body.style.overflow).toBe("");
  expect(document.body.style.paddingInlineEnd).toBe("");
});

test("dsg_10_3_the_page_is_held_until_the_last_dialog_closes", () => {
  const [first, second] = [lockScroll(document), lockScroll(document)];
  first();
  expect(document.body.style.overflow).toBe("hidden");
  second();
  expect(document.body.style.overflow).toBe("");
});

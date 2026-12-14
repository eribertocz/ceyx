import { describe, expect, test } from "vitest";

import { SCREEN_WIDTHS, widthOf } from "../../../src/design_layer";

describe("screen widths (DSG-5.6)", () => {
  test("dsg_5_6_narrow_under_640_medium_to_1023_computer_to_1439_wide_from_1440", () => {
    expect([0, 320, 639.5].map(widthOf)).toEqual(["narrow", "narrow", "narrow"]);
    expect([640, 800, 1023].map(widthOf)).toEqual(["medium", "medium", "medium"]);
    expect([1024, 1280, 1439].map(widthOf)).toEqual(["computer", "computer", "computer"]);
    expect([1440, 1920, 3840].map(widthOf)).toEqual(["wide", "wide", "wide"]);
  });

  test("dsg_5_6_the_four_widths_in_order", () => {
    expect(SCREEN_WIDTHS).toEqual(["narrow", "medium", "computer", "wide"]);
  });
});

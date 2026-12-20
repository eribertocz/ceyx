// The segmented control on a narrow screen (DSG-10.6): when its options do not fit side by side
// in the width there is, it is drawn as a Select with the same options, label and value.
import { describe, expect, test } from "vitest";

import { fitsSideBySide } from "../../src/base_components";

describe("the segmented control on a narrow screen (DSG-10.6)", () => {
  test("dsg_10_6_options_fit_side_by_side_only_in_the_width_they_need", () => {
    expect(fitsSideBySide(320, 360)).toBe(true);
    expect(fitsSideBySide(360, 360)).toBe(true);
    expect(fitsSideBySide(361, 360)).toBe(false);
  });
});

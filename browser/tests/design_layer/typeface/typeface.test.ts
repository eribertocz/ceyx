import { describe, expect, test } from "vitest";

import { INTERFACE_TYPEFACE, TOKENS_DOCUMENT } from "../../../src/design_layer";
import { tokenValue } from "../token-value";

describe("the interface typeface (DSG-4.1)", () => {
  test("dsg_4_1_inter_is_the_interface_family_first_in_its_stack", () => {
    expect(tokenValue(TOKENS_DOCUMENT.font.family["interface"])?.[0]).toBe("Inter");
    expect(INTERFACE_TYPEFACE.family).toBe("Inter");
  });

  test("dsg_4_1_every_weight_of_the_six_sizes_is_self_hosted", () => {
    const weights = new Set<number>();
    for (const size of Object.values(TOKENS_DOCUMENT.font.size)) {
      const typography = tokenValue(size);
      if (typography !== undefined) {
        weights.add(typography.fontWeight);
      }
    }
    expect([...weights].sort()).toEqual([...INTERFACE_TYPEFACE.weights]);
  });
});

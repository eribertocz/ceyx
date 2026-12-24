import { describe, expect, test, vi } from "vitest";

import { INTERFACE_TYPEFACE, TOKENS_DOCUMENT, typefaceReady } from "../../../src/design_layer";
import { tokenValue } from "../token-value";

describe("the interface typeface (DSG-4.1)", () => {
  test("dsg_4_1_inter_is_the_interface_family_first_in_its_stack", () => {
    expect(tokenValue(TOKENS_DOCUMENT.font.family["interface"])?.[0]).toBe("Inter");
    expect(INTERFACE_TYPEFACE.family).toBe("Inter");
  });

  test("uxq_1_2_the_first_drawing_waits_for_its_weights_and_not_for_one_that_fails", async () => {
    const load = vi.fn<(face: string) => Promise<unknown>>((face) =>
      face.startsWith("700") ? Promise.reject(new Error("lost")) : Promise.resolve([]),
    );
    await typefaceReady({ fonts: { load } } as unknown as Document);
    expect(load.mock.calls.flat()).toEqual(
      [400, 500, 600, 700].map((weight) => `${String(weight)} 1rem "Inter"`),
    );
    await typefaceReady({} as Document);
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

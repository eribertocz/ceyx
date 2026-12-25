import { describe, expect, test } from "vitest";

import {
  designStylesheet,
  motionIsReduced,
  motionOf,
  reducedMotionStylesheet,
} from "../../../src/design_layer";

describe("reduced motion (DSG-7.3)", () => {
  test("dsg_7_3_the_system_or_the_person_reduces_motion", () => {
    expect(motionOf("system", true)).toBe("reduced");
    expect(motionOf("system", false)).toBe("full");
    expect(motionOf("on", false)).toBe("reduced");
    expect(motionOf("on", true)).toBe("reduced");
    expect(motionOf(undefined, true)).toBe("reduced");
    expect(motionOf(undefined, false)).toBe("full");
  });

  test("dsg_7_3_no_position_size_or_shape_is_animated_only_opacity_for_120_ms_at_most", () => {
    const rule = reducedMotionStylesheet.slice(0, reducedMotionStylesheet.indexOf("}") + 1);
    expect(rule).toContain('[data-motion="reduced"] *');
    expect(rule).toContain("  animation: none !important;\n");
    expect(rule).toContain("  transition-property: opacity !important;\n");
    expect(rule).toContain("  transition-duration: var(--duration-touch) !important;\n");
    expect(rule).toContain("  transition-delay: 0s !important;\n");
    expect(rule).toContain("  scroll-behavior: auto !important;\n");
  });

  test("dsg_7_3_skeletons_and_the_progress_line_are_static_no_animation_runs", () => {
    expect(reducedMotionStylesheet).toContain("*::before");
    expect(reducedMotionStylesheet).toContain("*::after");
  });

  test("dsg_7_3_view_transitions_are_off", () => {
    for (const part of ["group", "image-pair", "old", "new"]) {
      expect(reducedMotionStylesheet).toContain(
        `:root[data-motion="reduced"]::view-transition-${part}(*)`,
      );
    }
  });

  test("dsg_7_3_the_setting_of_the_system_reduces_motion_without_the_choice_of_the_person", () => {
    const system = reducedMotionStylesheet.indexOf("@media (prefers-reduced-motion: reduce) {");
    expect(system).toBeGreaterThan(0);
    expect(reducedMotionStylesheet.slice(system)).toContain(":root *::before");
  });

  test("uxq_5_2_a_movement_asks_the_choice_of_the_person_and_the_setting_of_the_system", () => {
    const page = (motion: string | undefined, matches: boolean | undefined) =>
      ({
        ownerDocument: {
          documentElement: { dataset: motion === undefined ? {} : { motion } },
          defaultView: matches === undefined ? null : { matchMedia: () => ({ matches }) },
        },
      }) as unknown as Element;
    expect(motionIsReduced(page("reduced", false))).toBe(true);
    expect(motionIsReduced(page(undefined, true))).toBe(true);
    expect(motionIsReduced(page(undefined, false))).toBe(false);
    expect(motionIsReduced(page(undefined, undefined))).toBe(false);
  });

  test("dsg_7_3_the_reduced_motion_rules_are_part_of_the_design_stylesheet", () => {
    expect(designStylesheet()).toContain(reducedMotionStylesheet);
  });
});

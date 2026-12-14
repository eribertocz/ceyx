import { describe, expect, test } from "vitest";

import { designStylesheet, motionOf, reducedMotionStylesheet } from "../../../src/design_layer";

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

  test("dsg_7_3_the_reduced_motion_rules_are_part_of_the_design_stylesheet", () => {
    expect(designStylesheet()).toContain(reducedMotionStylesheet);
  });
});

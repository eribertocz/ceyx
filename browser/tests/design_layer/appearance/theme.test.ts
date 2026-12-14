import { describe, expect, test } from "vitest";

import { themeOf, type SystemAppearance } from "../../../src/design_layer";

/** A system that asks for nothing. */
const PLAIN: SystemAppearance = { prefersDark: false, prefersMoreContrast: false };

/** A system in its dark scheme that asks for more contrast. */
const DARK_MORE_CONTRAST: SystemAppearance = { prefersDark: true, prefersMoreContrast: true };

describe("high contrast (DSG-1.5, DSG-1.6)", () => {
  test("dsg_1_5_dsg_1_6_more_contrast_dark_theme_system_gives_high_contrast_dark", () => {
    expect(themeOf({ theme: "dark", highContrast: "system" }, DARK_MORE_CONTRAST)).toBe(
      "high-contrast-dark",
    );
  });

  test("dsg_1_5_system_is_the_default_of_high_contrast", () => {
    expect(themeOf({ theme: "light" }, DARK_MORE_CONTRAST)).toBe("high-contrast-light");
    expect(themeOf({ theme: "light" }, PLAIN)).toBe("light");
  });

  test("dsg_1_5_the_person_turns_high_contrast_on_or_off_whatever_the_system_says", () => {
    expect(themeOf({ theme: "light", highContrast: "on" }, PLAIN)).toBe("high-contrast-light");
    expect(themeOf({ theme: "dark", highContrast: "off" }, DARK_MORE_CONTRAST)).toBe("dark");
  });

  test("dsg_1_6_the_theme_of_the_person_picks_the_high_contrast_light_or_dark", () => {
    const system = { prefersDark: false, prefersMoreContrast: true };
    expect(themeOf({ theme: "dark", highContrast: "system" }, system)).toBe("high-contrast-dark");
    expect(themeOf({ theme: "light", highContrast: "system" }, system)).toBe("high-contrast-light");
    expect(themeOf({ theme: "system", highContrast: "on" }, DARK_MORE_CONTRAST)).toBe(
      "high-contrast-dark",
    );
    expect(themeOf({ theme: "system", highContrast: "on" }, PLAIN)).toBe("high-contrast-light");
  });

  test("dsg_1_6_without_high_contrast_the_theme_of_the_person_or_of_the_system", () => {
    expect(themeOf({ theme: "dark", highContrast: "off" }, PLAIN)).toBe("dark");
    expect(themeOf({ theme: "system", highContrast: "off" }, DARK_MORE_CONTRAST)).toBe("dark");
    expect(themeOf({ theme: "system", highContrast: "off" }, PLAIN)).toBe("light");
  });
});

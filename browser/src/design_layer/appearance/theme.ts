/**
 * The theme a person sees (DSG-1.5, DSG-1.6): the person's theme, light or dark (or the system's
 * scheme with `system`), and high contrast, on or off (or the system's "more contrast" setting
 * with `system`, the default). High contrast exists in light and in dark, and the person's theme
 * picks which. The dashboard's `look.theme` and forced colors are not part of this choice
 * (DSG-1.8, DSG-1.7).
 */

import type {
  PersonPreferencesHighContrast,
  PersonPreferencesTheme,
} from "../../../generated/contracts/person";
import type { Theme } from "../tokens";

/** What the system asks for: its dark scheme and more contrast, as its media features say. */
export interface SystemAppearance {
  /** `prefers-color-scheme: dark`. */
  readonly prefersDark: boolean;
  /** `prefers-contrast: more`. */
  readonly prefersMoreContrast: boolean;
}

/** The preferences of a person that choose the theme (CON-19.6). */
export interface AppearancePreferences {
  /** `preferences.theme`. */
  readonly theme: PersonPreferencesTheme;
  /** `preferences.high_contrast`; without it, `system` (DSG-1.5). */
  readonly highContrast?: PersonPreferencesHighContrast;
}

/** Whether high contrast is on, by the person's choice or else by the system's. */
function highContrastIsOn(
  choice: PersonPreferencesHighContrast,
  system: SystemAppearance,
): boolean {
  switch (choice) {
    case "on":
      return true;
    case "off":
      return false;
    case "system":
      return system.prefersMoreContrast;
  }
}

/** The theme of DSG-1.2 that `preferences` give under `system`. */
export function themeOf(preferences: AppearancePreferences, system: SystemAppearance): Theme {
  const dark = preferences.theme === "system" ? system.prefersDark : preferences.theme === "dark";
  if (highContrastIsOn(preferences.highContrast ?? "system", system)) {
    return dark ? "high-contrast-dark" : "high-contrast-light";
  }
  return dark ? "dark" : "light";
}

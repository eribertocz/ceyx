/**
 * The appearance the person's preferences give the document (CON-19.6): the interface language
 * (DSG-9.2), the theme with high contrast (DSG-1.5, DSG-1.6), the density (DSG-5.4) and reduced
 * motion (DSG-7.3). A change applies at once, the language included, without a reload (NAV-14.4).
 * Outside a dashboard, a person without a density has the comfortable one: there is no
 * dashboard's `look.density` to follow. Motion is reduced here by the person's choice; the
 * system's own setting is not part of this choice.
 */
import {
  motionOf,
  themeOf,
  type AppearancePreferences,
  type Density,
  type Motion,
  type SystemAppearance,
  type Theme,
} from "../../design_layer";
import type { Preferences } from "../../server_client/calls/index";
import type { Language } from "../../texts";

/** The density of the screens of the Shell when the person has none. */
export const SHELL_DENSITY: Density = "comfortable";

/** What the preferences decide on the document. */
export interface DocumentAppearance {
  /** The interface language. */
  readonly language: Language;
  /** The theme. */
  readonly theme: Theme;
  /** The density. */
  readonly density: Density;
  /** The motion. */
  readonly motion: Motion;
}

/** The preferences of `preferences` that choose the theme. */
function themePreferences(preferences: Preferences): AppearancePreferences {
  const theme = preferences.theme ?? "system";
  return preferences.high_contrast === undefined
    ? { theme }
    : { theme, highContrast: preferences.high_contrast };
}

/**
 * The appearance `preferences` give under `system`, with `installationLanguage` when the person
 * has no language yet.
 */
export function appearanceOf(
  preferences: Preferences,
  system: SystemAppearance,
  installationLanguage: Language,
): DocumentAppearance {
  return {
    language: preferences.language ?? installationLanguage,
    theme: themeOf(themePreferences(preferences), system),
    density: preferences.density ?? SHELL_DENSITY,
    motion: motionOf(preferences.reduced_motion, false),
  };
}

/** Puts `appearance` on `root`, the root element of the document. */
export function applyAppearance(root: HTMLElement, appearance: DocumentAppearance): void {
  root.lang = appearance.language;
  root.dataset["theme"] = appearance.theme;
  root.dataset["density"] = appearance.density;
  if (appearance.motion === "reduced") {
    root.dataset["motion"] = "reduced";
  } else {
    delete root.dataset["motion"];
  }
}

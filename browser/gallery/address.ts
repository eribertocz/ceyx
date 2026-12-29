/**
 * What the address of the gallery asks for: `theme`, `language`, `formats`, `density` and `motion`
 * how a person reads; `section` one part of a sheet alone; and `plain` the page without its controls,
 * as an image test draws it. What it does not say is that of the browser, and only here.
 */
import { DENSITIES, THEMES, themeOf, type Density, type Theme } from "../src/design_layer";
import type { Language } from "../src/texts";

/** What the gallery draws, and for whom. */
export interface GalleryAddress {
  readonly theme: Theme;
  readonly language: Language;
  readonly formats: string;
  readonly density: Density;
  /** Whether motion is reduced by the person's choice (DSG-7.3). */
  readonly isStill: boolean;
  /** The one part of the sheets that is drawn; every one when absent. */
  readonly section?: string;
  /** Whether the page has no controls. */
  readonly isPlain: boolean;
}

/** What the browser says of the person. */
export interface BrowserSays {
  readonly language: string;
  readonly prefersDark: boolean;
  readonly prefersMoreContrast: boolean;
}

/** The formats of each language when the address gives none (DSG-4.12). */
const FORMATS: Readonly<Record<Language, string>> = { en: "en-US", es: "es-ES" };

/** What `query` asks for, in a browser that says `says`. */
export function galleryAddress(query: string, says: BrowserSays): GalleryAddress {
  const asked = new URLSearchParams(query);
  const language = (asked.get("language") ?? says.language).startsWith("es") ? "es" : "en";
  const section = asked.get("section");
  return {
    theme:
      THEMES.find((theme) => theme === asked.get("theme")) ?? themeOf({ theme: "system" }, says),
    language,
    formats: asked.get("formats") ?? FORMATS[language],
    density: DENSITIES.find((density) => density === asked.get("density")) ?? "comfortable",
    isStill: asked.get("motion") === "reduced",
    ...(section === null ? {} : { section }),
    isPlain: asked.has("plain"),
  };
}

/** `query` with `name` as `value`. */
export function withAsked(query: string, name: string, value: string): string {
  const asked = new URLSearchParams(query);
  asked.set(name, value);
  return `?${asked.toString()}`;
}

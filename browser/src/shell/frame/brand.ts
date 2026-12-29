/**
 * What the header of the frame shows of the company (ADM-10.3): its logo, for the theme in use,
 * with the company name as its text alternative; without a logo the name as text; without a
 * name, "Ceyx".
 */
import type { Theme } from "../../design_layer";

/** The parts of the installation values that name the brand (CON-43.1). */
export interface BrandValues {
  /** The company name. */
  readonly name?: string;
  /** The address of the logo for light themes. */
  readonly logo_light?: string;
  /** The address of the logo for dark themes. */
  readonly logo_dark?: string;
}

/**
 * What stands for the company: its logo (with its name, when it has one, else "Ceyx" names it),
 * its name as text, or the product's name.
 */
export type BrandMark =
  | { readonly kind: "logo"; readonly address: string; readonly name?: string }
  | { readonly kind: "name"; readonly name: string }
  | { readonly kind: "product" };

/** The themes whose logo is the dark one, when there is one. */
const DARK_THEMES: ReadonlySet<Theme> = new Set(["dark", "high-contrast-dark"]);

/** What stands for the company of `values` in the theme `theme`. */
export function brandOf(values: BrandValues, theme: Theme): BrandMark {
  const address = DARK_THEMES.has(theme)
    ? (values.logo_dark ?? values.logo_light)
    : values.logo_light;
  if (address !== undefined) {
    return values.name === undefined
      ? { kind: "logo", address }
      : { kind: "logo", address, name: values.name };
  }
  return values.name === undefined ? { kind: "product" } : { kind: "name", name: values.name };
}

/** What stands for the company on the bar, and the plate a logo made for a light surface needs. */
export interface BarBrand {
  /** What stands for the company. */
  readonly brand: BrandMark;
  /** Whether the logo stands on a plate of `surface`. */
  readonly isOnPlate: boolean;
  /** The surface of the bar, a deep one, which the mark of Ceyx follows (IDY-1.4). */
  readonly surface: "deep";
}

/**
 * What stands for the company of `values` on the bar (NAV-21.1): the bar is deep in the light and
 * in the dark theme, so its logo is `logo_dark`, else `logo_light` on a plate of `surface`; in high
 * contrast, that of the theme.
 */
export function barBrandOf(values: BrandValues, theme: Theme): BarBrand {
  if (theme.startsWith("high-contrast")) {
    return { brand: brandOf(values, theme), isOnPlate: false, surface: "deep" };
  }
  const brand = brandOf(values, "dark");
  const isOnPlate = brand.kind === "logo" && values.logo_dark === undefined;
  return { brand, isOnPlate, surface: "deep" };
}

/** The surface the mark of Ceyx is on (IDY-1.4): a deep one, the bar at the side or the hero; or the page. */
export type MarkSurface = "deep" | "page";

/** The sizes of the mark of Ceyx, in CSS px: in a bar, on the band of Sign-in and in its hero. */
export type MarkSize = 32 | 40 | 56;

/** The drawing of the mark of Ceyx: the one on a grid of 16, or the whole one. */
export type MarkDrawing = "small" | "whole";

/** The least size, in CSS px, of the whole drawing of the mark (IDY-1.2). */
const LEAST_WHOLE = 40;

/** The drawing of the mark of Ceyx at `size` CSS px (IDY-1.2). */
export function markDrawing(size: number): MarkDrawing {
  return size < LEAST_WHOLE ? "small" : "whole";
}

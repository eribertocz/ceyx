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

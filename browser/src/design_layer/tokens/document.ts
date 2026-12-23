/**
 * The tokens document `ceyx.design_tokens` (CON-23.5) as the design layer reads it: the types of
 * its groups, and the document itself, checked against them by the type checker when the
 * application is built. The document is the single source of every value (DSG-1.4).
 */

import tokensDocument from "../../../../contracts/design-tokens/ceyx.design_tokens.json" with { type: "json" };

/** The four themes, as data names them (DSG-1.2). */
export const THEMES = ["light", "dark", "high-contrast-light", "high-contrast-dark"] as const;

/** A theme of DSG-1.2. */
export type Theme = (typeof THEMES)[number];

/** The two densities (DSG-5.4). */
export const DENSITIES = ["comfortable", "compact"] as const;

/** A density of DSG-5.4. */
export type Density = (typeof DENSITIES)[number];

/** A color as the Design Tokens format writes it in `srgb`, with its `hex` (CON-23.5). */
export interface Color {
  readonly colorSpace: string;
  readonly components: readonly number[];
  readonly hex: string;
  readonly alpha?: number;
}

/** A number with its unit: a size in `px` or `rem`, a duration in `ms` (CON-23.5). */
export interface Measure {
  readonly value: number;
  readonly unit: string;
}

/** A token whose value is of type `Value`, or an alias `{<path>}` of another token. */
export interface Token<Value> {
  readonly $type: string;
  readonly $value: Value | string;
}

/** A group whose tokens all hold a `Value`, at any depth. */
export interface TokenTree<Value> {
  readonly [name: string]: Token<Value> | TokenTree<Value>;
}

/** The value of a typography token: one of the six sizes of DSG-4.2. */
export interface Typography {
  readonly fontFamily: string | readonly string[];
  readonly fontSize: Measure;
  readonly fontWeight: number;
  readonly letterSpacing: Measure;
  readonly lineHeight: number;
}

/** One layer of a shadow (DSG-12.2): its color, how far it is moved and how it spreads. */
export interface ShadowLayer {
  readonly color: Color;
  readonly offsetX: Measure;
  readonly offsetY: Measure;
  readonly blur: Measure;
  readonly spread: Measure;
}

/** A shadow (DSG-12.2): its one layer, or its layers in order. */
export type Shadow = ShadowLayer | readonly ShadowLayer[];

/** What changes with the theme (CON-23.5): its colors, its shadows and the colors of the map. */
export interface ThemeGroup {
  readonly color: TokenTree<Color>;
  readonly shadow: TokenTree<Shadow>;
  readonly map: TokenTree<Color>;
}

/** The groups of the document that are the same in every theme, each by its value. */
export interface SharedGroups {
  readonly font: {
    readonly family: TokenTree<readonly string[]>;
    readonly size: TokenTree<Typography>;
  };
  readonly space: TokenTree<Measure>;
  readonly radius: TokenTree<Measure>;
  readonly stroke: TokenTree<Measure>;
  readonly layer: TokenTree<number>;
  readonly mark: TokenTree<Measure>;
  readonly grid: TokenTree<Measure>;
  readonly duration: TokenTree<Measure>;
  readonly easing: TokenTree<readonly number[]>;
  readonly delay: TokenTree<Measure>;
  readonly row: Readonly<Record<Density, Token<Measure>>>;
  readonly "panel-header": Readonly<Record<Density, Token<Measure>>>;
  readonly breakpoint: TokenTree<Measure>;
  readonly icon: TokenTree<Measure>;
  readonly dialog: TokenTree<Measure>;
  readonly frame: TokenTree<Measure>;
  readonly logo: TokenTree<Measure>;
  readonly signin: TokenTree<Measure>;
  readonly "size-class": TokenTree<Measure>;
}

/** The tokens document: one group per theme and the shared groups. */
export type TokensDocument = Readonly<Record<Theme, ThemeGroup>> & SharedGroups;

/** The tokens document of this release, `contracts/design-tokens/ceyx.design_tokens.json`. */
export const TOKENS_DOCUMENT: TokensDocument = tokensDocument;

/** Whether `node`, a token or a group, is a token. */
export function isToken<Value>(node: Token<Value> | TokenTree<Value>): node is Token<Value> {
  return "$value" in node;
}

/**
 * The CSS text of the value of each type of token (CON-23.5): a color, a size or a duration, a
 * shadow, a number, a cubic Bézier, a list of font families, a typography value, and an alias of another
 * token, which becomes a reference to the custom property of that token.
 */

import {
  THEMES,
  type Color,
  type Measure,
  type Shadow,
  type ShadowLayer,
  type Typography,
} from "./document";

/** One part of the CSS of a token: the suffix of its custom property ("" for none) and value. */
export type Part = readonly [suffix: string, css: string];

/** The custom property of the token at `path`; the theme of a theme group is not part of it. */
export function customPropertyName(path: readonly string[]): string {
  const [first, ...rest] = path;
  const inTheme = THEMES.some((theme) => theme === first);
  return `--${(inTheme ? rest : path).join("-")}`;
}

/** The reference to the custom property of the token an alias `{<path>}` names. */
export function aliasValue(alias: string): string {
  const path = alias.replace(/^\{/, "").replace(/\}$/, "").split(".");
  return `var(${customPropertyName(path)})`;
}

/** The text of a color: its `hex`, or `rgb()` with its alpha when it has one. */
function colorText(color: Color): string {
  if (color.alpha === undefined) {
    return color.hex;
  }
  const channels = color.components.map((component) => Math.round(component * 255)).join(" ");
  return `rgb(${channels} / ${color.alpha})`;
}

/** A color. */
export function colorValue(color: Color): readonly Part[] {
  return [["", colorText(color)]];
}

/** The text of a size or a duration: the number followed by its unit. */
function measureText(measure: Measure): string {
  return `${measure.value}${measure.unit}`;
}

/** A size or a duration. */
export function measureValue(measure: Measure): readonly Part[] {
  return [["", measureText(measure)]];
}

/** The text of a layer of a shadow: its two offsets, its blur, its spread and its color. */
function layerText(layer: ShadowLayer): string {
  const sizes = [layer.offsetX, layer.offsetY, layer.blur, layer.spread].map(measureText);
  return [...sizes, colorText(layer.color)].join(" ");
}

/** A shadow: its layers, in order. */
export function shadowValue(shadow: Shadow): readonly Part[] {
  const layers: readonly ShadowLayer[] = "blur" in shadow ? [shadow] : shadow;
  return [["", layers.map(layerText).join(", ")]];
}

/** A number, written as is. */
export function numberValue(value: number): readonly Part[] {
  return [["", String(value)]];
}

/** A cubic Bézier: its four numbers in `cubic-bezier()`. */
export function cubicBezierValue(points: readonly number[]): readonly Part[] {
  return [["", `cubic-bezier(${points.join(", ")})`]];
}

/** A family name: as is when it is a CSS identifier, else as a CSS string. */
function familyName(name: string): string {
  if (/^[A-Za-z][A-Za-z0-9-]*$/.test(name)) {
    return name;
  }
  return `"${name.replace(/[\\"]/g, (character) => `\\${character}`)}"`;
}

/** A list of families, or an alias of one, as the value of `font-family`. */
function familiesText(families: string | readonly string[]): string {
  return typeof families === "string" ? aliasValue(families) : families.map(familyName).join(", ");
}

/** A list of font families, in order. */
export function familyValue(families: readonly string[]): readonly Part[] {
  return [["", familiesText(families)]];
}

/** A typography value: one part for each of its five properties. */
export function typographyValue(typography: Typography): readonly Part[] {
  return [
    ["font-family", familiesText(typography.fontFamily)],
    ["font-size", measureText(typography.fontSize)],
    ["font-weight", String(typography.fontWeight)],
    ["letter-spacing", measureText(typography.letterSpacing)],
    ["line-height", String(typography.lineHeight)],
  ];
}

/**
 * The values the rules of 0.4.0 name for the tokens document, written out from their text, each
 * with the rule that names it. The tests compare the document with this table in both
 * directions: every value named here is a token with this value, and every token is named here
 * (CON-23.1, CON-23.4). A value is written as `flatten.ts` writes the token: a color as its
 * `hex` (with ` alpha <a>` when it has one), an alias as `{<path>}`, a size as `<value><unit>`,
 * a cubic Bézier as its four numbers, a list of families as the names joined by `, `.
 */

/** The four themes, as data names them (DSG-1.2). */
export const THEMES = ["light", "dark", "high-contrast-light", "high-contrast-dark"] as const;

/** A theme of DSG-1.2. */
export type Theme = (typeof THEMES)[number];

/** The value of a token and the rule that names it. */
export interface Named {
  readonly value: string;
  readonly rule: string;
}

/** The roles of DSG-2.3 with their value in light, dark, high-contrast light, high-contrast dark. */
const ROLES: Readonly<Record<string, readonly [string, string, string, string]>> = {
  "surface-sunken": ["#f6f7f9", "#0e1116", "#ffffff", "#0e1116"],
  surface: ["#ffffff", "#16191d", "#ffffff", "#0e1116"],
  "surface-raised-1": ["#ffffff", "#252b33", "#ffffff", "#0e1116"],
  "surface-raised-2": ["#ffffff", "#2d343c", "#ffffff", "#0e1116"],
  "surface-dimmed": ["#f6f7f9", "#0e1116", "#ffffff", "#0e1116"],
  text: ["#0e1116", "#f6f7f9", "#0e1116", "#ffffff"],
  "text-muted": ["#5b6470", "#9aa3af", "#3d454f", "#c9ced6"],
  "text-dimmed": ["#5b6470", "#9aa3af", "#3d454f", "#c9ced6"],
  "text-on-action": ["#ffffff", "#0e1116", "#ffffff", "#0e1116"],
  border: ["#e3e6ea", "#3d454f", "#5b6470", "#9aa3af"],
  "border-control": ["#6f7985", "#9aa3af", "#3d454f", "#c9ced6"],
  axis: ["#6f7985", "#9aa3af", "#3d454f", "#c9ced6"],
  "no-data": ["#6f7985", "#9aa3af", "#3d454f", "#c9ced6"],
  action: ["#1463c9", "#6ea8ee", "#0e4a99", "#a3c8f5"],
  focus: ["#1463c9", "#6ea8ee", "#0e4a99", "#a3c8f5"],
  selection: ["#e8f1fc", "#0a2d5c", "#e8f1fc", "#0a2d5c"],
  highlight: ["#f47230", "#e76624", "#c85101", "#f47230"],
  "highlight-outline": ["#ef6d2a", "#e76624", "#c85101", "#f47230"],
  positive: ["#0b7a3b", "#3ecf7a", "#01672f", "#3ecf7a"],
  negative: ["#c62828", "#ff7b72", "#b20715", "#ff7b72"],
  warning: ["#7a4d00", "#fcb453", "#7a4d00", "#fcb453"],
  "positive-surface": ["#e4f8e8", "#1d3424", "#ffffff", "#0e1116"],
  "negative-surface": ["#ffedeb", "#402623", "#ffffff", "#0e1116"],
  "warning-surface": ["#fff4dc", "#3a2a16", "#ffffff", "#0e1116"],
  "mark-dimmed": ["#6f7985", "#6f7985", "#5b6470", "#9aa3af"],
  "mark-neutral": ["#6f7985", "#6f7985", "#5b6470", "#9aa3af"],
  "zero-line": ["#3d454f", "#c9ced6", "#0e1116", "#ffffff"],
  "grid-line": ["#e3e6ea", "#252b33", "#9aa3af", "#5b6470"],
  skeleton: ["#eceef2", "#252b33", "#c9ced6", "#3d454f"],
  scrim: ["#0e1116 alpha 0.6", "#0e1116 alpha 0.6", "#0e1116 alpha 0.6", "#0e1116 alpha 0.6"],
  "chip-filter-surface": ["#e8f1fc", "#0a2d5c", "#ffffff", "#0e1116"],
  "chip-filter-text": ["#0b3a78", "#cfe2fa", "#0e4a99", "#a3c8f5"],
  "chip-selection-surface": ["#3d454f", "#c9ced6", "#0e1116", "#ffffff"],
  "chip-selection-text": ["#ffffff", "#0e1116", "#ffffff", "#0e1116"],
  "chip-drill-surface": ["#eceef2", "#252b33", "#ffffff", "#0e1116"],
  "chip-drill-text": ["#0e1116", "#f6f7f9", "#0e1116", "#ffffff"],
};

/** The roles of DSG-12.1, in the same four themes, "brand" being the blue scale. */
const DEPTH_ROLES: Readonly<Record<string, readonly [string, string, string, string]>> = {
  "bar-surface": ["#0a2d5c", "#16191d", "#ffffff", "#0e1116"],
  "bar-text": ["#cfe2fa", "#c9ced6", "#0e1116", "#ffffff"],
  "bar-selected-surface": ["#0e4a99", "#0e4a99", "#e8f1fc", "#0a2d5c"],
  "bar-selected-text": ["#ffffff", "#ffffff", "#0e1116", "#ffffff"],
  "hero-surface": ["#0a2d5c", "#0a2d5c", "#ffffff", "#0e1116"],
  "hero-text": ["#ffffff", "#ffffff", "#0e1116", "#ffffff"],
  "bar-glow": ["#0b3a78", "#0a2d5c", "#ffffff", "#0e1116"],
  "hero-glow": ["#1463c9", "#0e4a99", "#ffffff", "#0e1116"],
};

/** What a shadow is in high contrast: nothing drawn (DSG-12.2). */
const NO_SHADOW = "0px 0px 0px 0px #0e1116 alpha 0";

/**
 * The shadows of DSG-12.2 in the same four themes: the layers of a CSS shadow, each its two
 * offsets, its blur, its spread and its color, whose two last digits are its transparency.
 */
const SHADOWS: Readonly<Record<string, readonly [string, string, string, string]>> = {
  panel: [
    "0px 1px 2px 0px #0a2d5c alpha 0.058824, 0px 4px 14px 0px #0a2d5c alpha 0.05098",
    "0px 1px 2px 0px #0e1116 alpha 0.4",
    NO_SHADOW,
    NO_SHADOW,
  ],
  raised: [
    "0px 2px 4px 0px #0a2d5c alpha 0.078431, 0px 18px 40px 0px #0a2d5c alpha 0.141176",
    "0px 18px 40px 0px #0e1116 alpha 0.501961",
    NO_SHADOW,
    NO_SHADOW,
  ],
  over: [
    "0px 2px 6px 0px #0a2d5c alpha 0.078431, 0px 16px 48px 0px #0a2d5c alpha 0.219608",
    "0px 18px 48px 0px #0e1116 alpha 0.658824",
    NO_SHADOW,
    NO_SHADOW,
  ],
};

/** The categorical palette `ceyx` of DSG-3.1, its eight slots in order, per theme. */
export const CATEGORICAL: Readonly<Record<Theme, readonly string[]>> = {
  light: "#437de0 #a087f7 #aa69b5 #d93a88 #d0a157 #5c9c4f #55a9a5 #0dc0f0".split(" "),
  dark: "#4a83e7 #ad8efe #f9b0ff #e84177 #dba560 #b2e48b #63b09d #9fc3cc".split(" "),
  "high-contrast-light": "#3c4af4 #a661fc #8b39be #be2891 #d0a105 #139c02 #02b097 #0db1fd".split(
    " ",
  ),
  "high-contrast-dark": "#5f6ef9 #af79ff #c74fc0 #de3c74 #eec846 #38a710 #1bb9ad #0bbefe".split(
    " ",
  ),
};

/**
 * The outline steps of `ceyx` (DSG-3.6), by slot, per theme: only the slots whose fill is under
 * the mark contrast have one, and the dark themes have none.
 */
export const OUTLINE_STEPS: Readonly<Record<Theme, Readonly<Record<string, string>>>> = {
  light: { "2": "#9b82f2", "5": "#b98b41", "7": "#4da19d", "8": "#00a0cf" },
  dark: {},
  "high-contrast-light": {
    "2": "#9750eb",
    "5": "#987000",
    "6": "#008900",
    "7": "#00856f",
    "8": "#007bbf",
  },
  "high-contrast-dark": {},
};

/**
 * The primitive color scales of DSG-2.6, light to dark, and the outline steps of `ceyx`
 * (DSG-3.6).
 */
export const PRIMITIVE_SCALES: Readonly<Record<string, readonly string[]>> = {
  blue: "#e8f1fc #cfe2fa #a3c8f5 #6ea8ee #3b87e3 #1463c9 #0e4a99 #0b3a78 #0a2d5c".split(" "),
  "cool gray": (
    "#ffffff #f6f7f9 #eceef2 #e3e6ea #c9ced6 #9aa3af #6f7985 #5b6470 #3d454f #2d343c #252b33" +
    " #16191d #0e1116"
  ).split(" "),
  orange: "#f47230 #ef6d2a #e76624 #c85101".split(" "),
  green: "#e4f8e8 #3ecf7a #0b7a3b #01672f #1d3424".split(" "),
  red: "#ffedeb #ff7b72 #c62828 #b20715 #402623".split(" "),
  amber: "#fff4dc #fcb453 #7a4d00 #3a2a16".split(" "),
  // DSG-3.6 derives each outline step from its fill, so the steps are values of the design
  // system that no scale of DSG-2.6 lists; they are primitives beside the slots they outline.
  "ceyx outline": [...new Set(Object.values(OUTLINE_STEPS).flatMap(Object.values))],
};

/** The colors of the base map per theme, DSG-5.10: aliases, and blue step 1 or step 9. */
function mapOf(theme: Theme): Readonly<Record<string, string>> {
  const water = theme === "light" || theme === "high-contrast-light" ? "#e8f1fc" : "#0a2d5c";
  return {
    land: `{${theme}.color.surface-sunken}`,
    water,
    boundary: `{${theme}.color.border-control}`,
    road: `{${theme}.color.border}`,
    label: `{${theme}.color.text-muted}`,
  };
}

/** The tokens of one theme group (CON-23.5) and the rules that name them. */
function themeTokens(theme: Theme, column: number): ReadonlyMap<string, Named> {
  const tokens = new Map<string, Named>();
  for (const [role, values] of Object.entries(ROLES)) {
    tokens.set(`${theme}.color.${role}`, { value: values[column] ?? "", rule: "DSG-2.3" });
  }
  for (const [role, values] of Object.entries(DEPTH_ROLES)) {
    tokens.set(`${theme}.color.${role}`, { value: values[column] ?? "", rule: "DSG-12.1" });
  }
  for (const [name, values] of Object.entries(SHADOWS)) {
    tokens.set(`${theme}.shadow.${name}`, { value: values[column] ?? "", rule: "DSG-12.2" });
  }
  CATEGORICAL[theme].forEach((value, index) => {
    tokens.set(`${theme}.color.chart.ceyx.${index + 1}`, { value, rule: "DSG-3.1" });
  });
  for (const [slot, value] of Object.entries(OUTLINE_STEPS[theme])) {
    tokens.set(`${theme}.color.chart.ceyx.outline.${slot}`, { value, rule: "DSG-3.6" });
  }
  for (const [name, value] of Object.entries(mapOf(theme))) {
    tokens.set(`${theme}.map.${name}`, { value, rule: "DSG-5.10" });
  }
  return tokens;
}

/** The six sizes of DSG-4.2 as size in px and weight, with the line height of DSG-5.10. */
const TYPE_SIZES: readonly (readonly [string, number, number, number])[] = [
  ["figure", 40, 600, 1.2],
  ["title", 28, 700, 1.2],
  ["panel-title", 18, 600, 1.3],
  ["text", 15, 400, 1.45],
  ["table-value", 14, 400, 1.45],
  ["label", 12, 500, 1.45],
];

/** The tokens of type: the interface family (DSG-4.1), that of code (DSG-5.10) and the six sizes (DSG-4.2, DSG-5.10). */
function typeTokens(): ReadonlyMap<string, Named> {
  const tokens = new Map<string, Named>([
    ["font.family.interface", { value: "Inter, system-ui, sans-serif", rule: "DSG-4.8" }],
    ["font.family.code", { value: "ui-monospace, monospace", rule: "DSG-5.10" }],
  ]);
  for (const [name, pixels, weight, lineHeight] of TYPE_SIZES) {
    const path = `font.size.${name}`;
    tokens.set(`${path}.fontFamily`, { value: "{font.family.interface}", rule: "DSG-4.1" });
    // Sizes of type are in rem, 16 px = 1 rem (DSG-4.7).
    tokens.set(`${path}.fontSize`, { value: `${pixels / 16}rem`, rule: "DSG-4.2" });
    tokens.set(`${path}.fontWeight`, { value: String(weight), rule: "DSG-4.2" });
    tokens.set(`${path}.lineHeight`, { value: String(lineHeight), rule: "DSG-5.10" });
    // The format asks for a letter spacing in every typography value; no rule names another.
    tokens.set(`${path}.letterSpacing`, { value: "0px", rule: "DSG-4.2" });
  }
  return tokens;
}

/** Entries `[path, value, rule]` of the groups that are the same in every theme. */
const SHARED: readonly (readonly [string, string, string])[] = [
  ...["2", "4", "8", "12", "16", "24", "32", "48"].map(
    (step) => [`space.${step}`, `${step}px`, "DSG-5.1"] as const,
  ),
  ["radius.mark", "4px", "DSG-5.2"],
  ["radius.control", "6px", "DSG-5.2"],
  ["radius.panel", "12px", "DSG-5.2"],
  ["radius.full", "9999px", "DSG-5.2"],
  ["stroke.1", "1px", "DSG-5.10"],
  ["stroke.1-5", "1.5px", "DSG-5.10"],
  ["stroke.2", "2px", "DSG-5.10"],
  ["stroke.focus", "2px", "DSG-5.5"],
  ["stroke.focus-offset", "2px", "DSG-5.5"],
  ["layer.0", "0", "DSG-5.3"],
  ["layer.1", "1", "DSG-5.3"],
  ["layer.2", "2", "DSG-5.3"],
  ["mark.bar.min", "4px", "DSG-5.10"],
  ["mark.bar.max", "48px", "DSG-5.10"],
  ["grid.row", "16px", "DSG-5.10"],
  ["grid.gap", "8px", "DSG-5.10"],
  ["duration.touch", "120ms", "DSG-7.1"],
  ["duration.open", "200ms", "DSG-7.1"],
  ["duration.move", "320ms", "DSG-7.1"],
  ["easing.enter", "0, 0, 0.2, 1", "DSG-5.10"],
  ["easing.exit", "0.4, 0, 1, 1", "DSG-5.10"],
  ["easing.move", "0.4, 0, 0.2, 1", "DSG-5.10"],
  ["delay.feedback", "200ms", "DSG-5.10"],
  ["delay.rest", "300ms", "DSG-5.10"],
  ["delay.long-wait", "10000ms", "DSG-5.10"],
  ["delay.notice", "6000ms", "DSG-5.10"],
  // Heights that contain text are in rem (DSG-4.7): 44 px and 32 px.
  ["row.comfortable", "2.75rem", "DSG-5.10"],
  ["row.compact", "2rem", "DSG-5.10"],
  ["panel-header.comfortable", "2.75rem", "DSG-5.10"],
  ["panel-header.compact", "2rem", "DSG-5.10"],
  ["breakpoint.medium", "640px", "DSG-5.10"],
  ["breakpoint.computer", "1024px", "DSG-5.10"],
  ["breakpoint.wide", "1440px", "DSG-5.10"],
  ["icon.16", "16px", "DSG-8.1"],
  ["icon.20", "20px", "DSG-8.1"],
  ["icon.24", "24px", "DSG-8.1"],
  ["dialog.width", "560px", "DSG-10.4"],
  ["frame.bar.collapsed", "56px", "NAV-2.1"],
  ["frame.bar.expanded", "240px", "NAV-2.1"],
  ["logo.width", "160px", "ADM-10.3"],
  ["logo.height", "32px", "ADM-10.3"],
  ["signin.card.width", "400px", "NAV-13.2"],
  ["signin.logo.width", "240px", "NAV-13.2"],
  ["signin.logo.height", "72px", "NAV-13.2"],
];

/**
 * The tokens of `size-class`: DSG-5.10 names them, with the bounds of LAY-1.12, which this
 * issue does not read; their names are checked, their values are not.
 */
export const SIZE_CLASS_TOKENS: readonly string[] = ["large", "medium", "small"].flatMap((name) => [
  `size-class.${name}.width`,
  `size-class.${name}.height`,
]);

/** Every token of the document of 0.4.0 but those of `size-class`, with its value and rule. */
export function expectedTokens(): ReadonlyMap<string, Named> {
  const tokens = new Map<string, Named>();
  THEMES.forEach((theme, column) => {
    for (const [path, named] of themeTokens(theme, column)) {
      tokens.set(path, named);
    }
  });
  for (const [path, named] of typeTokens()) {
    tokens.set(path, named);
  }
  for (const [path, value, rule] of SHARED) {
    tokens.set(path, { value, rule });
  }
  return tokens;
}

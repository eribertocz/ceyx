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

/** The roles of DSG-2.3 (IDY-2.2) with their value in light, dark, high-contrast light, high-contrast dark. */
const ROLES: Readonly<Record<string, readonly [string, string, string, string]>> = {
  "surface-sunken": ["#f9fafd", "#0c0e16", "#ffffff", "#000000"],
  surface: ["#ffffff", "#191b26", "#ffffff", "#000000"],
  "surface-raised-1": ["#ffffff", "#232632", "#ffffff", "#000000"],
  "surface-raised-2": ["#ffffff", "#232632", "#ffffff", "#000000"],
  "surface-dimmed": ["#f9fafd", "#0c0e16", "#ffffff", "#000000"],
  text: ["#191b26", "#f2f3f8", "#0c0e16", "#ffffff"],
  "text-muted": ["#595d6c", "#a1a4b2", "#343746", "#c7cad5"],
  "text-dimmed": ["#595d6c", "#a1a4b2", "#343746", "#c7cad5"],
  "text-on-action": ["#ffffff", "#121540", "#ffffff", "#000000"],
  border: ["#e0e2ea", "#343746", "#191b26", "#e0e2ea"],
  "border-control": ["#7c7f8f", "#7c7f8f", "#191b26", "#e0e2ea"],
  axis: ["#7c7f8f", "#7c7f8f", "#191b26", "#e0e2ea"],
  "no-data": ["#7c7f8f", "#7c7f8f", "#191b26", "#e0e2ea"],
  action: ["#5057dc", "#93a3ff", "#2d308d", "#b1befe"],
  focus: ["#5057dc", "#93a3ff", "#2d308d", "#b1befe"],
  selection: ["#f4f6fe", "#121540", "#e5eaff", "#121540"],
  highlight: ["#f47230", "#e76624", "#c85101", "#f47230"],
  "highlight-outline": ["#ef6d2a", "#e76624", "#c85101", "#f47230"],
  positive: ["#0b7a3b", "#3ecf7a", "#0b5a2a", "#86efac"],
  negative: ["#c62828", "#ff7b72", "#8e1616", "#fca5a5"],
  warning: ["#8a5300", "#fcb453", "#6b4000", "#fde68a"],
  "positive-surface": ["#e5faea", "#16321f", "#ffffff", "#000000"],
  "negative-surface": ["#ffefee", "#41211e", "#ffffff", "#000000"],
  "warning-surface": ["#fff2de", "#39280a", "#ffffff", "#000000"],
  "mark-dimmed": ["#7c7f8f", "#7c7f8f", "#595d6c", "#a1a4b2"],
  "mark-neutral": ["#7c7f8f", "#7c7f8f", "#595d6c", "#a1a4b2"],
  "zero-line": ["#343746", "#c7cad5", "#0c0e16", "#ffffff"],
  "grid-line": ["#e0e2ea", "#232632", "#a1a4b2", "#595d6c"],
  skeleton: ["#f2f3f8", "#232632", "#c7cad5", "#343746"],
  scrim: ["#0c0e16 alpha 0.6", "#0c0e16 alpha 0.6", "#0c0e16 alpha 0.6", "#000000 alpha 0.6"],
  "chip-filter-surface": ["#e5eaff", "#121540", "#ffffff", "#000000"],
  "chip-filter-text": ["#2d308d", "#ced7ff", "#2d308d", "#b1befe"],
  "chip-selection-surface": ["#343746", "#c7cad5", "#0c0e16", "#ffffff"],
  "chip-selection-text": ["#ffffff", "#0c0e16", "#ffffff", "#000000"],
  "chip-drill-surface": ["#f2f3f8", "#232632", "#ffffff", "#000000"],
  "chip-drill-text": ["#191b26", "#f2f3f8", "#0c0e16", "#ffffff"],
};

/** The roles of the bar and of the hero, in the same four themes (IDY-2.2, DSG-12.1). */
const DEPTH_ROLES: Readonly<Record<string, readonly [string, string, string, string]>> = {
  "bar-surface": ["#202366", "#191b26", "#ffffff", "#000000"],
  "bar-text": ["#ced7ff", "#c7cad5", "#0c0e16", "#ffffff"],
  "bar-selected-surface": ["#3b3db5", "#3b3db5", "#e5eaff", "#121540"],
  "bar-selected-text": ["#ffffff", "#ffffff", "#0c0e16", "#ffffff"],
  "hero-surface": ["#202366", "#202366", "#ffffff", "#000000"],
  "hero-text": ["#ffffff", "#ffffff", "#0c0e16", "#ffffff"],
  "bar-glow": ["#2d308d", "#202366", "#ffffff", "#000000"],
  "hero-glow": ["#5057dc", "#3b3db5", "#ffffff", "#000000"],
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

/** The categorical palette `ceyx` of DSG-3.1 (IDY-2.3), its eight slots in order, per theme. */
export const CATEGORICAL: Readonly<Record<Theme, readonly string[]>> = {
  light: "#5057dc #b88303 #029393 #ae1b80 #7a793b #976bc6 #185f92 #924a03".split(" "),
  dark: "#6977f0 #d1a018 #0da5a9 #ab3f84 #74a869 #ab88da #1f709f #aa6838".split(" "),
  "high-contrast-light": "#3c4af4 #a661fc #8b39be #be2891 #d0a105 #139c02 #02b097 #0db1fd".split(
    " ",
  ),
  "high-contrast-dark": "#5f6ef9 #af79ff #c74fc0 #de3c74 #eec846 #38a710 #1bb9ad #0bbefe".split(
    " ",
  ),
};

/**
 * The outline steps of `ceyx` (DSG-3.6), by slot, per theme: only the slots whose fill is under
 * the mark contrast have one, which only high-contrast light has.
 */
export const OUTLINE_STEPS: Readonly<Record<Theme, Readonly<Record<string, string>>>> = {
  light: {},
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
  indigo: (
    "#f4f6fe #e5eaff #ced7ff #b1befe #93a3ff #6e7cf5 #5057dc #3b3db5 #2d308d #202366" + " #121540"
  ).split(" "),
  "cool gray": (
    "#ffffff #f9fafd #f2f3f8 #e0e2ea #c7cad5 #a1a4b2 #7c7f8f #595d6c #343746 #232632" +
    " #191b26 #0c0e16 #000000"
  ).split(" "),
  orange: "#f47230 #ef6d2a #e76624 #c85101".split(" "),
  green: "#e5faea #0b7a3b #16321f #3ecf7a #0b5a2a #86efac".split(" "),
  red: "#ffefee #c62828 #41211e #ff7b72 #8e1616 #fca5a5".split(" "),
  amber: "#fff2de #8a5300 #39280a #fcb453 #6b4000 #fde68a".split(" "),
  // The water of the map and the shadows, which the identity leaves as they are (IDY-2.4).
  "water and shadows": "#e8f1fc #0a2d5c #0e1116".split(" "),
  // DSG-3.6 derives each outline step from its fill, so the steps are values of the design
  // system that no scale of DSG-2.6 lists; they are primitives beside the slots they outline.
  "ceyx outline": [...new Set(Object.values(OUTLINE_STEPS).flatMap(Object.values))],
};

/** The colors of the base map per theme, DSG-5.10: aliases, and the water, which has no role. */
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

/** The six sizes of DSG-4.2 and that of a large KPI value, as size in px and weight, with the line height of DSG-5.10. */
const TYPE_SIZES: readonly (readonly [string, number, number, number])[] = [
  ["display", 56, 600, 1.1],
  ["figure", 40, 600, 1.2],
  ["title", 28, 700, 1.2],
  ["panel-title", 18, 600, 1.3],
  ["text", 15, 400, 1.45],
  ["table-value", 14, 400, 1.45],
  ["label", 12, 500, 1.45],
];

/** The tokens of type: the interface family (DSG-4.1), that of code (DSG-5.10) and the sizes (DSG-4.2, DSG-5.10). */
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

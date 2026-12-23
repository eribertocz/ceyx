/**
 * The CSS custom properties of the door `design/`, generated from the tokens document (DSG-1.4).
 * Every token is one custom property, or one per part of a typography value: the groups that are
 * the same in every theme on `:root`, each theme group on `[data-theme="<theme>"]`. The tokens
 * that have one value per density are also given, on `[data-density="<density>"]`, under the
 * name of their group (`--row`), as a reference to the value of that density. The same document
 * gives the same bytes (ENG-4.1).
 */

import {
  DENSITIES,
  THEMES,
  isToken,
  type SharedGroups,
  type TokenTree,
  type TokensDocument,
} from "./document";
import {
  aliasValue,
  colorValue,
  cubicBezierValue,
  customPropertyName,
  familyValue,
  measureValue,
  numberValue,
  shadowValue,
  typographyValue,
  type Part,
} from "./values";

/** A custom property and its value. */
type Declaration = readonly [name: string, value: string];

/** The declarations of every token of `tree`, at `path`, in the order of the document. */
function declarationsOf<Value>(
  tree: TokenTree<Value>,
  path: readonly string[],
  write: (value: Value) => readonly Part[],
): Declaration[] {
  const declarations: Declaration[] = [];
  for (const [name, node] of Object.entries(tree)) {
    const at = [...path, name];
    if (!isToken(node)) {
      declarations.push(...declarationsOf(node, at, write));
      continue;
    }
    const value = node.$value;
    const parts: readonly Part[] =
      typeof value === "string" ? [["", aliasValue(value)]] : write(value);
    for (const [suffix, css] of parts) {
      declarations.push([customPropertyName(suffix === "" ? at : [...at, suffix]), css]);
    }
  }
  return declarations;
}

/** The declarations of the groups that are the same in every theme, in the order of CON-23.4. */
function sharedDeclarations(groups: SharedGroups): Declaration[] {
  return [
    ...declarationsOf(groups.font.family, ["font", "family"], familyValue),
    ...declarationsOf(groups.font.size, ["font", "size"], typographyValue),
    ...declarationsOf(groups.space, ["space"], measureValue),
    ...declarationsOf(groups.radius, ["radius"], measureValue),
    ...declarationsOf(groups.stroke, ["stroke"], measureValue),
    ...declarationsOf(groups.layer, ["layer"], numberValue),
    ...declarationsOf(groups.mark, ["mark"], measureValue),
    ...declarationsOf(groups.grid, ["grid"], measureValue),
    ...declarationsOf(groups.duration, ["duration"], measureValue),
    ...declarationsOf(groups.easing, ["easing"], cubicBezierValue),
    ...declarationsOf(groups.delay, ["delay"], measureValue),
    ...declarationsOf(groups.row, ["row"], measureValue),
    ...declarationsOf(groups["panel-header"], ["panel-header"], measureValue),
    ...declarationsOf(groups.breakpoint, ["breakpoint"], measureValue),
    ...declarationsOf(groups.icon, ["icon"], measureValue),
    ...declarationsOf(groups.dialog, ["dialog"], measureValue),
    ...declarationsOf(groups.frame, ["frame"], measureValue),
    ...declarationsOf(groups.logo, ["logo"], measureValue),
    ...declarationsOf(groups.signin, ["signin"], measureValue),
    ...declarationsOf(groups["size-class"], ["size-class"], measureValue),
  ];
}

/** The groups whose tokens have one value per density (CON-23.5). */
const PER_DENSITY = ["row", "panel-header"] as const;

/** The CSS of one rule: `selector` and its declarations, one per line. */
function ruleText(selector: string, declarations: readonly Declaration[]): string {
  const lines = declarations.map(([name, value]) => `  ${name}: ${value};\n`);
  return `${selector} {\n${lines.join("")}}\n`;
}

/** The stylesheet of the custom properties of every token of `document`. */
export function stylesheetOf(document: TokensDocument): string {
  const rules = [ruleText(":root", sharedDeclarations(document))];
  for (const theme of THEMES) {
    const group = document[theme];
    const declarations = [
      ...declarationsOf(group.color, [theme, "color"], colorValue),
      ...declarationsOf(group.map, [theme, "map"], colorValue),
      ...declarationsOf(group.shadow, [theme, "shadow"], shadowValue),
    ];
    rules.push(ruleText(`[data-theme="${theme}"]`, declarations));
  }
  for (const density of DENSITIES) {
    const declarations = PER_DENSITY.map((group): Declaration => [
      `--${group}`,
      `var(--${group}-${density})`,
    ]);
    rules.push(ruleText(`[data-density="${density}"]`, declarations));
  }
  return rules.join("\n");
}

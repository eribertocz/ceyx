/**
 * Reads the tokens document as the tests compare it: every token by its dotted path with its
 * value written as `specification.ts` writes values, and the places where the document does not
 * write a value as CON-23.5 asks (a color not in `srgb`, or whose components differ from its
 * `hex`; a size or a duration in another unit).
 */

/** The tokens of a document by path, and what it writes differently from CON-23.5. */
export interface Flattened {
  readonly tokens: ReadonlyMap<string, string>;
  readonly problems: readonly string[];
}

/** Whether `value` is an object that is not a list. */
function isRecord(value: unknown): value is Readonly<Record<string, unknown>> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** The value of a color, and its problems: `srgb`, components that match the `hex`. */
function colorOf(value: Readonly<Record<string, unknown>>, path: string, problems: string[]) {
  const hex = typeof value["hex"] === "string" ? value["hex"] : "";
  const components = Array.isArray(value["components"]) ? value["components"] : [];
  if (value["colorSpace"] !== "srgb") {
    problems.push(`${path}: the color is not in srgb`);
  }
  const fromComponents = components
    .map((component) =>
      typeof component === "number"
        ? Math.round(component * 255)
            .toString(16)
            .padStart(2, "0")
        : "",
    )
    .join("");
  if (`#${fromComponents}` !== hex || !/^#[0-9a-f]{6}$/.test(hex)) {
    problems.push(`${path}: the components and the hex ${hex} differ`);
  }
  return typeof value["alpha"] === "number" ? `${hex} alpha ${value["alpha"]}` : hex;
}

/** The units CON-23.5 allows for the type of a token. */
const UNITS: Readonly<Record<string, readonly string[]>> = {
  dimension: ["px", "rem"],
  duration: ["ms"],
};

/** The value of a size or a duration, and its problem when its unit is not allowed. */
function measureOf(value: unknown, type: string, path: string, problems: string[]): string {
  if (!isRecord(value) || typeof value["value"] !== "number") {
    problems.push(`${path}: not a ${type}`);
    return "";
  }
  const unit = String(value["unit"]);
  if (!(UNITS[type] ?? []).includes(unit)) {
    problems.push(`${path}: the unit ${unit} is not allowed for a ${type}`);
  }
  return `${value["value"]}${unit}`;
}

/** The value of a shadow: its layers, each its sizes and its color, joined as CSS joins them. */
function shadowOf(value: unknown, path: string, problems: string[]): string {
  const layers: readonly unknown[] = Array.isArray(value) ? value : [value];
  return layers
    .map((layer) => {
      const parts = isRecord(layer) ? layer : {};
      const sizes = ["offsetX", "offsetY", "blur", "spread"].map((name) =>
        measureOf(parts[name], "dimension", `${path}.${name}`, problems),
      );
      const color = isRecord(parts["color"]) ? parts["color"] : {};
      return [...sizes, colorOf(color, path, problems)].join(" ");
    })
    .join(", ");
}

/** The value of a token of `type`, written as `specification.ts` writes it. */
function valueOf(type: string, value: unknown, path: string, problems: string[]): string {
  if (typeof value === "string") {
    return value;
  }
  if (type === "shadow") {
    return shadowOf(value, path, problems);
  }
  if (type === "color" && isRecord(value)) {
    return colorOf(value, path, problems);
  }
  if (type === "dimension" || type === "duration") {
    return measureOf(value, type, path, problems);
  }
  if (Array.isArray(value)) {
    return value.map(String).join(", ");
  }
  return String(value);
}

/** Adds the five parts of a typography value, each as `<path>.<part>`. */
function addTypography(
  value: Readonly<Record<string, unknown>>,
  path: string,
  tokens: Map<string, string>,
  problems: string[],
): void {
  for (const part of ["fontFamily", "fontSize", "fontWeight", "letterSpacing", "lineHeight"]) {
    const partType = part === "fontSize" || part === "letterSpacing" ? "dimension" : part;
    tokens.set(`${path}.${part}`, valueOf(partType, value[part], `${path}.${part}`, problems));
  }
}

/** Adds every token under `node`, a group or a token at `path`. */
function walk(node: unknown, path: string, tokens: Map<string, string>, problems: string[]) {
  if (!isRecord(node)) {
    problems.push(`${path}: neither a group nor a token`);
    return;
  }
  if ("$value" in node) {
    const type = String(node["$type"]);
    const value = node["$value"];
    if (type === "typography" && isRecord(value)) {
      addTypography(value, path, tokens, problems);
    } else {
      tokens.set(path, valueOf(type, value, path, problems));
    }
    return;
  }
  for (const [name, child] of Object.entries(node)) {
    if (!name.startsWith("$")) {
      walk(child, path === "" ? name : `${path}.${name}`, tokens, problems);
    }
  }
}

/** Every token of `document` by path, and the problems of how it writes them. */
export function flatten(document: unknown): Flattened {
  const tokens = new Map<string, string>();
  const problems: string[] = [];
  walk(document, "", tokens, problems);
  return { tokens, problems };
}

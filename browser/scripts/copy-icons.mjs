// @ts-check
/**
 * Copies the icons of the application from Lucide into `src/icons/svg/` as plain SVG files, at
 * build time (DSG-8.1, technology 9.4): Lucide is a tool, and no runtime package draws an icon.
 * It copies exactly the icons of `src/icons/names.ts`, each with the stroke of the token
 * `stroke.1-5` that does not scale with the size of the icon, and with no size of its own, so
 * that the box that draws it gives it one of the sizes `icon.16`, `icon.20` and `icon.24`. The
 * same Lucide and the same tokens give the same bytes (ENG-4.1).
 *
 * Usage: node scripts/copy-icons.mjs [folder]
 */

/**
 * @typedef {[tag: string, attributes: Record<string, string | number>]} IconElement
 * @typedef {{
 *   readFileSync(path: URL, encoding: "utf8"): string,
 *   mkdirSync(path: URL | string, options: { recursive: true }): void,
 *   writeFileSync(path: URL | string, text: string): void,
 * }} FileSystem
 * @typedef {{ argv: string[] }} Process
 * @typedef {{ fileURLToPath(address: URL): string }} Addresses
 * @typedef {{ ICON_NAMES: readonly string[] }} Names
 */

/** The modules of Node.js and the sources, by specifiers the type checker does not resolve. */
const SPECIFIERS = {
  files: "node:fs",
  process: "node:process",
  addresses: "node:url",
  names: "../src/icons/names.ts",
};

/** @type {FileSystem} */
const files = await import(SPECIFIERS.files);

/** @type {Process} */
const process = (await import(SPECIFIERS.process)).default;

/** @type {Addresses} */
const addresses = await import(SPECIFIERS.addresses);

/** @type {Names} */
const { ICON_NAMES } = await import(SPECIFIERS.names);

const tokensAddress = new URL(
  "../../contracts/design-tokens/ceyx.design_tokens.json",
  import.meta.url,
);

/**
 * `text` with the characters that end an attribute or start markup written as references.
 *
 * @param {string} text
 * @returns {string}
 */
function escaped(text) {
  return text
    .replaceAll("&", "&amp;")
    .replaceAll('"', "&quot;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;");
}

/**
 * The attributes `attributes`, written in the order given.
 *
 * @param {Record<string, string | number>} attributes
 * @returns {string}
 */
function attributesText(attributes) {
  return Object.entries(attributes)
    .map(([name, value]) => ` ${name}="${escaped(String(value))}"`)
    .join("");
}

/**
 * The SVG file of an icon whose elements are `elements`, drawn with a stroke of `stroke` px.
 *
 * @param {readonly IconElement[]} elements
 * @param {number} stroke
 * @returns {string}
 */
function svgOf(elements, stroke) {
  const root = attributesText({
    xmlns: "http://www.w3.org/2000/svg",
    viewBox: "0 0 24 24",
    fill: "none",
    stroke: "black",
    "stroke-width": stroke,
    "stroke-linecap": "round",
    "stroke-linejoin": "round",
  });
  const children = elements.map(
    ([tag, attributes]) =>
      `  <${tag}${attributesText({ ...attributes, "vector-effect": "non-scaling-stroke" })}/>\n`,
  );
  return `<svg${root}>\n${children.join("")}</svg>\n`;
}

/** The width of the stroke of an icon: the token `stroke.1-5`, in px (DSG-8.1). */
function strokeWidth() {
  const tokens = JSON.parse(files.readFileSync(tokensAddress, "utf8"));
  return Number(tokens.stroke["1-5"].$value.value);
}

const folder =
  process.argv[2] ?? addresses.fileURLToPath(new URL("../src/icons/svg", import.meta.url));
files.mkdirSync(folder, { recursive: true });
const stroke = strokeWidth();
for (const name of ICON_NAMES) {
  /** @type {{ default: readonly IconElement[] }} */
  const icon = await import(`lucide/dist/esm/icons/${name}.mjs`);
  files.writeFileSync(`${folder}/${name}.svg`, svgOf(icon.default, stroke));
}

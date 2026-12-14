// @ts-check
/**
 * The check of the literal design values of the browser application (DSG-1.3, ENG-3.15): every
 * color, size, duration and typeface of a component is a design token. Reads every `.svelte`
 * and `.css` file under the folders it is given (by default `src`, from the folder `browser/`),
 * in byte order of their paths, and writes one line `<path>:<line>: <literal>` on standard error
 * for each literal it finds, with the exit status 1; with none, it writes nothing.
 *
 * The finding is the work of `design_literals/find.mjs`; this file is the entry point.
 *
 * Usage: node scripts/check-design-literals.mjs [folder]...
 */

import { holdsStyles, literalsIn } from "./design_literals/find.mjs";

/**
 * @typedef {{
 *   readFileSync(path: string, encoding: "utf8"): string,
 *   readdirSync(path: string, options: { recursive: true }): string[],
 * }} FileSystem
 * @typedef {{ argv: string[], exitCode?: number | string | undefined, stderr: { write(text: string): boolean } }} Process
 */

/** The modules of Node.js, by specifiers the type checker of the browser does not resolve. */
const SPECIFIERS = { files: "node:fs", process: "node:process" };

/** @type {FileSystem} */
const files = await import(SPECIFIERS.files);

/** @type {Process} */
const process = (await import(SPECIFIERS.process)).default;

const folders = process.argv.slice(2);
const lines = [];
for (const folder of folders.length === 0 ? ["src"] : folders) {
  const names = files
    .readdirSync(folder, { recursive: true })
    .map((name) => name.split("\\").join("/"))
    .filter(holdsStyles)
    .sort();
  for (const name of names) {
    const path = `${folder}/${name}`;
    for (const { line, literal } of literalsIn(path, files.readFileSync(path, "utf8"))) {
      lines.push(`${path}:${line}: ${literal}\n`);
    }
  }
}
if (lines.length > 0) {
  process.stderr.write(lines.join(""));
  process.exitCode = 1;
}

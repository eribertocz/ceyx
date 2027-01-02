// @ts-check
/**
 * The check `size-budget` (ENG-7.4, PRF-3.16, UXQ-6.3): every chunk of the build of the browser
 * application is within its budget, and no screen gets heavier without a reason.
 *
 * The build is read through its Vite manifest, `manifest.json` of the build folder. A chunk is an
 * entry of the manifest whose `file` is a script; its files are that script, its `css` and its
 * `assets`. A chunk's size is the sum of the sizes of the files the browser loads when it starts:
 * its own and those of the chunks it imports, without those of the entry, which is already there;
 * each compressed with Brotli at quality 11 by `zlib` of Node; 1 KB is 1 000 bytes. A font file (`.woff2`, `.woff`, `.ttf`,
 * `.otf`) is never counted: the browser fetches it only when a character of its `unicode-range`
 * is drawn, not when the chunk starts. The budgets are the rows of
 * the files of `size_budgets/`, next to this file, one for each area, in the order of their names: each
 * row names the rule of its chunk, the manifest key of
 * the chunk's source (`source`), its budget in bytes, when it has one, and `bytes`, its size when
 * the row was last written. The check fails when a chunk is over its budget; when it is more than
 * 2 % over its `bytes`, unless the row has `raised`, with the new size (`to`) and the reason
 * (`why`), and the chunk is not more than 2 % over that; when a chunk of the build is named by no
 * row and is part of none that is; and when a row names a chunk the build does not have.
 *
 * Prints one line per problem and exits with the status 1 when there is one; prints nothing and
 * exits with 0 otherwise.
 *
 * Usage: node scripts/ci/check_size_budget.mjs <build folder> [<budgets file or folder>]
 */

import { readFileSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import { argv, exit } from "node:process";
import { fileURLToPath } from "node:url";
import { brotliCompressSync, constants } from "node:zlib";

const RULE = "PRF-3.16";
const RULE_GROWTH = "UXQ-6.3";
/** How much bigger than the size written a chunk may be, without a reason. */
const GROWTH = 1.02;
const ENTRY = "index.html";
const DEFAULT_BUDGETS = fileURLToPath(new URL("size_budgets", import.meta.url));
const SCRIPT = /\.m?js$/;
const FONT = /\.(woff2|woff|ttf|otf)$/;

/**
 * @typedef {{ rule: string, chunk: string, source: string, budget_bytes?: number,
 *   bytes?: number, raised?: { to: number, why: string } }} Budget
 * @typedef {{ file: string, css?: string[], assets?: string[], imports?: string[] }} ManifestEntry
 */

/**
 * Returns the size of `bytes` compressed with Brotli at quality 11.
 * @param {Buffer} bytes
 * @returns {number}
 */
function compressedSize(bytes) {
  const options = { params: { [constants.BROTLI_PARAM_QUALITY]: 11 } };
  return brotliCompressSync(bytes, options).length;
}

/**
 * Returns the keys of the chunks loaded when the chunk `source` starts: itself and those it
 * imports, at any depth, without the entry unless it is the entry.
 * @param {Map<string, ManifestEntry>} chunks
 * @param {string} source
 * @returns {string[]}
 */
function loadedWith(chunks, source) {
  const loaded = new Set([source]);
  for (const key of loaded) {
    for (const imported of chunks.get(key)?.imports ?? []) {
      if (imported !== ENTRY && chunks.has(imported)) {
        loaded.add(imported);
      }
    }
  }
  return [...loaded];
}

/**
 * Returns the counted files of the chunks `entries`: their scripts, style sheets and assets that
 * are not fonts, each once.
 * @param {(ManifestEntry | undefined)[]} entries
 * @returns {string[]}
 */
function chunkFiles(entries) {
  const files = entries.flatMap((entry) =>
    entry === undefined ? [] : [entry.file, ...(entry.css ?? []), ...(entry.assets ?? [])],
  );
  return [...new Set(files)].filter((file) => !FONT.test(file));
}

/**
 * Returns the problems of a chunk of `size` bytes against its row `budget`.
 * @param {Budget} budget
 * @param {number} size
 * @returns {string[]}
 */
function problemsOf(budget, size) {
  const problems = [];
  if (budget.budget_bytes !== undefined && size > budget.budget_bytes) {
    problems.push(
      `${budget.rule}: chunk ${budget.source} is ${size} bytes with Brotli, ` +
        `more than its budget of ${budget.budget_bytes}`,
    );
  }
  const { bytes, raised } = budget;
  const isRaised = raised !== undefined && raised.why.trim() !== "";
  const written = isRaised ? raised.to : bytes;
  if (written !== undefined && size > written * GROWTH) {
    problems.push(
      `${RULE_GROWTH}: chunk ${budget.source} is ${size} bytes with Brotli, more than 2 % over ` +
        `the ${written} written in its row; say in its \`raised\` the new size and why`,
    );
  }
  return problems;
}

/**
 * Returns the chunks of a manifest, by the key of their source.
 * @param {Record<string, ManifestEntry>} manifest
 * @returns {Map<string, ManifestEntry>}
 */
function chunksOf(manifest) {
  return new Map(Object.entries(manifest).filter(([, entry]) => SCRIPT.test(entry.file)));
}

/**
 * Returns one line per problem of the build in `buildFolder` against `budgets`.
 * @param {string} buildFolder
 * @param {Budget[]} budgets
 * @returns {string[]}
 */
export function findProblems(buildFolder, budgets) {
  const manifest = JSON.parse(readFileSync(join(buildFolder, "manifest.json"), "utf8"));
  const chunks = chunksOf(manifest);
  const named = new Set(budgets.flatMap((budget) => loadedWith(chunks, budget.source)));
  const problems = [...chunks.keys()]
    .filter((source) => !named.has(source))
    .map((source) => `${RULE}: chunk ${source} is named by no row of the budgets`);
  for (const budget of budgets) {
    if (!chunks.has(budget.source)) {
      problems.push(`${budget.rule}: chunk ${budget.source} is not in the build`);
      continue;
    }
    const size = chunkFiles(loadedWith(chunks, budget.source).map((key) => chunks.get(key)))
      .map((file) => compressedSize(readFileSync(join(buildFolder, file))))
      .reduce((total, fileSize) => total + fileSize, 0);
    problems.push(...problemsOf(budget, size));
  }
  return problems;
}

/**
 * Returns the rows of the budgets at `path`: those of a file, or of every file of a folder. Throws
 * when two rows name one chunk: only one area has it.
 * @param {string} path
 * @returns {Budget[]}
 */
function budgetsAt(path) {
  const files = statSync(path).isDirectory()
    ? readdirSync(path)
        .filter((name) => name.endsWith(".json"))
        .sort()
        .map((name) => join(path, name))
    : [path];
  const budgets = files.flatMap((file) => JSON.parse(readFileSync(file, "utf8")).chunks);
  const sources = budgets.map(({ source }) => source);
  const repeated = sources.find((source, place) => sources.indexOf(source) !== place);
  if (repeated !== undefined) {
    throw new Error(`two rows name the chunk ${repeated}`);
  }
  return budgets;
}

const [buildFolder, budgetsPlace = DEFAULT_BUDGETS] = argv.slice(2);
if (buildFolder === undefined) {
  console.log("Usage: node scripts/ci/check_size_budget.mjs <build folder> [<budgets file or folder>]");
  exit(1);
}
try {
  const budgets = budgetsAt(budgetsPlace);
  const problems = findProblems(buildFolder, budgets);
  for (const problem of problems) {
    console.log(problem);
  }
  exit(problems.length > 0 ? 1 : 0);
} catch (error) {
  console.log(`${RULE}: the build cannot be measured: ${error instanceof Error ? error.message : error}`);
  exit(1);
}

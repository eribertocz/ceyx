// @ts-check
/**
 * The check `size-budget` (ENG-7.4, PRF-3.16): every chunk of the build of the browser
 * application is within its budget.
 *
 * The build is read through its Vite manifest, `manifest.json` of the build folder. A chunk is an
 * entry of the manifest whose `file` is a script; its files are that script, its `css` and its
 * `assets`. A chunk's size is the sum of the sizes of its files, each compressed with Brotli at
 * quality 11 by `zlib` of Node; 1 KB is 1 000 bytes. A font file (`.woff2`, `.woff`, `.ttf`,
 * `.otf`) is never counted: the browser fetches it only when a character of its `unicode-range`
 * is drawn, not when the chunk starts. The budgets are the rows of
 * `size_budgets.json`, next to this file: each names the rule of its chunk, the manifest key of
 * the chunk's source (`source`) and its budget in bytes. The check fails when a chunk is over its
 * budget, when a chunk of the build is named by no row, and when a row names a chunk the build
 * does not have.
 *
 * Prints one line per problem and exits with the status 1 when there is one; prints nothing and
 * exits with 0 otherwise.
 *
 * Usage: node scripts/ci/check_size_budget.mjs <build folder> [<budgets file>]
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { argv, exit } from "node:process";
import { fileURLToPath } from "node:url";
import { brotliCompressSync, constants } from "node:zlib";

const RULE = "PRF-3.16";
const DEFAULT_BUDGETS = fileURLToPath(new URL("size_budgets.json", import.meta.url));
const SCRIPT = /\.m?js$/;
const FONT = /\.(woff2|woff|ttf|otf)$/;

/**
 * @typedef {{ rule: string, chunk: string, source: string, budget_bytes: number }} Budget
 * @typedef {{ file: string, css?: string[], assets?: string[] }} ManifestEntry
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
 * Returns the counted files of one chunk: its script, its style sheets and its assets that are
 * not fonts, each once.
 * @param {ManifestEntry} entry
 * @returns {string[]}
 */
function chunkFiles(entry) {
  const files = [entry.file, ...(entry.css ?? []), ...(entry.assets ?? [])];
  return [...new Set(files)].filter((file) => !FONT.test(file));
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
  const named = new Set(budgets.map((budget) => budget.source));
  const problems = [...chunks.keys()]
    .filter((source) => !named.has(source))
    .map((source) => `${RULE}: chunk ${source} is named by no row of the budgets`);
  for (const budget of budgets) {
    const entry = chunks.get(budget.source);
    if (entry === undefined) {
      problems.push(`${budget.rule}: chunk ${budget.source} is not in the build`);
      continue;
    }
    const size = chunkFiles(entry)
      .map((file) => compressedSize(readFileSync(join(buildFolder, file))))
      .reduce((total, fileSize) => total + fileSize, 0);
    if (size > budget.budget_bytes) {
      problems.push(
        `${budget.rule}: chunk ${budget.source} is ${size} bytes with Brotli, ` +
          `more than its budget of ${budget.budget_bytes}`,
      );
    }
  }
  return problems;
}

const [buildFolder, budgetsFile = DEFAULT_BUDGETS] = argv.slice(2);
if (buildFolder === undefined) {
  console.log("Usage: node scripts/ci/check_size_budget.mjs <build folder> [<budgets file>]");
  exit(1);
}
try {
  const budgets = JSON.parse(readFileSync(budgetsFile, "utf8")).chunks;
  const problems = findProblems(buildFolder, budgets);
  for (const problem of problems) {
    console.log(problem);
  }
  exit(problems.length > 0 ? 1 : 0);
} catch (error) {
  console.log(`${RULE}: the build cannot be measured: ${error instanceof Error ? error.message : error}`);
  exit(1);
}

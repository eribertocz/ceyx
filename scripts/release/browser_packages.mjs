// @ts-check
/**
 * Lists the packages of npm inside the browser application (REL-1.3): it runs the build of
 * `browser/vite.config.ts` again without writing it, and takes the package of every module that
 * leaves text in a file of the application, of every style sheet, whose typefaces go with it,
 * and Lucide, from which `browser/scripts/copy-icons.mjs` copies the icons. It writes the folders
 * of those packages, sorted, as a JSON list. Every package under `dependencies` in
 * `browser/package.json` must be among them, so that one this script cannot see stops the release.
 *
 * Usage: node scripts/release/browser_packages.mjs <output>
 */
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { fileURLToPath, pathToFileURL } from "node:url";

const browser = fileURLToPath(new URL("../../browser/", import.meta.url));
const COPIED = ["lucide"];
const PACKAGE = /^(.*\/node_modules\/(?:@[^/]+\/)?[^/]+)\//;

/** The folders of the packages found, each once. */
const folders = new Set(COPIED.map((name) => `${browser}node_modules/${name}`));

/** Adds the package that holds the module `id`, when it is a module of a package. */
function add(/** @type {string} */ id) {
  const folder = PACKAGE.exec(id.replaceAll("\\", "/").replace(/^\0/, ""))?.[1];
  if (folder !== undefined) folders.add(folder);
}

const collector = {
  name: "browser-packages",
  generateBundle(/** @type {unknown} */ _options, /** @type {Record<string, any>} */ bundle) {
    for (const file of Object.values(bundle)) {
      for (const [id, module] of Object.entries(file.modules ?? {})) {
        if (module.renderedLength > 0 || /\.css(\?|$)/.test(id)) add(id);
      }
    }
  },
};

const output = process.argv[2];
if (output === undefined) throw new Error("usage: browser_packages.mjs <output>");
const vite = createRequire(`${browser}package.json`).resolve("vite");
const { build } = await import(pathToFileURL(vite).href);
await build({
  root: browser,
  configFile: `${browser}vite.config.ts`,
  logLevel: "error",
  plugins: [collector],
  build: { write: false },
});

const { dependencies } = JSON.parse(readFileSync(`${browser}package.json`, "utf8"));
for (const name of Object.keys(dependencies)) {
  if (!folders.has(`${browser}node_modules/${name}`)) {
    throw new Error(`REL-1.3: ${name} was not found inside the browser application`);
  }
}
for (const folder of folders) {
  if (!existsSync(`${folder}/package.json`)) throw new Error(`REL-1.3: no package at ${folder}`);
}
writeFileSync(output, `${JSON.stringify([...folders].sort(), null, 2)}\n`);

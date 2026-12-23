// @ts-check
/**
 * Reading the schemas and what they may name, and writing the generated modules.
 */

import { Failure, compareTexts } from "./json.mjs";
import { CONTRACT_NAMES, OUTPUT, REGISTRY, SAMPLES, files, paths, process, urls } from "./node.mjs";
import { INVALID_DOCUMENT, SCHEMA_SUFFIX } from "./subset.mjs";

/**
 * @typedef {import("./module.mjs").Module} Module
 */

/**
 * @typedef {import("./subset.mjs").Known} Known
 */
/**
 * The text of the file at `path`.
 * @param {URL} path
 */
export function read(path) {
  try {
    return files.readFileSync(path, "utf8");
  } catch (error) {
    throw new Failure(`${path.pathname}: : ${error instanceof Error ? error.message : ""}`);
  }
}

/**
 * The names of the schema files of the folder `folder`, in byte order.
 * @param {URL} folder
 */
export function schemaFiles(folder) {
  try {
    return files
      .readdirSync(folder)
      .filter((name) => name.endsWith(SCHEMA_SUFFIX))
      .sort(compareTexts);
  } catch (error) {
    throw new Failure(`${folder.pathname}: : ${error instanceof Error ? error.message : ""}`);
  }
}

/**
 * What a schema may name outside itself, read from the repository.
 * @param {string[]} schemaNames the schema files of `contracts/schemas/`
 * @returns {Known}
 */
export function knownOf(schemaNames) {
  const contracts = [...read(CONTRACT_NAMES).matchAll(/^ {2}"(ceyx\.[a-z_]+)",$/gm)].flatMap(
    (match) => match[1] ?? [],
  );
  const codes = read(REGISTRY)
    .split("\n")
    .filter((line) => line.startsWith("| `CYX_"))
    .flatMap((line) => {
      const cells = line.split("|").map((cell) => cell.trim());
      return cells[2] === INVALID_DOCUMENT ? [(cells[1] ?? "").replaceAll("`", "")] : [];
    });
  const schemas = schemaNames.map((name) => name.slice(0, -SCHEMA_SUFFIX.length));
  return { contracts, schemas, forms: new Map(), codes };
}

/**
 * The test schemas the arguments name: each file, and each schema file of each folder, sorted by
 * their names, as (file name, address).
 * @param {string[]} arguments_
 * @returns {[string, URL][]}
 */
export function sampleFiles(arguments_) {
  /** @type {[string, URL][]} */
  const found = [];
  for (const argument of arguments_) {
    const address = urls.pathToFileURL(paths.resolve(process.cwd(), argument));
    if (files.existsSync(address) && files.statSync(address).isDirectory()) {
      const folder = new URL(`${address.href}/`);
      found.push(
        ...schemaFiles(folder).map(
          (name) => /** @type {[string, URL]} */ ([name, new URL(name, folder)]),
        ),
      );
    } else {
      found.push([address.pathname.split("/").at(-1) ?? argument, address]);
    }
  }
  found.sort(([left], [right]) => compareTexts(left, right));
  found.forEach(([name], index) => {
    if (index > 0 && found[index - 1]?.[0] === name) {
      throw new Failure(`${name}: : two test schemas have this name`);
    }
  });
  return found;
}

/**
 * Writes `modules` into the output: a file whose bytes change is written to a new file then
 * renamed over the old one, a file whose bytes do not change is left as it is, and every other
 * `.ts` file of the output is removed.
 * @param {Module[]} modules
 */
export function writeModules(modules) {
  files.mkdirSync(new URL(`${SAMPLES}/`, OUTPUT), { recursive: true });
  const written = new Set(modules.map((module) => module.path));
  for (const module of modules) {
    const target = new URL(module.path, OUTPUT);
    const text = module.text();
    if (files.existsSync(target) && files.readFileSync(target, "utf8") === text) {
      continue;
    }
    const temporary = new URL(`${module.path}.new`, OUTPUT);
    files.writeFileSync(temporary, text);
    files.renameSync(temporary, target);
  }
  for (const folder of ["", `${SAMPLES}/`]) {
    for (const name of files.readdirSync(new URL(folder, OUTPUT))) {
      if (name.endsWith(".ts") && !written.has(`${folder}${name}`)) {
        files.rmSync(new URL(`${folder}${name}`, OUTPUT));
      }
    }
  }
}

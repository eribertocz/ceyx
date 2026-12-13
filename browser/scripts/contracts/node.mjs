// @ts-check
/**
 * The modules of Node.js the generator uses, and the places it reads and writes.
 */

/**
 * @typedef {{
 *   readFileSync(path: URL, encoding: "utf8"): string,
 *   writeFileSync(path: URL, text: string): void,
 *   renameSync(from: URL, to: URL): void,
 *   rmSync(path: URL): void,
 *   mkdirSync(path: URL, options: { recursive: true }): void,
 *   readdirSync(path: URL): string[],
 *   existsSync(path: URL): boolean,
 *   statSync(path: URL): { isDirectory(): boolean },
 * }} FileSystem
 * @typedef {{ argv: string[], cwd(): string, exitCode?: number | string | undefined, stderr: { write(text: string): boolean } }} Process
 * @typedef {{ pathToFileURL(path: string): URL }} UrlModule
 * @typedef {{ resolve(...paths: string[]): string }} PathModule
 */
/** The modules of Node.js, by specifiers the type checker of the browser does not resolve. */
export const SPECIFIERS = {
  files: "node:fs",
  process: "node:process",
  url: "node:url",
  path: "node:path",
};

/** @type {FileSystem} */
export const files = await import(SPECIFIERS.files);

/** @type {Process} */
export const process = (await import(SPECIFIERS.process)).default;

/** @type {UrlModule} */
export const urls = await import(SPECIFIERS.url);

/** @type {PathModule} */
export const paths = await import(SPECIFIERS.path);

/** The root of the repository, from the place of this script. */
export const REPOSITORY = new URL("../../../", import.meta.url);

/** The folder of the schemas. */
export const SCHEMAS = new URL("contracts/schemas/", REPOSITORY);

/** The registry of the error codes (ERR-1.2). */
export const REGISTRY = new URL("spec/reference/error-codes.md", REPOSITORY);

/** The closed list of the contract names (CON-1.21). */
export const CONTRACT_NAMES = new URL(
  "browser/src/contracts/document/contract-name.ts",
  REPOSITORY,
);

/** The folder of the generated files. */
export const OUTPUT = new URL("browser/generated/contracts/", REPOSITORY);

/** The folder of the generated test schemas, inside the output. */
export const SAMPLES = "samples";

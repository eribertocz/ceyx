// @ts-check
/**
 * Writes the Brotli and gzip forms of every file of the built application, at build time
 * (ADM-8.12, CIN-4.6): next to each file `name`, `name.br` and `name.gz`, which the executable
 * embeds with it. Files already ending in `.br` or `.gz` are left as they are. The same files
 * give the same bytes on every platform (ENG-4.1). The web manifest is finished before
 * (IDY-1.6). gzip writes no time, and its byte of the
 * operating system is always 255, "unknown" (RFC 1952, 2.3.1).
 *
 * Usage: node scripts/compress.mjs [folder]
 */

/**
 * @typedef {{
 *   readdirSync(path: string, options: { withFileTypes: true }): { name: string, isDirectory(): boolean }[],
 *   readFileSync(path: string): Uint8Array,
 *   writeFileSync(path: string, bytes: Uint8Array): void,
 * }} FileSystem
 * @typedef {{
 *   brotliCompressSync(bytes: Uint8Array, options: { params: Record<number, number> }): Uint8Array,
 *   gzipSync(bytes: Uint8Array, options: { level: number }): Uint8Array,
 *   constants: Record<string, number>,
 * }} Compression
 * @typedef {{ argv: string[] }} Process
 * @typedef {{ fileURLToPath(address: URL): string }} Addresses
 */

import { finishManifest } from "./installed.mjs";

/** The modules of Node.js, by specifiers the type checker does not resolve. */
const SPECIFIERS = {
  files: "node:fs",
  compression: "node:zlib",
  process: "node:process",
  addresses: "node:url",
};

/** @type {FileSystem} */
const files = await import(SPECIFIERS.files);

/** @type {Compression} */
const compression = await import(SPECIFIERS.compression);

/** @type {Process} */
const process = (await import(SPECIFIERS.process)).default;

/** @type {Addresses} */
const addresses = await import(SPECIFIERS.addresses);

/** The ends of the names of the compressed forms. */
const COMPRESSED_SUFFIXES = [".br", ".gz"];

/** The position of the byte of the operating system in a gzip header (RFC 1952, 2.3). */
const GZIP_SYSTEM_POSITION = 9;

/** The byte of an unknown operating system (RFC 1952, 2.3.1). */
const UNKNOWN_SYSTEM = 255;

/**
 * The paths of the files under `folder` that are not compressed forms, in the order of their
 * names compared by code unit.
 *
 * @param {string} folder
 * @returns {string[]}
 */
function filesUnder(folder) {
  const entries = files
    .readdirSync(folder, { withFileTypes: true })
    .toSorted((left, right) => (left.name < right.name ? -1 : left.name > right.name ? 1 : 0));
  return entries.flatMap((entry) => {
    const path = `${folder}/${entry.name}`;
    if (entry.isDirectory()) {
      return filesUnder(path);
    }
    return COMPRESSED_SUFFIXES.some((suffix) => entry.name.endsWith(suffix)) ? [] : [path];
  });
}

/**
 * `bytes` compressed with Brotli at its best quality.
 *
 * @param {Uint8Array} bytes
 * @returns {Uint8Array}
 */
function brotli(bytes) {
  const { BROTLI_PARAM_QUALITY, BROTLI_MAX_QUALITY } = compression.constants;
  if (BROTLI_PARAM_QUALITY === undefined || BROTLI_MAX_QUALITY === undefined) {
    throw new Error("node:zlib has no Brotli quality");
  }
  return compression.brotliCompressSync(bytes, {
    params: { [BROTLI_PARAM_QUALITY]: BROTLI_MAX_QUALITY },
  });
}

/**
 * `bytes` compressed with gzip at its best level, its byte of the operating system unknown.
 *
 * @param {Uint8Array} bytes
 * @returns {Uint8Array}
 */
function gzip(bytes) {
  const compressed = compression.gzipSync(bytes, { level: 9 });
  compressed[GZIP_SYSTEM_POSITION] = UNKNOWN_SYSTEM;
  return compressed;
}

const folder =
  process.argv[2] ?? addresses.fileURLToPath(new URL("../../target/browser", import.meta.url));
finishManifest(folder);
for (const path of filesUnder(folder)) {
  const bytes = files.readFileSync(path);
  files.writeFileSync(`${path}.br`, brotli(bytes));
  files.writeFileSync(`${path}.gz`, gzip(bytes));
}

// @ts-check
/**
 * Generates the contracts of the browser application from `contracts/schemas/` (CON-1.11,
 * CON-1.26), as the build script of the Rust crate Contracts does: reads every schema in byte
 * order of the file names, checks it against the closed subset of JSON Schema of CON-1.26 and
 * writes, into `browser/generated/contracts/`, for each contract its TypeScript types, its
 * schema table (the data the checker of `src/contracts/schema/` applies), the converter of a
 * checked tree to its type and its reader; then `index.ts`, which chooses the reader by the
 * contract of a document, and `marks.ts`, the places each contract marks as values of Accipiter
 * (CON-1.27). Nothing generated is committed.
 *
 * The test schemas given as arguments (files, or folders whose `*.schema.json` are read) are
 * generated the same way into `samples/`, with no entry in `index.ts`.
 *
 * A schema the check refuses fails the generator before anything is written, with one line
 * `<file>: <JSON Pointer>: <what is refused>` on standard error and the exit status 1. Two runs
 * on the same schemas write the same bytes; a file whose bytes do not change is not rewritten.
 *
 * The work is done by the modules of `scripts/contracts/`; this file is the entry point.
 *
 * Usage: node scripts/generate-contracts.mjs [test schema file or folder]...
 */

import { writeModules } from "./contracts/files.mjs";
import { generate } from "./contracts/generate.mjs";
import { Failure } from "./contracts/json.mjs";
import { process } from "./contracts/node.mjs";

try {
  writeModules(generate(process.argv.slice(2)));
} catch (error) {
  if (!(error instanceof Failure)) {
    throw error;
  }
  process.stderr.write(`${error.line}\n`);
  process.exitCode = 1;
}

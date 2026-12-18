import { expect, test } from "vitest";

import {
  ALL_CONTRACT_NAMES,
  ALL_ERROR_CODES,
  contractNameFrom,
  documentLimits,
  parseContractVersion,
  readDocument,
} from "../../src/contracts/index";

/** The part of `node:fs` these tests use. */
interface FileSystem {
  readonly readFileSync: (path: URL) => Uint8Array;
  readonly readdirSync: (path: URL) => string[];
}

/** Whether `value` has the functions of [`FileSystem`]. */
function isFileSystem(value: unknown): value is FileSystem {
  return (
    typeof value === "object" &&
    value !== null &&
    "readFileSync" in value &&
    typeof value.readFileSync === "function" &&
    "readdirSync" in value &&
    typeof value.readdirSync === "function"
  );
}

/** `node:fs`, loaded by a specifier the type checker does not resolve (no Node types). */
async function fileSystem(): Promise<FileSystem> {
  const specifier = "node:fs";
  const loaded: unknown = await import(specifier);
  if (!isFileSystem(loaded)) {
    throw new Error("node:fs is not available");
  }
  return loaded;
}

/** The address of `path`, relative to the root of the repository. */
function inRepository(path: string): URL {
  return new URL(`../../../${path}`, import.meta.url);
}

const decoder = new TextDecoder();

test("con_1_21_the_contract_names_are_those_of_the_rust_module_in_order", async () => {
  const files = await fileSystem();
  const rust = decoder.decode(
    files.readFileSync(inRepository("crates/contracts/src/document/contract_name.rs")),
  );
  const names = [...rust.matchAll(/^ {4}[A-Za-z]+ => "(ceyx\.[a-z_]+)",$/gm)].map(
    (match) => match[1],
  );
  expect(names).toHaveLength(34);
  expect([...ALL_CONTRACT_NAMES]).toEqual(names);
  for (const name of ALL_CONTRACT_NAMES) {
    expect(contractNameFrom(name)).toBe(name);
  }
  expect(contractNameFrom("Ceyx.error")).toBeUndefined();
  expect(contractNameFrom(" ceyx.error")).toBeUndefined();
  expect(contractNameFrom("ceyx.unknown")).toBeUndefined();
});

test("con_1_2_only_a_three_part_version_without_leading_zeros_is_a_version", () => {
  expect(parseContractVersion("1.0.0")?.text).toBe("1.0.0");
  expect(parseContractVersion("4294967295.10.0")?.text).toBe("4294967295.10.0");
  const invalid = [
    "01.0.0",
    "1.0",
    "1.0.0-rc1",
    "4294967296.0.0",
    "1.0.0.0",
    "",
    "1..0",
    "a.b.c",
    "+1.0.0",
  ];
  for (const text of invalid) {
    expect(parseContractVersion(text)).toBeUndefined();
  }
});

test("con_1_19_every_error_code_is_a_row_of_the_registry", async () => {
  const files = await fileSystem();
  const registry = decoder.decode(
    files.readFileSync(inRepository("spec/reference/error-codes.md")),
  );
  expect(ALL_ERROR_CODES).toHaveLength(16);
  for (const code of ALL_ERROR_CODES) {
    expect(registry.includes(`\n| \`${code}\` |`), code).toBe(true);
  }
});

test("con_1_18_every_published_example_passes_the_common_reading", async () => {
  const files = await fileSystem();
  const version = parseContractVersion("1.0.0");
  const limits = documentLimits(1_048_576, 100);
  if (version === undefined || limits === undefined) {
    throw new Error("invalid test setup");
  }
  const folders = files.readdirSync(inRepository("contracts/examples/"));
  expect(folders.length).toBeGreaterThan(0);
  for (const folder of folders) {
    const contract = contractNameFrom(folder);
    expect(contract, folder).toBeDefined();
    if (contract === undefined) {
      continue;
    }
    for (const file of files.readdirSync(inRepository(`contracts/examples/${folder}/`))) {
      const bytes = files.readFileSync(inRepository(`contracts/examples/${folder}/${file}`));
      const result = readDocument(new Uint8Array(bytes), contract, [version], limits, () => true);
      expect(result.ok, `${folder}/${file}`).toBe(true);
    }
  }
});

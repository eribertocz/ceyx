import { describe, expect, test } from "vitest";

import {
  type ContractName,
  type Finding,
  contractNameFrom,
  documentLimits,
  parseContractVersion,
  readContract,
  readDocument,
} from "../../src/contracts/index";
import { isBrandPath, isColor, isSha256Hex } from "../../src/contracts/schema/patterns";
import { PATTERNS } from "../../scripts/contracts/subset.mjs";
import { TEST_SCHEMA_ARGUMENTS, fileSystem, inRepository, runNode, textOf } from "./node";

/** The generator, from the folder `browser/`. */
const GENERATOR = "scripts/generate-contracts.mjs";

/** The first findings of reading `bytes` as `contract`: of strict reading, or of its schema. */
function findingsOf(bytes: Uint8Array, contract: ContractName): readonly Finding[] {
  const version = parseContractVersion("1.0.0");
  const limits = documentLimits(5_000_000, 32);
  if (version === undefined || limits === undefined) {
    throw new Error("invalid test setup");
  }
  const read = readDocument(bytes, contract, [version], limits, () => true);
  if (!read.ok) {
    return read.findings.items;
  }
  const typed = readContract(read.document);
  if (typed === undefined) {
    throw new Error(`no generated reader for ${contract}`);
  }
  return typed.ok ? [] : typed.findings.items;
}

/** The contract named by `folder`, which the test knows to be one. */
function contractOf(folder: string): ContractName {
  const contract = contractNameFrom(folder);
  if (contract === undefined) {
    throw new Error(`not a contract: ${folder}`);
  }
  return contract;
}

/** The JSON files of `contracts/<part>/<folder>/`, sorted, as (name, bytes). */
async function filesOf(part: string, folder: string): Promise<[string, Uint8Array][]> {
  const files = await fileSystem();
  return files
    .readdirSync(inRepository(`contracts/${part}/${folder}/`))
    .filter((name) => name.endsWith(".json"))
    .sort()
    .map((name) => [
      name,
      new Uint8Array(files.readFileSync(inRepository(`contracts/${part}/${folder}/${name}`))),
    ]);
}

/** The folders of `contracts/<part>/`, sorted. */
async function foldersOf(part: string): Promise<string[]> {
  const files = await fileSystem();
  return files.readdirSync(inRepository(`contracts/${part}/`)).sort();
}

/** Every file under `browser/generated/contracts/`, by its path there, with its bytes. */
async function generatedFiles(): Promise<Map<string, string>> {
  const files = await fileSystem();
  const found = new Map<string, string>();
  const walk = (path: string): void => {
    for (const name of files
      .readdirSync(inRepository(`browser/generated/contracts/${path}`))
      .sort()) {
      const inner = `${path}${name}`;
      if (files.statSync(inRepository(`browser/generated/contracts/${inner}`)).isDirectory()) {
        walk(`${inner}/`);
      } else {
        found.set(
          inner,
          new TextDecoder().decode(
            files.readFileSync(inRepository(`browser/generated/contracts/${inner}`)),
          ),
        );
      }
    }
  };
  walk("");
  return found;
}

/** Whether `value` is an object of entries `{pointer, code}`, by file name. */
function isExpected(
  value: unknown,
): value is Record<string, { readonly pointer: string; readonly code: string }> {
  return (
    typeof value === "object" &&
    value !== null &&
    Object.values(value).every(
      (entry: unknown) =>
        typeof entry === "object" &&
        entry !== null &&
        "pointer" in entry &&
        typeof entry.pointer === "string" &&
        "code" in entry &&
        typeof entry.code === "string",
    )
  );
}

describe("the readers generated from the schemas", () => {
  test("con_1_11_con_1_26_every_example_is_read_with_its_contract_without_finding", async () => {
    let count = 0;
    for (const folder of await foldersOf("examples")) {
      const contract = contractOf(folder);
      for (const [name, bytes] of await filesOf("examples", folder)) {
        expect(
          findingsOf(bytes, contract).map((finding) => [finding.code, finding.place.text]),
          `${folder}/${name}`,
        ).toEqual([]);
        count += 1;
      }
    }
    expect(count).toBeGreaterThanOrEqual(7);
  });

  test("con_1_16_every_invalid_file_of_every_test_kit_gives_its_place_and_code", async () => {
    let kits = 0;
    for (const folder of await foldersOf("test-kit")) {
      const contract = contractOf(folder);
      const expected: unknown = JSON.parse(
        await textOf(`contracts/test-kit/${folder}/expected.json`),
      );
      if (!isExpected(expected)) {
        throw new Error(`${folder}/expected.json has another form`);
      }
      // The code of a finding of `ceyx.step` is not compared, only its place.
      const told = (place?: string, code?: string) =>
        contract === "ceyx.step" ? [place] : [place, code];
      const files = (await filesOf("test-kit", folder)).filter(
        ([name]) => name !== "expected.json",
      );
      expect(files.length, folder).toBe(Object.keys(expected).length);
      for (const [name, bytes] of files) {
        const wanted = expected[name];
        const first = findingsOf(bytes, contract)[0];
        expect(first, `${folder}/${name}`).toBeDefined();
        expect(told(first?.place.text, first?.code), `${folder}/${name}`).toEqual(
          told(wanted?.pointer, wanted?.code),
        );
      }
      kits += 1;
    }
    expect(kits).toBeGreaterThanOrEqual(2);
  });

  test("con_1_26_a_contract_without_a_schema_has_no_reader", () => {
    const version = parseContractVersion("1.0.0");
    const limits = documentLimits(1_048_576, 100);
    if (version === undefined || limits === undefined) {
      throw new Error("invalid test setup");
    }
    const bytes = new TextEncoder().encode(
      '{"contract":"ceyx.reference","contract_version":"1.0.0"}',
    );
    const read = readDocument(bytes, "ceyx.reference", [version], limits, () => true);
    if (!read.ok) {
      throw new Error("the document was refused");
    }
    expect(readContract(read.document)).toBeUndefined();
  });
});

describe("the contracts added to the closed list", () => {
  test.each([
    ["con_43_2_ceyx_installation_is_a_known_contract_name", "ceyx.installation"],
    ["con_44_2_ceyx_sessions_is_a_known_contract_name", "ceyx.sessions"],
  ])("%s", (_, name) => {
    const contract = contractOf(name);
    const version = parseContractVersion("1.0.0");
    const limits = documentLimits(1_048_576, 100);
    if (version === undefined || limits === undefined) {
      throw new Error("invalid test setup");
    }
    const bytes = new TextEncoder().encode(`{"contract":"${name}","contract_version":"1.0.0"}`);
    const read = readDocument(bytes, contract, [version], limits, () => true);
    expect(read.ok && read.document.contract).toBe(name);
  });
});

/** The 64 hexadecimal digits of the tests of patterns. */
const DIGITS = "0123456789abcdef".repeat(4);

/** The patterns added to the table of CON-1.26, each with its function, texts it accepts and texts it refuses. */
const ADDED_PATTERNS: readonly [
  string,
  (text: string) => boolean,
  readonly string[],
  readonly string[],
][] = [
  [
    "^[0-9a-f]{64}$",
    isSha256Hex,
    [DIGITS, "0".repeat(64)],
    [
      "",
      DIGITS.slice(1),
      `${DIGITS}0`,
      DIGITS.toUpperCase(),
      `sha256:${DIGITS}`,
      `${DIGITS.slice(1)}g`,
    ],
  ],
  [
    "^#[0-9a-f]{6}$",
    isColor,
    ["#000000", "#a1b2c3", "#ffffff"],
    ["", "#", "000000", "#00000", "#0000000", "#A1B2C3", "#a1b2cg", "##00000"],
  ],
  [
    "^/brand/[0-9a-f]{64}$",
    isBrandPath,
    [`/brand/${DIGITS}`],
    [
      "",
      "/brand/",
      `brand/${DIGITS}`,
      `/brand/${DIGITS.slice(1)}`,
      `/brand/${DIGITS}0`,
      `/brand/${DIGITS.toUpperCase()}`,
      `/brand/sha256:${DIGITS}`,
      `/brands/${DIGITS}`,
      `/brand/${DIGITS}/`,
    ],
  ],
];

describe("the patterns added to the table of CON-1.26", () => {
  test.each(ADDED_PATTERNS)(
    "con_1_26_the_pattern_%s_has_its_own_function",
    (_, matches, valid, invalid) => {
      for (const text of valid) {
        expect(matches(text), text).toBe(true);
      }
      for (const text of invalid) {
        expect(matches(text), text).toBe(false);
      }
    },
  );

  test.each(ADDED_PATTERNS)(
    "con_1_26_the_pattern_%s_is_accepted_by_the_schema_subset",
    (pattern, matches) => {
      expect(PATTERNS.get(pattern)).toBe(matches.name);
    },
  );
});

describe("the generator", () => {
  test("con_1_11_two_runs_of_the_generator_write_the_same_bytes", async () => {
    const first = await runNode([GENERATOR, ...TEST_SCHEMA_ARGUMENTS]);
    expect(first.stderr).toBe("");
    expect(first.status).toBe(0);
    const written = await generatedFiles();
    const second = await runNode([GENERATOR, ...TEST_SCHEMA_ARGUMENTS]);
    expect(second.status).toBe(0);
    expect(await generatedFiles()).toEqual(written);
    expect(written.size).toBeGreaterThan(12);
    for (const path of written.keys()) {
      expect(path.endsWith(".ts"), path).toBe(true);
    }
  });

  test("con_1_26_the_test_schemas_of_the_rust_build_are_generated_without_error", async () => {
    const run = await runNode([GENERATOR, ...TEST_SCHEMA_ARGUMENTS]);
    expect(run.stderr).toBe("");
    expect(run.status).toBe(0);
    const written = await generatedFiles();
    const files = await fileSystem();
    const schemas = files.readdirSync(inRepository("crates/contracts/build/test_schemas/"));
    expect(schemas.length).toBeGreaterThanOrEqual(6);
    for (const schema of schemas) {
      const sample = `samples/${schema.replace(".schema.json", "")}.ts`;
      expect(written.has(sample), sample).toBe(true);
    }
  });

  test.each([
    [
      "format",
      "format.schema.json: /properties/day/format: a keyword the table of CON-1.26 does not accept here",
    ],
    [
      "pattern",
      "pattern.schema.json: /properties/word/pattern: a form of the keyword the table of CON-1.26 does not accept",
    ],
    [
      "missing_entry",
      "missing_entry.schema.json: /properties/part/$ref: `$ref` names a schema or a `$defs` entry that does not exist",
    ],
    [
      "values_beside",
      "values_beside.schema.json: /properties/cell/x-ceyx-values: `x-ceyx-values` stands alone in its schema",
    ],
    [
      "map_without_names",
      "map_without_names.schema.json: /properties/counts/additionalProperties: an `additionalProperties` schema is a map: in an object schema with `propertyNames` and without `properties`, `required`, `dependentRequired` or `allOf`",
    ],
  ])(
    "con_1_26_a_schema_outside_the_subset_fails_the_generator_naming_its_keyword: %s",
    async (name, line) => {
      const before = await generatedFiles();
      const run = await runNode([
        GENERATOR,
        ...TEST_SCHEMA_ARGUMENTS,
        `tests/contracts/invalid-schemas/${name}.schema.json`,
      ]);
      expect(run.status).toBe(1);
      expect(run.stderr).toBe(`${line}\n`);
      expect(await generatedFiles()).toEqual(before);
    },
  );
});

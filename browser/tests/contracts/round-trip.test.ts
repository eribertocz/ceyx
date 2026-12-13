import { describe, expect, test } from "vitest";

import type { ErrorDocument } from "../../generated/contracts/error";
import {
  SAMPLE_BROWSER_VALUES_MARKS,
  readSampleBrowserValues,
  writeSampleBrowserValues,
} from "../../generated/contracts/samples/browser_values";
import { readSampleCodes, writeSampleCodes } from "../../generated/contracts/samples/codes";
import {
  readSampleKeywords,
  writeSampleKeywords,
} from "../../generated/contracts/samples/keywords";
import { readSampleMaps, writeSampleMaps } from "../../generated/contracts/samples/maps";
import {
  readSampleMinimums,
  writeSampleMinimums,
} from "../../generated/contracts/samples/minimums";
import {
  readSampleTaggedChoice,
  writeSampleTaggedChoice,
} from "../../generated/contracts/samples/tagged_choice";
import {
  SAMPLE_VALUES_MARKS,
  readSampleValues,
  writeSampleValues,
} from "../../generated/contracts/samples/values";
import {
  type ContractName,
  type Node,
  type Reading,
  canonicalBytes,
  contractNameFrom,
  documentLimits,
  parseContractVersion,
  readAndWrite,
  readDocument,
  writeContract,
} from "../../src/contracts/index";
import type { MarkedPlaces } from "../../src/contracts/document/accipiter-value";
import { type ReadDocument, readMarked } from "../../src/contracts/document/read";
import type { PositionOf } from "../../src/contracts/schema/check";
import { fileSystem, inRepository } from "./node";

/** The folders of the test schemas, from the root of the repository. */
const TEST_SCHEMA_FOLDERS = [
  "crates/contracts/build/test_schemas/",
  "browser/tests/contracts/schemas/",
] as const;

/** `bytes` read by strict reading without a schema as `contract`, which the test knows to be accepted. */
function accepted(bytes: Uint8Array, contract: ContractName, marked?: MarkedPlaces): ReadDocument {
  const version = parseContractVersion("1.0.0");
  const limits = documentLimits(5_000_000, 100);
  if (version === undefined || limits === undefined) {
    throw new Error("invalid test setup");
  }
  const read =
    marked === undefined
      ? readDocument(bytes, contract, [version], limits, () => true)
      : readMarked(bytes, contract, [version], limits, () => true, marked);
  if (!read.ok) {
    throw new Error(`the document was refused: ${new TextDecoder().decode(bytes)}`);
  }
  return read.document;
}

/** The text of the canonical bytes of `node`. */
function canonicalText(node: Node): string {
  return new TextDecoder().decode(canonicalBytes(node));
}

/** The tree of `document` without its envelope, which the test schemas leave to strict reading. */
function withoutEnvelope(document: ReadDocument): Node {
  const tree = document.tree;
  if (tree.kind !== "object") {
    throw new Error("the document is not an object");
  }
  const properties = tree.properties.filter(
    ({ name }) => name !== "contract" && name !== "contract_version",
  );
  return { kind: "object", properties };
}

/** A reader of a test schema. */
type SampleReader<T> = (tree: Node, positionOf: PositionOf) => Reading<T>;

/**
 * `{<rest>}`, with the envelope of `ceyx.error`, read with a test schema and written again: the
 * canonical text of what was written and of the tree read without its envelope.
 */
function sampleRoundTrip<T>(
  rest: string,
  read: SampleReader<T>,
  write: (value: T) => Node,
  marked?: MarkedPlaces,
): [string, string] {
  const bytes = new TextEncoder().encode(
    `{"contract":"ceyx.error","contract_version":"1.0.0",${rest}}`,
  );
  const document = accepted(bytes, "ceyx.error", marked);
  const reading = read(document.tree, (place) => document.positionOf(place));
  if (!reading.ok) {
    throw new Error(`the sample was refused: ${rest}`);
  }
  return [canonicalText(write(reading.value)), canonicalText(withoutEnvelope(document))];
}

/** One valid document of each test schema, by the name of its file, read and written again. */
const SAMPLES: ReadonlyMap<string, () => [string, string]> = new Map([
  [
    "codes",
    () =>
      sampleRoundTrip(
        '"kind":"chart","places":{"main":"m"},"slots":["a","b"],"nested":{"kind":"table","hidden":false},"hidden":false',
        readSampleCodes,
        writeSampleCodes,
      ),
  ],
  [
    "keywords",
    () =>
      sampleRoundTrip('"do":"d","yield":3,"type":true', readSampleKeywords, writeSampleKeywords),
  ],
  [
    "maps",
    () =>
      sampleRoundTrip(
        '"counts":{"b1":1,"a1":2},"labels":{"xy":"abc"},"parts":{"zeta":{"shown":false},"alpha":{"shown":true}}',
        readSampleMaps,
        writeSampleMaps,
      ),
  ],
  [
    "minimums",
    () =>
      sampleRoundTrip(
        '"list":["a"],"pair":{"any":[1,{"x":true}]}',
        readSampleMinimums,
        writeSampleMinimums,
      ),
  ],
  [
    "tagged_choice",
    () =>
      sampleRoundTrip(
        '"item":{"link":"a","enabled":true}',
        readSampleTaggedChoice,
        writeSampleTaggedChoice,
      ),
  ],
  [
    "values",
    () =>
      sampleRoundTrip(
        '"rows":[[null,12.5,"NaN"]],"member":{"months":1,"days":0,"nanoseconds":"0"},"count":2',
        readSampleValues,
        writeSampleValues,
        SAMPLE_VALUES_MARKS,
      ),
  ],
  [
    "browser_values",
    () =>
      sampleRoundTrip(
        '"rows":[[1e-7,true]],"member":"x","count":1,"short":"abc"',
        readSampleBrowserValues,
        writeSampleBrowserValues,
        SAMPLE_BROWSER_VALUES_MARKS,
      ),
  ],
]);

/** The names of the JSON files of the folder `folder` of the repository, sorted. */
async function jsonFiles(folder: string): Promise<string[]> {
  const files = await fileSystem();
  return files
    .readdirSync(inRepository(folder))
    .filter((name) => name.endsWith(".json"))
    .sort();
}

/** The contract named by `folder`, which the test knows to be one. */
function contractOf(folder: string): ContractName {
  const contract = contractNameFrom(folder);
  if (contract === undefined) {
    throw new Error(`not a contract: ${folder}`);
  }
  return contract;
}

describe("the generated writers", () => {
  test("con_1_18_every_example_is_read_and_written_to_the_same_canonical_bytes", async () => {
    const files = await fileSystem();
    const schemas = await jsonFiles("contracts/schemas/");
    let expected = 0;
    let count = 0;
    for (const folder of files.readdirSync(inRepository("contracts/examples/")).sort()) {
      const examples = await jsonFiles(`contracts/examples/${folder}/`);
      if (schemas.includes(`${folder}.schema.json`)) {
        expected += examples.length;
      }
      for (const name of examples) {
        const bytes = new Uint8Array(
          files.readFileSync(inRepository(`contracts/examples/${folder}/${name}`)),
        );
        const document = accepted(bytes, contractOf(folder));
        const written = readAndWrite(document);
        if (written === undefined) {
          continue;
        }
        if (!written.ok) {
          throw new Error(`${folder}/${name} was refused by its schema`);
        }
        expect(canonicalText(written.value), `${folder}/${name}`).toBe(
          canonicalText(document.tree),
        );
        count += 1;
      }
    }
    expect(expected).toBeGreaterThanOrEqual(7);
    expect(count).toBe(expected);
  });

  test("con_1_18_con_1_26_every_sample_of_the_test_schemas_is_written_again", async () => {
    let count = 0;
    for (const folder of TEST_SCHEMA_FOLDERS) {
      for (const file of await jsonFiles(folder)) {
        const roundTrip = SAMPLES.get(file.replace(".schema.json", ""));
        expect(roundTrip, file).toBeDefined();
        const [written, read] = roundTrip?.() ?? ["", "missing"];
        expect(written, file).toBe(read);
        count += 1;
      }
    }
    expect(count).toBe(SAMPLES.size);
  });

  test("con_1_18_con_1_26_a_tagged_choice_reads_each_form_and_writes_it_again", () => {
    const error =
      '{"contract":"ceyx.error","contract_version":"1.0.0","code":"CYX_INTERNAL","class":"internal","source":"ceyx","message":"m","request_id":"01938f2a-5b6c-7d8e-9f01-23456789abcd"}';
    for (const rest of [
      '"item":{"link":"a","enabled":true}',
      `"item":{"title":"t","error":${error}}`,
    ]) {
      const [written, read] = sampleRoundTrip(
        rest,
        readSampleTaggedChoice,
        writeSampleTaggedChoice,
      );
      expect(written, rest).toBe(read);
    }
  });

  test("con_1_18_a_map_is_written_with_its_names_in_canonical_order", () => {
    const [written] = sampleRoundTrip(
      '"counts":{"gamma":1,"alpha":2}',
      readSampleMaps,
      writeSampleMaps,
    );
    expect(written).toBe('{"counts":{"alpha":2,"gamma":1}}');
    const [again] = sampleRoundTrip(written.slice(1, -1), readSampleMaps, writeSampleMaps);
    expect(again).toBe(written);
  });

  test("con_1_18_an_absent_optional_field_is_not_written", () => {
    const value: ErrorDocument = {
      contract: "ceyx.error",
      contract_version: "1.0.0",
      code: "CYX_INTERNAL",
      class: "internal",
      source: "ceyx",
      message: "m",
      request_id: "01938f2a-5b6c-7d8e-9f01-23456789abcd",
    };
    const written = writeContract({ contract: "ceyx.error", value });
    const names =
      written.kind === "object" ? written.properties.map((property) => property.name) : [];
    expect(names).toContain("message");
    expect(names).not.toContain("retried");
    expect(names).not.toContain("upstream");
  });

  test("con_1_27_a_value_of_accipiter_is_written_with_its_form", () => {
    const cases: [string, string][] = [
      ["null", "null"],
      ["1.0e2", "100"],
      ["-0", "0"],
      ['"text"', '"text"'],
    ];
    for (const [read, expected] of cases) {
      const [written] = sampleRoundTrip(
        `"member":${read},"rows":[[${read}]]`,
        readSampleBrowserValues,
        writeSampleBrowserValues,
        SAMPLE_BROWSER_VALUES_MARKS,
      );
      expect(written, read).toBe(`{"member":${expected},"rows":[[${expected}]]}`);
    }
  });

  test("con_1_5_a_typed_value_built_by_hand_gives_the_canonical_bytes_of_its_example", async () => {
    const files = await fileSystem();
    const bytes = new Uint8Array(
      files.readFileSync(inRepository("contracts/examples/ceyx.error/internal.json")),
    );
    const example = accepted(bytes, "ceyx.error");
    const value: ErrorDocument = {
      contract: "ceyx.error",
      contract_version: "1.0.0",
      code: "CYX_INTERNAL",
      class: "internal",
      source: "ceyx",
      message: "Something failed.",
      request_id: "01938f2a-5b6c-7d8e-9f01-23456789abcd",
    };
    expect(canonicalBytes(writeContract({ contract: "ceyx.error", value }))).toEqual(
      canonicalBytes(example.tree),
    );
  });
});

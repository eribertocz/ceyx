import { describe, expect, test } from "vitest";

import { readSampleCodes } from "../../generated/contracts/samples/codes";
import { readSampleKeywords } from "../../generated/contracts/samples/keywords";
import { readSampleMaps } from "../../generated/contracts/samples/maps";
import { readSampleMinimums } from "../../generated/contracts/samples/minimums";
import { readSampleTaggedChoice } from "../../generated/contracts/samples/tagged_choice";
import {
  type ContractName,
  type Finding,
  type ReadDocument,
  documentLimits,
  parseContractVersion,
  readContract,
  readDocument,
} from "../../src/contracts/index";
import { textOf } from "./node";

/** Reads `text` as `contract` with strict reading only, which must accept it. */
function readEnvelope(text: string, contract: ContractName): ReadDocument {
  const version = parseContractVersion("1.0.0");
  const limits = documentLimits(5_000_000, 32);
  if (version === undefined || limits === undefined) {
    throw new Error("invalid test setup");
  }
  const read = readDocument(
    new TextEncoder().encode(text),
    contract,
    [version],
    limits,
    () => true,
  );
  if (!read.ok) {
    throw new Error(`refused: ${read.findings.items.map((finding) => finding.code).join(", ")}`);
  }
  return read.document;
}

/** The findings of `text` read as `contract` with its generated reader. */
function findingsOf(text: string, contract: ContractName): readonly Finding[] {
  const typed = readContract(readEnvelope(text, contract));
  if (typed === undefined) {
    throw new Error(`no reader for ${contract}`);
  }
  return typed.ok ? [] : typed.findings.items;
}

/** The code and place text of each finding. */
function codesAndPlaces(findings: readonly Finding[]): [string, string][] {
  return findings.map((finding) => [finding.code, finding.place.text]);
}

/** The example `name` of `contract`, as an object to change. */
async function example(contract: string, name: string): Promise<Record<string, unknown>> {
  const value: unknown = JSON.parse(await textOf(`contracts/examples/${contract}/${name}`));
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("the example is not an object");
  }
  return { ...value };
}

/** A sample reader: a tree and the positions of its places. */
type SampleReader = (
  tree: ReadDocument["tree"],
  positionOf: (
    place: Parameters<ReadDocument["positionOf"]>[0],
  ) => ReturnType<ReadDocument["positionOf"]>,
) =>
  | { readonly ok: true }
  | { readonly ok: false; readonly findings: { readonly items: readonly Finding[] } };

/** The findings of `{<rest>}`, with the envelope of `ceyx.error`, read by the sample reader `reader`. */
function sampleFindings(reader: SampleReader, rest: string): readonly Finding[] {
  const tail = rest === "" ? "" : `,${rest}`;
  const document = readEnvelope(
    `{"contract":"ceyx.error","contract_version":"1.0.0"${tail}}`,
    "ceyx.error",
  );
  const read = reader(document.tree, (place) => document.positionOf(place));
  return read.ok ? [] : read.findings.items;
}

describe("the checker of the schema part", () => {
  test("con_1_13_con_1_26_a_message_over_its_length_is_the_limit_of_its_field", async () => {
    const document = await example("ceyx.error", "internal.json");
    const findings = findingsOf(
      JSON.stringify({ ...document, message: "m".repeat(10_001) }),
      "ceyx.error",
    );
    expect(findings).toHaveLength(1);
    expect(codesAndPlaces(findings)).toEqual([["CYX_CON_LIMIT", "/message"]]);
    expect(findings[0]?.limit).toEqual({ name: "message_length", value: 10_000 });
    expect(findings[0]?.accepted).toEqual([{ kind: "integer", value: 10_000 }]);
  });

  test("con_1_13_an_item_of_a_list_over_its_length_is_the_limit_of_the_list", async () => {
    const document = await example("ceyx.error", "internal.json");
    const findings = findingsOf(
      JSON.stringify({ ...document, accepted: ["a".repeat(10_001)] }),
      "ceyx.error",
    );
    expect(codesAndPlaces(findings)).toEqual([["CYX_CON_LIMIT", "/accepted/0"]]);
    expect(findings[0]?.limit?.name).toBe("accepted_length");
  });

  test("con_1_26_a_value_of_the_wrong_type_is_one_finding", async () => {
    const document = await example("ceyx.error", "internal.json");
    const findings = findingsOf(
      JSON.stringify({ ...document, retry_after_seconds: "5" }),
      "ceyx.error",
    );
    expect(codesAndPlaces(findings)).toEqual([["CYX_CON_VALUE_INVALID", "/retry_after_seconds"]]);
  });

  test("con_1_26_a_void_step_with_a_body_and_no_settles", async () => {
    const { settles: _settles, ...step } = await example("ceyx.step", "void_of_a_claim.json");
    const body = { contract: "ceyx.person", contract_version: "1.0.0" };
    expect(codesAndPlaces(findingsOf(JSON.stringify({ ...step, body }), "ceyx.step"))).toEqual([
      ["CYX_CON_VALUE_INVALID", "/body"],
      ["CYX_CON_FIELD_MISSING", "/settles"],
    ]);
  });

  test("con_1_26_a_kind_outside_the_list_gives_the_accepted_values_in_order", async () => {
    const step = await example("ceyx.step", "void_of_a_claim.json");
    const findings = findingsOf(JSON.stringify({ ...step, kind: "other" }), "ceyx.step");
    const kind = findings.find((finding) => finding.place.text === "/kind");
    expect(kind?.code).toBe("CYX_CON_VALUE_INVALID");
    expect(kind?.accepted).toEqual(
      ["state", "change", "void"].map((value) => ({ kind: "text", value })),
    );
  });

  test("con_1_26_x_ceyx_code_gives_its_code_and_a_max_items_without_limit", () => {
    const rest =
      '"kind":"pie","places":{"main":"a","side":"b"},"slots":["a","b","c"],"hidden":true';
    const findings = sampleFindings(readSampleCodes, rest);
    expect(codesAndPlaces(findings)).toEqual([
      ["CYX_CON_TYPE_UNKNOWN", "/kind"],
      ["CYX_CON_PLACE_UNKNOWN", "/places/side"],
      ["CYX_CON_PLACE_UNKNOWN", "/slots"],
      ["CYX_CON_VALUE_INVALID", "/hidden"],
    ]);
    expect(findings[2]?.limit).toBeUndefined();
    expect(findings[2]?.accepted).toEqual([{ kind: "integer", value: 2 }]);
    expect(findings[3]?.accepted).toEqual([{ kind: "boolean", value: false }]);
  });

  test("con_1_26_a_schema_that_names_itself_checks_the_nested_document", () => {
    const findings = sampleFindings(
      readSampleCodes,
      '"nested":{"kind":"chart","nested":{"other":1}}',
    );
    expect(codesAndPlaces(findings)).toEqual([["CYX_CON_UNKNOWN_FIELD", "/nested/nested/other"]]);
  });

  test("con_1_26_fields_named_after_keywords_are_read", () => {
    const document = readEnvelope(
      '{"contract":"ceyx.error","contract_version":"1.0.0","do":"a","yield":2,"type":true}',
      "ceyx.error",
    );
    const read = readSampleKeywords(document.tree, (place) => document.positionOf(place));
    if (!read.ok) {
      throw new Error("refused");
    }
    expect([read.value.do, read.value.yield, read.value.type]).toEqual(["a", 2, true]);
  });

  test("con_1_26_minimums_of_lists_and_properties", () => {
    expect(
      codesAndPlaces(sampleFindings(readSampleMinimums, '"list":[],"pair":{"a":1,"b":2}')),
    ).toEqual([
      ["CYX_CON_VALUE_INVALID", "/list"],
      ["CYX_CON_VALUE_INVALID", "/pair"],
    ]);
  });

  test("con_1_13_con_1_26_maps_check_names_then_entries", () => {
    const rest =
      '"counts":{"ab":10,"Bad Name":{"x":1}},"labels":{"alpha":"abcd"},"parts":{"one":{}}';
    const findings = sampleFindings(readSampleMaps, rest);
    expect(codesAndPlaces(findings)).toEqual([
      ["CYX_CON_VALUE_INVALID", "/counts/ab"],
      ["CYX_CON_VALUE_INVALID", "/counts/Bad Name"],
      ["CYX_CON_LIMIT", "/labels/alpha"],
      ["CYX_CON_FIELD_MISSING", "/parts/one/shown"],
    ]);
    expect(findings[2]?.limit).toEqual({ name: "labels_length", value: 3 });
  });

  test("con_1_26_a_map_is_read_with_its_names_sorted", () => {
    const document = readEnvelope(
      '{"contract":"ceyx.error","contract_version":"1.0.0","counts":{"zz":1,"ab":2}}',
      "ceyx.error",
    );
    const read = readSampleMaps(document.tree, (place) => document.positionOf(place));
    if (!read.ok) {
      throw new Error("refused");
    }
    expect([...(read.value.counts ?? new Map<string, number>()).entries()]).toEqual([
      ["ab", 2],
      ["zz", 1],
    ]);
  });

  test("con_1_26_a_tagged_choice_gives_the_findings_of_the_form_chosen", () => {
    expect(
      codesAndPlaces(
        sampleFindings(readSampleTaggedChoice, '"item":{"link":"abcdefghijk","enabled":false}'),
      ),
    ).toEqual([
      ["CYX_CON_LIMIT", "/item/link"],
      ["CYX_CON_VALUE_INVALID", "/item/enabled"],
    ]);
    expect(codesAndPlaces(sampleFindings(readSampleTaggedChoice, '"item":{"other":1}'))).toEqual([
      ["CYX_CON_UNKNOWN_FIELD", "/item/other"],
      ["CYX_CON_FIELD_MISSING", "/item/title"],
    ]);
    expect(codesAndPlaces(sampleFindings(readSampleTaggedChoice, ""))).toEqual([
      ["CYX_CON_FIELD_MISSING", "/item"],
    ]);
  });

  test("con_1_26_a_tagged_choice_is_read_as_its_form", () => {
    const document = readEnvelope(
      '{"contract":"ceyx.error","contract_version":"1.0.0","item":{"title":"t"}}',
      "ceyx.error",
    );
    const read = readSampleTaggedChoice(document.tree, (place) => document.positionOf(place));
    if (!read.ok) {
      throw new Error("refused");
    }
    expect(read.value.item.kind).toBe("Body");
  });

  test("con_1_26_a_limit_that_is_not_an_identifier_is_an_invalid_identifier", async () => {
    const document = await example("ceyx.error", "limit_with_location.json");
    const findings = findingsOf(JSON.stringify({ ...document, limit: "9x" }), "ceyx.error");
    expect(codesAndPlaces(findings)).toEqual([["CYX_CON_ID_INVALID", "/limit"]]);
  });
});

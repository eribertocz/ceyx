import { describe, expect, test } from "vitest";

import {
  SAMPLE_BROWSER_VALUES_MARKS,
  readSampleBrowserValues,
} from "../../generated/contracts/samples/browser_values";
import {
  type Finding,
  canonicalBytes,
  documentLimits,
  parseContractVersion,
} from "../../src/contracts/index";
import { type ReadDocument, readMarked } from "../../src/contracts/document/read";

/** Whether `text` is in NFC, for the tests: no combining acute accent. */
function isNfc(text: string): boolean {
  return !text.includes("́");
}

/** The outcome of reading: the document, or the findings of strict reading without a schema. */
type Outcome =
  | { readonly ok: true; readonly document: ReadDocument }
  | { readonly ok: false; readonly findings: readonly Finding[] };

/** Reads `{<rest>}`, with the envelope of `ceyx.error`, with the places the test schema marks. */
function readValues(rest: string, depth = 100): Outcome {
  const version = parseContractVersion("1.0.0");
  const limits = documentLimits(1_048_576, depth);
  if (version === undefined || limits === undefined) {
    throw new Error("invalid test setup");
  }
  const body = `{"contract":"ceyx.error","contract_version":"1.0.0",${rest}}`;
  const read = readMarked(
    new TextEncoder().encode(body),
    "ceyx.error",
    [version],
    limits,
    isNfc,
    SAMPLE_BROWSER_VALUES_MARKS,
  );
  return read.ok ? read : { ok: false, findings: read.findings.items };
}

/** The document `{<rest>}`, which the test knows to be accepted by strict reading. */
function accepted(rest: string): ReadDocument {
  const outcome = readValues(rest);
  if (!outcome.ok) {
    throw new Error(`the document was refused: ${rest}`);
  }
  return outcome.document;
}

/** The findings of `{<rest>}`: of strict reading without a schema, or else of the schema part. */
function findingsOf(rest: string): [string, string][] {
  const outcome = readValues(rest);
  const findings = outcome.ok ? checked(outcome.document) : outcome.findings;
  return findings.map((finding) => [finding.code, finding.place.text]);
}

/** The findings of the schema part on `document`. */
function checked(document: ReadDocument): readonly Finding[] {
  const read = readSampleBrowserValues(document.tree, (place) => document.positionOf(place));
  return read.ok ? [] : read.findings.items;
}

/** `{<rest>}` read, checked with the test schema and written again in canonical form. */
function written(rest: string): string {
  const document = accepted(rest);
  expect(checked(document)).toEqual([]);
  return new TextDecoder().decode(canonicalBytes(document.tree));
}

describe("the values of Accipiter", () => {
  test("con_1_27_null_numbers_texts_and_objects_are_read_and_written_as_values", () => {
    const rest = '"rows":[[null,12.5,1e-7,"NaN",{"months":1,"days":0,"nanoseconds":"0"}]]';
    const expected = '{"rows":[[null,12.5,1e-7,"NaN",{"days":0,"months":1,"nanoseconds":"0"}]]}';
    expect(written(rest)).toBe(
      `{"contract":"ceyx.error","contract_version":"1.0.0",${expected.slice(1)}`,
    );
  });

  test("con_1_27_the_test_case_39_numbers_are_written_in_the_form_of_rfc_8785", () => {
    const cases = [
      ["1e21", "1e+21"],
      ["0.000001", "0.000001"],
      ["1E-7", "1e-7"],
      ["-0", "0"],
      ["100.0", "100"],
      ["0", "0"],
      ["1.5e-10", "1.5e-10"],
      ["-1.25e20", "-125000000000000000000"],
      ["-123456789012345680000", "-123456789012345680000"],
      ["1.7976931348623157e308", "1.7976931348623157e+308"],
      ["5e-324", "5e-324"],
      ["0.1", "0.1"],
      ["9007199254740993", "9007199254740992"],
      ["Infinity", undefined],
    ] as const;
    for (const [read, expected] of cases) {
      if (expected === undefined) {
        expect(findingsOf(`"member":${read}`)).toEqual([["CYX_CON_NOT_JSON", ""]]);
        continue;
      }
      const text = written(`"member":${read}`);
      expect(text, read).toBe(
        `{"contract":"ceyx.error","contract_version":"1.0.0","member":${expected}}`,
      );
    }
  });

  test("con_1_27_a_value_is_kept_with_its_form", () => {
    const document = accepted('"member":[null,true,"a",2.5,{"b":1}]');
    const read = readSampleBrowserValues(document.tree, (place) => document.positionOf(place));
    if (!read.ok) {
      throw new Error("the document was refused");
    }
    expect(read.value.member).toEqual({
      kind: "list",
      items: [
        { kind: "null" },
        { kind: "boolean", value: true },
        { kind: "text", value: "a" },
        { kind: "number", value: 2.5 },
        { kind: "object", properties: [{ name: "b", value: { kind: "number", value: 1 } }] },
      ],
    });
  });

  test("con_1_5_con_1_27_an_object_value_is_written_with_its_names_in_canonical_order", () => {
    const text = written('"member":{"b":null,"a":[1.5,true]}');
    expect(text).toBe(
      '{"contract":"ceyx.error","contract_version":"1.0.0","member":{"a":[1.5,true],"b":null}}',
    );
  });

  test("con_1_27_null_and_numbers_outside_the_values_are_refused_as_before", () => {
    expect(findingsOf('"count":null')).toEqual([["CYX_CON_VALUE_INVALID", "/count"]]);
    expect(findingsOf('"count":1.5')).toEqual([["CYX_CON_NUMBER_INVALID", "/count"]]);
    expect(findingsOf('"rows":[[1]],"other":null')).toEqual([["CYX_CON_VALUE_INVALID", "/other"]]);
    expect(findingsOf('"rows":null')).toEqual([["CYX_CON_VALUE_INVALID", "/rows"]]);
  });

  test("con_1_27_a_text_of_a_value_is_in_nfc", () => {
    expect(findingsOf('"member":"é"')).toEqual([["CYX_CON_TEXT_NOT_NORMALIZED", "/member"]]);
  });

  test("con_1_27_a_value_deeper_than_the_limit_gives_the_depth_finding", () => {
    const outcome = readValues('"member":[[[1]]]', 3);
    if (outcome.ok) {
      throw new Error("the document was accepted");
    }
    expect(outcome.findings.map((finding) => [finding.code, finding.place.text])).toEqual([
      ["CYX_CON_LIMIT", "/member/0/0"],
    ]);
    expect(outcome.findings[0]?.limit?.name).toBe("depth");
  });
});

describe("lengths in code points", () => {
  test("con_1_13_a_text_over_its_max_length_in_code_points_is_the_limit_of_its_field", () => {
    const document = accepted('"short":"ab\u{1F600}d"');
    const read = readSampleBrowserValues(document.tree, (place) => document.positionOf(place));
    if (read.ok) {
      throw new Error("the document was accepted");
    }
    const [finding] = read.findings.items;
    expect(read.findings.items).toHaveLength(1);
    expect(finding?.code).toBe("CYX_CON_LIMIT");
    expect(finding?.place.text).toBe("/short");
    expect(finding?.limit).toEqual({ name: "short_length", value: 3 });
    expect(finding?.accepted).toEqual([{ kind: "integer", value: 3 }]);
  });

  test("con_1_13_a_text_at_its_max_length_in_code_points_is_accepted", () => {
    expect("ab\u{1F600}".length).toBe(4);
    expect(findingsOf('"short":"ab\u{1F600}"')).toEqual([]);
  });
});

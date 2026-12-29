import { describe, expect, test } from "vitest";

import {
  documentLimits,
  parseContractVersion,
  readContract,
  readDocument,
} from "../../src/contracts/index";
import { HEAD, VERIFIED, whatChanged } from "./frames/support";

/** The places refused in the answer `body`, a JSON text, each with `CYX_CON_VALUE_INVALID`. */
function refused(body: string): string[] {
  const version = parseContractVersion("1.0.0");
  const limits = documentLimits(1_048_576, 32);
  if (version === undefined || limits === undefined) {
    throw new Error("invalid test setup");
  }
  const bytes = new TextEncoder().encode(body);
  const read = readDocument(bytes, "ceyx.panel_result", [version], limits, () => true);
  const reading = read.ok ? readContract(read.document) : read;
  if (reading === undefined || reading.ok) {
    return [];
  }
  return reading.findings.items.map(({ code, place }) => {
    expect(code).toBe("CYX_CON_VALUE_INVALID");
    return place.text;
  });
}

/** A column of the type `form`, its parameters included. */
function column(form: object, nullable = false): object {
  return { name: "c", item: { place: "x", position: 0 }, label: "C", ...form, nullable };
}

/** The answer of `columns` and `more`, whose rows are the JSON text `rows`. */
function answer(columns: object[], rows: string, more: object = {}): string {
  const { verdict: _verdict, ...receipts } = VERIFIED;
  const body = JSON.stringify({ ...HEAD, ...receipts, ...more, columns });
  return `${body.slice(0, -1)},"rows":${rows}}`;
}

/** The types of the columns, each with values of it and values that are not, as JSON texts. */
const TYPES: [string, object, string[], string[]][] = [
  [
    "test_case_40_integer",
    { type: "integer", bits: 64, signed: true },
    ["12", "-0", "9007199254740991", '"9007199254740993"', '"-9007199254740993"'],
    [
      "12.5",
      '"12"',
      '"0012345678901234567"',
      '"9007199254740991"',
      "9007199254740992",
      '"9007199254740993.0"',
      "true",
    ],
  ],
  [
    "test_case_41_decimal",
    { type: "decimal", precision: 5, scale: 2 },
    ['"123.45"', '"-0.50"', '"0.00"'],
    ['"123.4"', '"1234.56"', '"0123.45"', "12.5", '"+1.00"'],
  ],
  [
    "test_case_41_decimal_without_a_scale",
    { type: "decimal", precision: 2, scale: 0 },
    ['"12"', '"0"'],
    ['"123"', '"1.0"', '"1."'],
  ],
  [
    "test_case_41_decimal_under_one",
    { type: "decimal", precision: 2, scale: 2 },
    ['"0.50"'],
    ['"1.50"'],
  ],
  [
    "test_case_42_timestamp",
    { type: "timestamp", precision: "ms", with_time_zone: true },
    ['"2026-06-30T16:00:00.123Z"', '"2028-02-29T00:00:00.000Z"'],
    [
      '"2026-06-30T16:00:00Z"',
      '"2026-02-30T16:00:00.123Z"',
      '"2026-06-30T16:00:00.123"',
      '"2026-06-30T24:00:00.123Z"',
      "1",
    ],
  ],
  [
    "test_case_42_timestamp_without_time_zone",
    { type: "timestamp", precision: "s", with_time_zone: false },
    ['"2026-06-30T16:00:00"'],
    ['"2026-06-30T16:00:00Z"', '"2026-06-30"', '"é"'],
  ],
  ["boolean", { type: "boolean" }, ["true", "false"], ["1", '"true"']],
  [
    "float",
    { type: "float", bits: 64 },
    ["1e21", "12", '"Infinity"', '"-Infinity"', '"NaN"'],
    ['"inf"', "true"],
  ],
  [
    "binary",
    { type: "binary" },
    ['""', '"AAE="', '"+/8="', '"AAAA"', '"AA=="'],
    ['"AAE"', '"A==="', '"A-E="', '"AA=A"'],
  ],
  [
    "uuid",
    { type: "uuid" },
    ['"0193a1b2-7c3d-4e4f-8a5b-6c7d8e9f0a1b"'],
    ['"0193A1B2-7c3d-4e4f-8a5b-6c7d8e9f0a1b"', '"0193a1b27c3d4e4f8a5b6c7d8e9f0a1b"'],
  ],
  [
    "date",
    { type: "date" },
    ['"2000-02-29"', '"2026-04-30"'],
    ['"1900-02-29"', '"2026-04-31"', '"2026-4-1"'],
  ],
  [
    "time",
    { type: "time" },
    ['"23:59:59.000001"'],
    ['"24:00:00.000000"', '"23:59:59"', '"23:59:60.000000"'],
  ],
  [
    "interval",
    { type: "interval" },
    [
      '{"nanoseconds":"-15","days":-2,"months":0}',
      '{"months":0,"days":0,"nanoseconds":"9223372036854775807"}',
      '{"months":0,"days":0,"nanoseconds":"-9223372036854775808"}',
    ],
    [
      '{"months":1,"days":0}',
      '{"months":1,"days":0.5,"nanoseconds":"0"}',
      '{"months":1,"days":0,"nanoseconds":0}',
      '{"months":1,"days":0,"nanoseconds":"-"}',
      '{"months":1,"days":0,"nanoseconds":""}',
      '{"months":1,"days":0,"nanoseconds":"-0"}',
      '{"months":1,"days":0,"nanoseconds":"+1"}',
      '{"months":1,"days":0,"nanoseconds":"01"}',
      '{"months":1,"days":0,"nanoseconds":"9223372036854775808"}',
      '{"months":1,"days":0,"nanoseconds":"-9223372036854775809"}',
      '{"months":1,"days":0,"nanoseconds":"0","years":0}',
      '{"months":1,"days":0,"hours":"0"}',
      '{"months":1,"days":0,"nanoseconds":null}',
      "[]",
    ],
  ],
];

describe("the values of an answer against its columns", () => {
  test.each(TYPES)("con_1_27_%s", (_name, form, accepted, others) => {
    for (const value of accepted) {
      expect(refused(answer([column(form)], `[[${value}]]`)), value).toEqual([]);
    }
    for (const value of others) {
      expect(refused(answer([column(form)], `[[${value}]]`)), value).toEqual(["/rows/0/0"]);
    }
  });

  test("con_1_27_test_cases_35_and_36_a_null_a_value_and_a_row_that_are_not_of_the_columns", () => {
    const float = { type: "float", bits: 64 };
    const columns = [column({ type: "text" }, true), column(float), column(float, true)];
    expect(refused(answer(columns, '[[null,12.5,1e-7],["a","NaN",null]]'))).toEqual([]);
    const rows = '[["a",null,1],["a",1,"12.50"],["a",1],["a",1,2]]';
    expect(refused(answer(columns, rows))).toEqual(["/rows/0/1", "/rows/1/2", "/rows/2"]);
  });

  test("con_1_27_test_case_43_the_elements_of_a_list", () => {
    const texts = [column({ type: "list", element: { type: "text" } })];
    expect(refused(answer(texts, '[[["a",null]]]'))).toEqual([]);
    expect(refused(answer(texts, '[[["a",1]]]'))).toEqual(["/rows/0/0/1"]);
    expect(refused(answer(texts, '[["a"]]'))).toEqual(["/rows/0/0"]);
    const dates = { type: "list", element: { type: "list", element: { type: "date" } } };
    const rows = '[[[null,["2026-01-01","x",2]]]]';
    expect(refused(answer([column(dates)], rows))).toEqual(["/rows/0/0/1/1", "/rows/0/0/1/2"]);
  });

  test("con_1_27_test_case_44_the_members_have_one_column", () => {
    const { panel: _panel, ...head } = HEAD;
    const { verdict: _verdict, ...receipts } = VERIFIED;
    const ofMembers = (columns: object[]): string[] =>
      refused(
        `${JSON.stringify({
          ...head,
          ...receipts,
          filter: "region",
          part: "members",
          columns,
          rows: [],
          more: { remain: false },
        }).slice(0, -1)},"members":[{"value":"North","label":"N"},{"value":null,"label":"-"}]}`,
      );
    expect(ofMembers([column({ type: "text" }, true)])).toEqual([]);
    expect(ofMembers([column({ type: "text" }), column({ type: "text" })])).toEqual(["/members"]);
    expect(ofMembers([])).toEqual(["/members"]);
    expect(ofMembers([column({ type: "date" })])).toEqual(["/members/0/value", "/members/1/value"]);
  });

  test("con_1_27_test_case_44_the_rows_of_then_have_the_columns_of_the_answer", () => {
    const { confidence, notices, receipts } = VERIFIED;
    const paired = { status: "paired", publication: "m1", pairs: [], confidence, notices };
    const ofThen = (rows: unknown): string[] =>
      refused(answer([column({ type: "text" })], "[]", whatChanged({ ...paired, receipts, rows })));
    expect(ofThen([["North"]])).toEqual([]);
    expect(ofThen([["North", 1], [1]])).toEqual(["/then/rows/0", "/then/rows/1/0"]);
  });
});

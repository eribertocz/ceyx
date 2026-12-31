import { expect, test } from "vitest";

import {
  documentLimits,
  parseContractVersion,
  readContract,
  readDocument,
} from "../../src/contracts/index";
import { HEAD, VERIFIED, whatChanged } from "./frames/support";

/** The findings of the answer of one column whose fields end with `rest`, as [code, place]. */
function findingsOf(rest: object): [string, string][] {
  const version = parseContractVersion("1.0.0");
  const limits = documentLimits(1_048_576, 32);
  if (version === undefined || limits === undefined) {
    throw new Error("invalid test setup");
  }
  const { verdict: _verdict, ...receipts } = VERIFIED;
  const bytes = new TextEncoder().encode(JSON.stringify({ ...HEAD, ...receipts, ...rest }));
  const read = readDocument(bytes, "ceyx.panel_result", [version], limits, () => true);
  const reading = read.ok ? readContract(read.document) : read;
  return reading === undefined || reading.ok
    ? []
    : reading.findings.items.map(({ code, place }) => [code, place.text]);
}

/** What changed since an instant, whose rows are `rows`. */
function then(rows: unknown): object {
  const { confidence, notices, receipts } = VERIFIED;
  const paired = { status: "paired", publication: "m1", pairs: [] };
  return whatChanged({ ...paired, confidence, notices, receipts, rows });
}

test("con_10_15_each_row_has_one_cell_for_each_column", () => {
  expect(findingsOf({ rows: [] })).toEqual([]);
  expect(findingsOf({ rows: [["North"], ["South"]] })).toEqual([]);
  expect(findingsOf({ rows: [["North"], [], ["South", "1"]] })).toEqual([
    ["CYX_CON_VALUE_INVALID", "/rows/1"],
    ["CYX_CON_VALUE_INVALID", "/rows/2"],
  ]);
});

test("con_10_12_con_10_15_each_row_of_then_has_one_cell_for_each_column", () => {
  expect(findingsOf({ rows: [["North"]], ...then([["North"]]) })).toEqual([]);
  expect(findingsOf({ rows: [["North"]], ...then([["North"], ["South", "1"]]) })).toEqual([
    ["CYX_CON_VALUE_INVALID", "/then/rows/1"],
  ]);
});

test("con_10_19_each_row_of_a_part_has_one_cell_for_each_column_of_that_part", () => {
  const [region] = HEAD.columns;
  const parts = (...ofParts: (string | number)[][][]) => ({
    rows: [["North"]],
    parts: ofParts.map((rows) => ({
      role: "trend",
      receipt: 0,
      columns: [region, { ...region, name: "region_1" }],
      rows,
    })),
  });
  expect(findingsOf(parts([["North", "1"]], []))).toEqual([]);
  expect(findingsOf(parts([["North", "1"]], [["North", "1"], ["South"]]))).toEqual([
    ["CYX_CON_VALUE_INVALID", "/parts/1/rows/1"],
  ]);
  expect(findingsOf(parts([], [["North", 1]]))).toEqual([
    ["CYX_CON_VALUE_INVALID", "/parts/1/rows/0/1"],
  ]);
});

test("con_10_15_each_calculated_column_has_one_value_for_each_row", () => {
  const column = { name: "rank", kind: "rank", of: ["region"], label: "Rank" };
  const calculated = (count: number) => ({
    calculated: [{ ...column, values: Array.from({ length: count }, () => ({ value: "1" })) }],
  });
  const rows = [["North"], ["South"]];
  expect(findingsOf({ rows, ...calculated(2) })).toEqual([]);
  for (const count of [0, 1, 3]) {
    expect(findingsOf({ rows, ...calculated(count) })).toEqual([
      ["CYX_CON_VALUE_INVALID", "/calculated/0/values"],
    ]);
  }
});

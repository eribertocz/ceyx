import { describe, expect, test } from "vitest";

import {
  cellFindings,
  column,
  findingsOf,
  invalidAt,
  membersDocument,
  readPanelResultText,
  thenWith,
  valuesDocument,
} from "./panel-results";

describe("the values of Accipiter checked against their columns", () => {
  test("con_1_27_test_case_35_null_in_a_nullable_column_floats_and_an_interval_are_accepted_and_written_again", () => {
    const columns = [
      column(0, "integer", true, '"bits":64,"signed":true'),
      column(1, "float", false, '"bits":64'),
      column(2, "float", false, '"bits":64'),
      column(3, "float", false, '"bits":64'),
      column(4, "interval", false),
    ];
    const outcome = readPanelResultText(
      valuesDocument(columns, '[[null,12.5,1e-7,"NaN",{"months":1,"days":0,"nanoseconds":"0"}]]'),
    );
    expect(outcome.ok).toBe(true);
    if (outcome.ok) {
      expect(outcome.written).toContain('"rows":[[null,12.5,1e-7,"NaN",{"days":0,"months":1,"nanoseconds":"0"}]]');
    }
  });

  test("con_1_27_test_case_36_null_not_nullable_a_text_in_a_float_column_and_a_short_row", () => {
    const columns = [
      column(0, "integer", false, '"bits":64,"signed":true'),
      column(1, "float", true, '"bits":64'),
      column(2, "text", true),
      column(3, "text", true),
    ];
    const rows = '[[null,1.5,"a","b"],[1,"12.50","a","b"],[1,1.5,"a"]]';
    expect(findingsOf(valuesDocument(columns, rows))).toEqual(invalidAt("/rows/0/0", "/rows/1/1", "/rows/2"));
  });

  test("con_1_27_test_case_40_integer_column", () => {
    const integer = column(0, "integer", false, '"bits":64,"signed":true');
    const values = ["12", '"9007199254740993"', '"-9007199254740993"', "12.5", '"12"', '"0012345678901234567"'];
    expect(cellFindings(integer, values)).toEqual(invalidAt("/rows/3/0", "/rows/4/0", "/rows/5/0"));
  });

  test("con_1_27_test_case_41_decimal_column_of_precision_5_and_scale_2", () => {
    const decimal = column(0, "decimal", false, '"precision":5,"scale":2');
    const values = ['"123.45"', '"-0.50"', '"123.4"', '"1234.56"', '"0123.45"', "12.5"];
    expect(cellFindings(decimal, values)).toEqual(invalidAt("/rows/2/0", "/rows/3/0", "/rows/4/0", "/rows/5/0"));
  });

  test("con_1_27_test_case_42_timestamp_column_of_precision_ms_with_time_zone", () => {
    const timestamp = column(0, "timestamp", false, '"precision":"ms","with_time_zone":true');
    const values = [
      '"2026-06-30T16:00:00.123Z"',
      '"2026-06-30T16:00:00Z"',
      '"2026-02-30T16:00:00.123Z"',
      '"2026-06-30T16:00:00.123"',
    ];
    expect(cellFindings(timestamp, values)).toEqual(invalidAt("/rows/1/0", "/rows/2/0", "/rows/3/0"));
  });

  test("con_1_27_test_case_43_list_of_text", () => {
    const list = column(0, "list", false, '"element":{"type":"text"}');
    expect(cellFindings(list, ['["a",null]', '["a",1]'])).toEqual(invalidAt("/rows/1/0/1"));
  });

  test("con_1_27_test_case_44_members_with_two_columns_and_a_short_row_of_then", () => {
    const two = [column(0, "text", true), column(1, "text", true)];
    expect(findingsOf(membersDocument(two, '[{"value":1,"label":"North"}]'))).toEqual(invalidAt("/members"));
    const four = [column(0, "text", true), column(1, "text", true), column(2, "text", true), column(3, "text", true)];
    const document = valuesDocument(four, '[["a","b","c","d"]]', thenWith('[["a","b","c"]]'));
    expect(findingsOf(document)).toEqual(invalidAt("/then/rows/0"));
  });

  test("con_1_27_members_with_no_column_and_each_member_against_the_only_column", () => {
    expect(findingsOf(membersDocument([], '[{"value":"North","label":"North"}]'))).toEqual(invalidAt("/members"));
    const members = '[{"value":"North","label":"North"},{"value":null,"label":"No region"},{"value":1,"label":"One"}]';
    expect(findingsOf(membersDocument([column(0, "text", true)], members))).toEqual(invalidAt("/members/2/value"));
    expect(findingsOf(membersDocument([column(0, "text", false)], members))).toEqual(
      invalidAt("/members/1/value", "/members/2/value"),
    );
  });

  test("con_10_15_the_cells_of_then_rows_are_checked_against_columns", () => {
    const columns = [column(0, "boolean", false), column(1, "date", true)];
    const document = valuesDocument(columns, '[[true,"2026-10-01"]]', thenWith('[[false,"2026-10-01"],[null,"2026-13-01"]]'));
    expect(findingsOf(document)).toEqual(invalidAt("/then/rows/1/0", "/then/rows/1/1"));
  });

  test("con_1_19_101_invalid_cells_give_100_findings_in_the_order_of_their_places", () => {
    const rows = `[${Array.from({ length: 101 }, () => "[null]").join(",")}]`;
    const outcome = readPanelResultText(valuesDocument([column(0, "boolean", false)], rows));
    expect(outcome.ok).toBe(false);
    if (!outcome.ok) {
      expect(outcome.findings).toEqual(invalidAt(...Array.from({ length: 100 }, (_, row) => `/rows/${row}/0`)));
      expect(outcome.omitted).toBe(1);
    }
  });

  test("con_1_27_a_document_the_schema_refuses_gives_only_the_findings_of_the_schema", () => {
    const document = valuesDocument([column(0, "boolean", false)], "[[null]]", ',"foo":true');
    expect(findingsOf(document)).toEqual([["CYX_CON_UNKNOWN_FIELD", "/foo"]]);
  });
});

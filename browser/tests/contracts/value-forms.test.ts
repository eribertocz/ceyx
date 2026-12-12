import { describe, expect, test } from "vitest";

import { cellFindings, column, invalidAt } from "./panel-results";

/** The places of the rows from `first` to `last` in a document of one column. */
function rowsFrom(first: number, last: number): readonly string[] {
  return Array.from({ length: last - first + 1 }, (_, index) => `/rows/${first + index}/0`);
}

describe("the form of each type of Accipiter", () => {
  test("con_1_27_boolean", () => {
    expect(cellFindings(column(0, "boolean", false), ["true", "false", '"true"', "1"])).toEqual(invalidAt(...rowsFrom(2, 3)));
  });

  test("con_1_27_text", () => {
    expect(cellFindings(column(0, "text", false), ['"North"', '""', "1", "true"])).toEqual(invalidAt(...rowsFrom(2, 3)));
  });

  test("con_1_27_binary", () => {
    const values = ['"aGk="', '"aGVsbG8="', '""', '"aGk"', '"aG=k"', '"a*k="', '"aGk==="'];
    expect(cellFindings(column(0, "binary", false), values)).toEqual(invalidAt(...rowsFrom(3, 6)));
  });

  test("con_1_27_uuid", () => {
    const values = [
      '"0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0a1b"',
      '"0193a1b2-7c3d-4e4f-0a5b-6c7d8e9f0a1b"',
      '"0193A1B2-7C3D-7E4F-8A5B-6C7D8E9F0A1B"',
      '"0193a1b27c3d7e4f8a5b6c7d8e9f0a1b"',
      '"0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0a1"',
    ];
    expect(cellFindings(column(0, "uuid", false), values)).toEqual(invalidAt(...rowsFrom(2, 4)));
  });

  test("con_1_27_date", () => {
    const values = ['"2024-02-29"', '"2026-12-31"', '"2026-02-29"', '"1900-02-29"', '"2026-04-31"', '"2026-1-01"', "20261231"];
    expect(cellFindings(column(0, "date", false), values)).toEqual(invalidAt(...rowsFrom(2, 6)));
  });

  test("con_1_27_time", () => {
    const values = ['"16:00:00.123456"', '"23:59:59.000000"', '"24:00:00.000000"', '"16:60:00.000000"', '"16:00:00.123"', '"16:00:00"'];
    expect(cellFindings(column(0, "time", false), values)).toEqual(invalidAt(...rowsFrom(2, 5)));
  });

  test("con_1_27_timestamp_without_time_zone", () => {
    const values = ['"2026-06-30T16:00:00"', '"2026-06-30T16:00:00Z"', '"2026-06-30T16:00:00.000"', '"2026-06-31T16:00:00"'];
    const timestamp = column(0, "timestamp", false, '"precision":"s","with_time_zone":false');
    expect(cellFindings(timestamp, values)).toEqual(invalidAt(...rowsFrom(1, 3)));
  });

  test("con_1_27_timestamp_fraction_digits_follow_the_precision", () => {
    const values = ['"2026-06-30T16:00:00.123456Z"', '"2026-06-30T16:00:00.123Z"', '"2026-06-30T16:00:00.123456789Z"'];
    const microseconds = column(0, "timestamp", false, '"precision":"us","with_time_zone":true');
    expect(cellFindings(microseconds, values)).toEqual(invalidAt(...rowsFrom(1, 2)));
    const nanoseconds = column(0, "timestamp", false, '"precision":"ns","with_time_zone":true');
    expect(cellFindings(nanoseconds, values)).toEqual(invalidAt(...rowsFrom(0, 1)));
  });

  test("con_1_27_decimal_of_scale_0_has_no_point", () => {
    const values = ['"12"', '"-12"', '"0"', '"12.0"', '"012"', '"+12"', '"1e3"', '"123456"'];
    expect(cellFindings(column(0, "decimal", false, '"precision":5,"scale":0'), values)).toEqual(invalidAt(...rowsFrom(3, 7)));
  });

  test("con_1_27_integer_bounds_and_strings", () => {
    const values = [
      "9007199254740991",
      "-9007199254740991",
      '"10000000000000000000000"',
      '"9007199254740991"',
      '"-9007199254740991"',
      '"+9007199254740993"',
      '"-09007199254740993"',
      "1e300",
    ];
    expect(cellFindings(column(0, "integer", false, '"bits":128,"signed":true'), values)).toEqual(invalidAt(...rowsFrom(3, 7)));
  });

  test("con_1_27_float", () => {
    const values = ["12.5", "-0", "1e300", '"NaN"', '"Infinity"', '"-Infinity"', '"nan"', '"12.5"', "true"];
    expect(cellFindings(column(0, "float", false, '"bits":64'), values)).toEqual(invalidAt(...rowsFrom(6, 8)));
  });

  test("con_1_27_interval", () => {
    const values = [
      '{"months":1,"days":-2,"nanoseconds":"123"}',
      '{"months":1,"days":0}',
      '{"months":1,"days":0,"nanoseconds":"0","weeks":0}',
      '{"months":1.5,"days":0,"nanoseconds":"0"}',
      '{"months":1,"days":0,"nanoseconds":0}',
      '{"months":1,"days":0,"nanoseconds":"1.5"}',
      '{"months":"1","days":0,"nanoseconds":"0"}',
      '[1,0,"0"]',
    ];
    expect(cellFindings(column(0, "interval", false), values)).toEqual(invalidAt(...rowsFrom(1, 7)));
  });

  test("con_1_27_list_of_list_checks_the_element_that_fails", () => {
    const list = column(0, "list", true, '"element":{"type":"list","element":{"type":"integer","bits":32,"signed":true}}');
    const values = ["null", "[]", "[[1,null],null]", '[[1],[2,"x"]]', "[1]", '"[]"'];
    expect(cellFindings(list, values)).toEqual(invalidAt("/rows/3/0/1/1", "/rows/4/0/0", "/rows/5/0"));
  });
});

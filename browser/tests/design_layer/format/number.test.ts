// How a figure is written (DSG-4.4, DSG-4.5, DSG-4.6; design system test cases 15 to 18).
import { describe, expect, test } from "vitest";

import {
  Writing,
  decimalOf,
  plainNumber,
  shortFormOf,
  writeNumber,
  type NumberForm,
} from "../../../src/design_layer";
import { catalogOf, type Language } from "../../../src/texts";

/** What writes in `language` with the marks of `formats`. */
function writing(language: Language, formats: string): Writing {
  return new Writing(catalogOf(language), formats);
}

const SPANISH = writing("es", "es-ES");
const ENGLISH = writing("en", "en-US");

/** `text` written in `how`, its spaces as plain ones. */
function written(text: string, how: Writing, form: Partial<NumberForm> = {}): string {
  const value = decimalOf(text);
  return value === undefined
    ? "not a decimal"
    : writeNumber(value, how, { decimals: value.scale, ...form }).text.replaceAll(/\s/gu, " ");
}

describe("a figure as it is shown", () => {
  test("dsg_4_4_dsg_4_5_dsg_4_6_the_test_case_15_its_marks_are_those_of_formats", () => {
    expect(written("-1234.5", SPANISH)).toBe("\u22121.234,5");
    expect(written("-1234.5", ENGLISH)).toBe("\u22121,234.5");
  });

  test("dsg_4_5_the_test_case_16_grouping_is_always_on", () => {
    expect(written("1234", SPANISH)).toBe("1.234");
    expect(written("12345", SPANISH)).toBe("12.345");
  });

  test("dsg_4_5_the_test_case_17_a_short_form_has_the_words_of_the_language", () => {
    const short = { short: "billions", decimals: 1 } as const;
    expect(written("2500000000", SPANISH, short)).toBe("2,5 mil M");
    expect(written("2500000000", ENGLISH, short)).toBe("2.5 B");
    expect(written("2500000000", writing("es", "en-US"), short)).toBe("2.5 mil M");
    expect(written("18942", SPANISH, { short: "thousands", decimals: 1 })).toBe("18,9 mil");
    expect(written("4812360", SPANISH, { short: "millions", decimals: 2 })).toBe("4,81 M");
  });

  test("dsg_4_5_kpi_1_4_a_unit_stands_where_formats_puts_it", () => {
    expect(written("4812360.00", SPANISH, { unit: "USD" })).toBe("4.812.360,00 USD");
    expect(written("-4812360.00", ENGLISH, { unit: "USD" })).toBe("\u2212USD 4,812,360.00");
    expect(written("12.5", SPANISH, { unit: "%" })).toBe("12,5 %");
    expect(written("12.5", ENGLISH, { unit: "%" })).toBe("12.5%");
    expect(written("-0.4", ENGLISH, { unit: "%" })).toBe("\u22120.4%");
    expect(written("300", ENGLISH, { unit: "kWh" })).toBe("300 kWh");
    // Three capital letters that are no currency are a unit like any other.
    expect(written("300", ENGLISH, { unit: "QQQ" })).toBe("300 QQQ");
  });

  test("dsg_4_5_the_parts_of_a_figure_are_its_text_and_name_its_unit", () => {
    const value = decimalOf("-4812360.00");
    const shown = value && writeNumber(value, ENGLISH, { decimals: 0, unit: "USD" });
    expect(shown?.parts.map(({ text }) => text).join("")).toBe(shown?.text);
    expect(shown?.parts.filter(({ kind }) => kind === "unit").map(({ text }) => text)).toEqual([
      "USD",
    ]);
  });

  test("dsg_4_6_a_change_has_its_sign_and_no_change_has_none", () => {
    const signed = { isSigned: true, unit: "%", decimals: 1, isTrimmed: true } as const;
    expect(written("8.4", ENGLISH, signed)).toBe("+8.4%");
    expect(written("-1.94", ENGLISH, signed)).toBe("\u22121.9%");
    expect(written("0.00", ENGLISH, signed)).toBe("0%");
    expect(written("40.00000000", SPANISH, { unit: "%", decimals: 1, isTrimmed: true })).toBe(
      "40 %",
    );
  });

  test("dsg_4_5_a_figure_longer_than_a_binary_number_is_written_whole", () => {
    expect(written("12345678901234567890.12", ENGLISH)).toBe("12,345,678,901,234,567,890.12");
  });
});

describe("a figure with more decimals than `Intl` writes", () => {
  test("dsg_4_5_kpi_1_22_it_is_written_whole_with_the_marks_of_the_person", () => {
    const tiny = decimalOf("-1.5e-120");
    const zeros = "0".repeat(119);
    const whole = { decimals: 121, unit: "kg" };
    expect(tiny && writeNumber(tiny, SPANISH, whole).text).toBe(`\u22120,${zeros}15\u00A0kg`);
    expect(tiny && plainNumber(tiny, "es-ES")).toBe(`-0,${zeros}15`);
    const long = decimalOf(`1234567.${"12".repeat(60)}`);
    expect(long && writeNumber(long, ENGLISH, { decimals: 120 }).text).toBe(
      `1,234,567.${"12".repeat(60)}`,
    );
    const digits = new Writing(ENGLISH.catalog, "ar-EG");
    expect(tiny && writeNumber(tiny, digits, { decimals: 121 }).text).toMatch(/١٥$/u);
  });
});

describe("a figure as it is read and copied (DSG-4.6)", () => {
  test("dsg_4_6_a_screen_reader_gets_the_minus_sign_in_words", () => {
    const value = decimalOf("-1234.5");
    const read = (how: Writing, form: Partial<NumberForm> = {}) =>
      value && writeNumber(value, how, { decimals: 1, ...form }).read.replaceAll(/\s/gu, " ");
    expect(read(SPANISH)).toBe("menos 1.234,5");
    expect(read(ENGLISH, { unit: "USD", isSigned: true })).toBe("minus USD 1,234.5");
  });

  test("dsg_4_6_the_test_case_18_the_plain_form_has_no_grouping_and_an_ascii_minus", () => {
    const value = decimalOf("-1234.5678");
    expect(value && plainNumber(value, "es-ES")).toBe("-1234,5678");
    expect(value && plainNumber(value, "en-US")).toBe("-1234.5678");
    expect(written("-1234.5678", SPANISH, { decimals: 1 })).toBe("\u22121.234,6");
  });
});

describe("the short form nobody chose (KPI-1.6)", () => {
  test("kpi_1_6_it_is_the_largest_the_value_reaches_once_rounded", () => {
    const formOf = (text: string) => {
      const value = decimalOf(text);
      return value && shortFormOf(value);
    };
    expect(formOf("999")).toBeUndefined();
    expect(formOf("999.95")).toBe("thousands");
    expect(formOf("-18942")).toBe("thousands");
    expect(formOf("999949")).toBe("thousands");
    expect(formOf("999950")).toBe("millions");
    expect(formOf("1234567890.12")).toBe("billions");
  });
});

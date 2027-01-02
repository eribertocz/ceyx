// How dates are written (DSG-4.4, DSG-4.5, DSG-4.12), whatever the machine (ENG-4.1).
import { expect, test } from "vitest";

import { Writing, writeInstant, writePeriod, writeRange } from "../../../src/design_layer";
import { catalogOf } from "../../../src/texts";

const BRITISH = new Writing(catalogOf("en"), "en-GB");
const SPANISH = new Writing(catalogOf("es"), "es-ES");
const DECEMBER = { from: "2026-12-01", to: "2026-12-08" };

/** `text` without the spaces around its dash, and the others as plain ones. */
function plain(text: string): string {
  return text.replaceAll(/\s*–\s*/gu, "–").replaceAll(/\s/gu, " ");
}

test("dsg_4_4_kpi_1_2_a_range_is_written_once_for_what_its_two_days_share", () => {
  expect(plain(writeRange(DECEMBER, "without_years", BRITISH))).toBe("1–8 Dec");
  expect(plain(writeRange(DECEMBER, "without_years", SPANISH))).toBe("1–8 dic");
  expect(plain(writeRange(DECEMBER, "with_years", BRITISH))).toBe("1–8 Dec 2026");
  const week = { from: "2026-11-30", to: "2026-12-06" };
  expect(plain(writeRange(week, "without_years", BRITISH))).toBe("30 Nov–6 Dec");
});

test("dsg_4_5_the_language_gives_the_words_and_formats_the_order", () => {
  const spanishWords = new Writing(SPANISH.catalog, "en-US");
  expect(plain(writeRange(DECEMBER, "without_years", spanishWords))).toBe("dic 1–8");
  const over = { from: "2026-11-30", to: "2026-12-06" };
  expect(plain(writeRange(over, "without_years", spanishWords))).toBe("nov 30–dic 6");
  expect(writePeriod(DECEMBER, "month", new Writing(BRITISH.catalog, "es-ES"))).toBe("Dec 2026");
});

test("dsg_4_5_a_period_is_named_by_its_level", () => {
  const periodOf = (level: "day" | "month" | "year" | "week") =>
    plain(writePeriod({ from: "2026-01-26", to: "2026-02-01" }, level, BRITISH));
  expect([periodOf("day"), periodOf("month"), periodOf("year"), periodOf("week")]).toEqual([
    "26 Jan 2026",
    "Jan 2026",
    "2026",
    "W05 2026",
  ]);
  const nameOf = (from: string, level: "week" | "quarter", writing = BRITISH) =>
    writePeriod({ from, to: from }, level, writing);
  // A week is of the year most of its days are of.
  expect([nameOf("2025-12-29", "week"), nameOf("2026-12-28", "week")]).toEqual([
    "W01 2026",
    "W53 2026",
  ]);
  expect(nameOf("2026-01-26", "week", SPANISH)).toBe("S05 2026");
  expect([nameOf("2026-01-01", "quarter"), nameOf("2026-10-01", "quarter", SPANISH)]).toEqual([
    "Q1 2026",
    "T4 2026",
  ]);
});

test("dsg_4_4_eng_4_1_an_instant_is_in_the_zone_it_is_given_with", () => {
  const instant = "2026-12-01T03:40:00Z";
  expect(writeInstant(instant, "America/La_Paz", BRITISH)).toBe("30 Nov 2026, 23:40");
  expect(writeInstant(instant, "UTC", SPANISH)).toBe("1 dic 2026, 03:40");
});

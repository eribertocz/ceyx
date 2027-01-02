// What a comparison of a KPI card says (KPI-1.2 to KPI-1.5, KPI-1.10, KPI-1.21, KPI-1.24), by the
// test cases of the card.
import { describe, expect, test } from "vitest";

import type { DateRange } from "../../../src/design_layer";
import type { FormatRule } from "../../../src/chart_format";
import type { Calculated, KpiCard, KpiComparison } from "../../../src/engines/types/kpi/card";
import {
  NOVEMBER,
  changeOf,
  compared,
  money,
  salesCard,
  wholeCard,
} from "../../../src/engines/types/kpi/sheet_cards";
import { ENGLISH, IN_ENGLISH, SPANISH, decimal, figure, plain, read, shown } from "./support";

const DECEMBER = { from: "2026-12-01", to: "2026-12-08" };
const EARLY_NOVEMBER = { from: "2026-11-01", to: "2026-11-08" };

/** The sales of a month that goes on, with `comparison`. */
function inDecember(comparison: KpiComparison): KpiCard {
  return { ...salesCard(IN_ENGLISH), range: DECEMBER, comparisons: [comparison] };
}

/** The first comparison of `card` as it is shown, which answered. */
function first(card: KpiCard, writing = ENGLISH) {
  const [comparison] = shown(card, writing).comparisons;
  if (comparison?.kind !== "answered") {
    throw new Error("the comparison did not answer");
  }
  const { label, changes, doubt, value } = comparison;
  return {
    label: plain(label),
    changes: changes.map(({ text }) => plain(text)),
    tones: changes.map(({ tone }) => tone),
    doubt: doubt?.text,
    value: value && plain(value.whole.text),
  };
}

/** `card` with `percentOf` as the percentage its first comparison is of what it is compared with. */
function withPercentOf(card: KpiCard, percentOf: Calculated): KpiCard {
  const [comparison] = card.comparisons ?? [];
  if (comparison?.answer.ok !== true || comparison.answer.part.change.kind !== "calculated") {
    throw new Error("the comparison was not calculated");
  }
  const change = { ...comparison.answer.part.change, percentOf };
  const part = { ...comparison.answer.part, change };
  return { ...card, comparisons: [{ ...comparison, answer: { ok: true, part } }] };
}

/** A card of the value `now` in `unit` compared with `then`, with the change `change`. */
function against(
  now: string,
  then: string | null,
  change: readonly [difference: string, percentage: string],
  { unit, ...rest }: { unit?: string; range?: DateRange } & Partial<KpiComparison> = {},
): KpiCard {
  const of = (text: string | null) => ({
    figure: figure(text),
    ...(unit === undefined ? {} : { unit }),
  });
  return {
    id: "c",
    title: "Metric",
    value: { ok: true, part: of(now) },
    range: NOVEMBER,
    comparisons: [
      compared(of(then), changeOf(IN_ENGLISH, ...change), {
        show: ["percent_difference", "value"],
        ...rest,
      }),
    ],
  };
}

/** A card with a target of the model whose value is `text` and whose percentage is `percentage`. */
function ofTarget(text: string | null, percentage: Calculated): KpiCard {
  const { comparisons: _, trend: __, ...card } = salesCard(IN_ENGLISH);
  const value = { kind: "metric", figure: money(IN_ENGLISH, text) } as const;
  return { ...card, target: { ok: true, part: { value, percentage } } };
}

describe("like with like (KPI-1.2)", () => {
  test("kpi_1_2_the_test_case_2_a_period_in_progress_shows_both_values_and_no_change", () => {
    const card = inDecember(
      compared(money(IN_ENGLISH, "4812360.00"), { kind: "in_progress" }, { range: NOVEMBER }),
    );
    expect(shown(card).value).toMatchObject({ kind: "figure" });
    expect(first(card)).toEqual({
      label: "vs November",
      changes: [],
      tones: [],
      doubt: "in progress",
      value: "USD 4,812,360",
    });
  });

  test("kpi_1_2_the_test_case_3_a_metric_to_date_gives_a_change_and_the_label_of_two_ranges", () => {
    const change = changeOf(IN_ENGLISH, "90000.00", "8.00");
    const card = inDecember(
      compared(
        money(IN_ENGLISH, "1125000.00"),
        {
          ...change,
          kind: "calculated",
          toDate: { now: DECEMBER, before: EARLY_NOVEMBER },
        } as never,
        { show: ["difference", "percent_difference"] },
      ),
    );
    expect(first(card)).toMatchObject({
      label: "1–8 Dec against 1–8 Nov",
      changes: ["+8%", "+USD 90,000"],
    });
    expect(first(card, SPANISH).label).toBe("1–8 dic frente a 1–8 nov");
  });

  test("kpi_1_2_the_test_case_21_the_percentage_of_a_target_in_progress_says_its_range", () => {
    const card: KpiCard = {
      ...salesCard(IN_ENGLISH),
      target: {
        ok: true,
        part: {
          value: { kind: "metric", figure: money(IN_ENGLISH, "12030900.00") },
          percentage: figure("40.00000000"),
          inProgress: DECEMBER,
        },
      },
    };
    const { target } = shown(card);
    expect(target).toMatchObject({ kind: "drawn", percentage: { text: "40%" } });
    expect(target?.kind === "drawn" && plain(target.inProgress ?? "")).toBe("1–8 Dec");
  });
});

describe("a base that gives no percentage (KPI-1.3)", () => {
  test("kpi_1_3_the_test_case_5_zero_absent_and_negative_bases", () => {
    const zero = against("20", "0", ["20", "no_basis"]);
    const absent = against("20", null, ["no_basis", "no_basis"]);
    const negative = against("20", "-50", ["70", "negative_base"]);
    expect(first(zero)).toMatchObject({ changes: [], doubt: "no basis for comparison" });
    expect(first(absent)).toMatchObject({ changes: [], doubt: "no basis for comparison" });
    expect(first(absent).value).toBeUndefined();
    expect(first(negative)).toMatchObject({
      changes: ["+70"],
      doubt: "No percentage: the value compared with is negative",
      value: "\u221250",
    });
  });

  test("kpi_1_3_a_change_that_answered_no_value_has_no_basis_whatever_is_shown", () => {
    for (const show of [["difference"], ["percent_difference"], ["percent_of"]] as const) {
      const card = against("20", null, ["1", "1"], { show });
      const [comparison] = card.comparisons ?? [];
      const change = {
        kind: "calculated",
        difference: figure(null),
        percentage: figure(null),
      } as const;
      const part = { value: { figure: figure(null) }, change };
      const comparisons = [{ ...comparison, answer: { ok: true, part } }] as KpiComparison[];
      expect(first({ ...card, comparisons })).toMatchObject({
        changes: [],
        doubt: "no basis for comparison",
        label: "vs previous period",
      });
    }
    expect(first(against("20", null, ["no_basis", "1"], { show: ["difference"] })).doubt).toBe(
      "no basis for comparison",
    );
  });

  test("kpi_1_3_con_10_6_a_change_too_large_says_so_and_never_no_value", () => {
    const card = against("20", "3", ["17", "overflow"]);
    expect(first(card)).toMatchObject({
      changes: ["+17"],
      doubt: "The change is too large to calculate",
    });
    expect(first(card, SPANISH).doubt).toBe("El cambio es demasiado grande para calcularlo");
  });
});

describe("what a target or a percentage of another could not say (KPI-1.3, KPI-1.7)", () => {
  test.each([
    ["no_basis", "no basis for comparison"],
    ["negative_base", "No percentage: the value compared with is negative"],
    ["overflow", "The change is too large to calculate"],
  ] as const)("kpi_1_3_a_percentage_of_another_says_its_reason_%s", (reason, text) => {
    const card = withPercentOf(
      against("20", "0", ["20", "no_basis"], { show: ["percent_of"] }),
      reason,
    );
    expect(first(card)).toMatchObject({ changes: [], doubt: text });
    const { sentence, after } = read(card);
    expect(`${sentence} ${after.join(" ")}`.toLowerCase()).toContain(text.toLowerCase());
    // Beside a change that was calculated it is said too, once.
    const [comparison] = card.comparisons ?? [];
    const both = { ...card, comparisons: [{ ...comparison, show: ["difference", "percent_of"] }] };
    expect(first(both as KpiCard)).toMatchObject({ changes: ["+20"], doubt: text });
    expect(read(both as KpiCard).after).toEqual([text]);
  });

  test.each([
    ["no_basis", "no basis for comparison"],
    ["negative_base", "No percentage: the value compared with is negative"],
    ["overflow", "The change is too large to calculate"],
  ] as const)("kpi_1_3_a_target_without_a_percentage_says_why_%s", (reason, text) => {
    const card = ofTarget("5", reason);
    expect(shown(card).target).toMatchObject({ kind: "drawn", doubt: text });
    expect(read(card).after).toEqual(["vs target: USD 5.", text]);
  });

  test("kpi_1_7_a_target_that_answered_no_value_is_said_and_has_no_bar", () => {
    const card = ofTarget(null, "no_basis");
    expect(shown(card).target).toEqual({ kind: "no_value" });
    expect(read(card).after).toEqual(["vs target: no value."]);
  });
});

describe("units (KPI-1.4, KPI-1.5)", () => {
  test("kpi_1_4_the_test_case_6_a_percentage_changes_by_percentage_points", () => {
    const card = against("12.5", "10.0", ["2.5", "25.0000000"], { unit: "%" });
    expect(first(card)).toMatchObject({ changes: ["+2.5 pp"], value: "10.0%" });
  });

  test("kpi_1_5_the_test_case_8_a_constant_in_another_unit_is_not_drawn_and_it_is_said", () => {
    const whole = wholeCard(IN_ENGLISH);
    const card: KpiCard = {
      ...whole,
      target: {
        ok: true,
        part: {
          value: { kind: "author", constant: decimal("5000000"), unit: "EUR" },
          percentage: figure("96.2"),
        },
      },
    };
    expect(shown(card)).toMatchObject({ hasOtherUnit: true });
    expect(shown(card).target).toBeUndefined();
    expect(shown(card).status).toBeUndefined();
    const onOthers: readonly FormatRule[] = [
      { on: "percent_of_target", status: "bad" },
      { on: "value", from: decimal("1"), status: "good", unit: "USD" },
    ];
    expect(shown({ ...card, rules: onOthers }).status).toMatchObject({ status: "good" });
    expect(shown({ ...card, rules: [{ on: "change", status: "warning" }] }).status).toMatchObject({
      status: "warning",
    });
    const { target: _, ...rest } = whole;
    const rules: readonly FormatRule[] = [
      { on: "value", from: decimal("1"), status: "good", unit: "EUR" },
    ];
    expect(shown({ ...rest, rules })).toMatchObject({ hasOtherUnit: true });
    expect(shown({ ...rest, rules }).status).toBeUndefined();
  });
});

describe("what a comparison is called and shows (KPI-1.10, KPI-1.24)", () => {
  test("kpi_1_10_each_label_is_of_the_catalog_with_the_range_compared", () => {
    const labels = (writing = ENGLISH) =>
      (["previous_period", "last_year", "target"] as const).map(
        (kind) =>
          first(
            against("2", "1", ["1", "100"], {
              against: { kind },
              range: { from: "2026-10-01", to: "2026-10-30" },
            }),
            writing,
          ).label,
      );
    expect(labels()).toEqual([
      "vs previous period 1–30 Oct",
      "vs same period last year 1–30 Oct",
      "vs target 1–30 Oct",
    ]);
    expect(labels(SPANISH)[0]).toBe("frente al periodo anterior 1–30 oct");
    const named = against("2", "1", ["1", "100"], {
      against: { kind: "metric", name: "Budget" },
    });
    expect(first(named).label).toBe('vs "Budget" 1–31 Oct');
  });

  test("kpi_1_10_two_ranges_of_different_years_say_their_year", () => {
    const lastYear = against("2", "1", ["1", "100"], {
      against: { kind: "last_year" },
      range: { from: "2025-11-01", to: "2025-11-29" },
    });
    expect(first(lastYear).label).toBe("vs same period last year 1–29 Nov 2025");
  });

  test("kpi_1_24_the_direction_gives_the_color_and_the_sign_is_always_there", () => {
    const tones = (direction: KpiComparison["direction"], sign: "" | "-") =>
      first(against("2", "1", [`${sign}1`, `${sign}100`], { direction }));
    expect(tones("up_is_good", "")).toMatchObject({ tones: ["positive"], changes: ["+100%"] });
    expect(tones("down_is_good", "")).toMatchObject({ tones: ["negative"] });
    expect(tones("down_is_good", "-")).toMatchObject({
      tones: ["positive"],
      changes: ["\u2212100%"],
    });
    expect(tones("neutral", "-")).toMatchObject({ tones: ["neutral"] });
    expect(first(against("1", "1", ["0", "0"]))).toMatchObject({
      tones: ["neutral"],
      changes: ["0%"],
    });
  });

  test("kpi_1_24_it_shows_what_the_author_chose_and_no_more", () => {
    const showing = (...show: KpiComparison["show"][number][]) => {
      const { changes, value } = first(against("30", "20", ["10", "50.0000000"], { show }));
      return [...changes, value];
    };
    expect(showing("percent_difference")).toEqual(["+50%", undefined]);
    expect(showing("difference", "value")).toEqual(["+10", "20"]);
    expect(showing("percent_difference", "difference")).toEqual(["+50%", "+10", undefined]);
    expect(showing("value")).toEqual(["20"]);
    const card = against("30", "40", ["-10", "-25"], { show: ["percent_of"] });
    expect(first(withPercentOf(card, figure("75.0000000")))).toEqual({
      label: "vs October",
      changes: [],
      tones: [],
      value: "75%",
    });
  });
});

describe("rounding never crosses a threshold (KPI-1.21)", () => {
  test("kpi_1_21_the_test_case_14_almost_all_of_a_target_is_not_all_of_it", () => {
    const whole = wholeCard(IN_ENGLISH);
    const card: KpiCard = {
      ...whole,
      target: {
        ok: true,
        part: {
          value: { kind: "metric", figure: money(IN_ENGLISH, "4814285.71") },
          percentage: figure("99.96000000"),
        },
      },
      rules: [
        { on: "percent_of_target", from: decimal("100"), status: "good", text: "On target" },
        { on: "percent_of_target", to: decimal("100"), status: "bad", text: "Below target" },
      ],
    };
    expect(shown(card).target).toMatchObject({ percentage: { text: "99.96%" } });
    expect(shown(card).status).toMatchObject({ status: "bad", text: "Below target" });
  });

  test("kpi_1_21_a_comparison_against_a_target_keeps_the_same_bounds", () => {
    const card = against("99.96", "100", ["-0.04", "-0.04"], {
      against: { kind: "target" },
      show: ["percent_of"],
    });
    expect(first(withPercentOf(card, figure("99.96000000"))).value).toBe("99.96%");
    const rules: readonly FormatRule[] = [
      { on: "percent_of_target", from: decimal("95"), status: "good" },
    ];
    expect(first({ ...withPercentOf(card, figure("94.97000000")), rules }).value).toBe("94.97%");
    // What it rounds is said exact, and against anything else 100 % is a figure like any other.
    expect(shown(withPercentOf(card, figure("50.12345678"))).comparisons[0]).toMatchObject({
      value: { whole: { text: "50.1%" }, exact: "50.12345678%" },
    });
    const other = against("99.96", "100", ["-0.04", "-0.04"], { show: ["percent_of"] });
    expect(first(withPercentOf(other, figure("99.96000000"))).value).toBe("100%");
  });

  test("kpi_1_21_kpi_2_1_a_rule_on_the_change_reads_the_one_of_its_own_comparison", () => {
    const negative = against("20", "-50", ["70", "negative_base"], {
      show: ["percent_difference"],
    });
    const [next] = against("20", "19", ["1", "5.26"]).comparisons ?? [];
    const rules: readonly FormatRule[] = [
      { on: "change", from: decimal("50"), status: "good" },
      { on: "change", status: "bad" },
    ];
    const comparisons = [...(negative.comparisons ?? []), ...(next === undefined ? [] : [next])];
    expect(shown({ ...negative, rules }).status?.status).toBe("good");
    expect(shown({ ...negative, comparisons, rules }).status?.status).toBe("good");
  });

  test("kpi_1_21_the_test_case_15_a_value_under_its_bound_is_not_shown_as_the_bound", () => {
    const card: KpiCard = {
      id: "c",
      title: "Rate",
      value: { ok: true, part: { figure: figure("0.4999"), decimals: 2 } },
      rules: [{ on: "value", from: decimal("0.5"), status: "good" }],
    };
    expect(shown(card).value).toMatchObject({ figure: { whole: { text: "0.4999" } } });
    expect(shown(card).status).toBeUndefined();
  });

  test("kpi_1_21_kpi_2_1_a_status_has_a_word_and_an_icon_with_or_without_its_author", () => {
    const withRule = (rule: Partial<FormatRule>, writing = ENGLISH) =>
      shown(
        {
          ...against("30", "20", ["10", "50"]),
          rules: [{ on: "change", from: decimal("50"), status: "good", ...rule }],
        },
        writing,
      ).status;
    expect(withRule({})).toEqual({ status: "good", icon: "circle-check", text: "Good" });
    expect(withRule({ status: "bad" }, SPANISH)?.text).toBe("Mal");
    expect(withRule({ status: "warning", icon: "star", text: "Watch" })).toEqual({
      status: "warning",
      icon: "star",
      text: "Watch",
    });
    expect(withRule({ status: "neutral", icon: "no-such-icon" })?.icon).toBe("circle-minus");
    expect(withRule({ from: decimal("50.1") })).toBeUndefined();
  });
});

// How a screen reader reads a KPI card (KPI-1.7, KPI-1.14, KPI-1.18, KPI-1.20, KPI-1.23): the
// sentence once, in both languages, and after it what it has no clause for.
import { describe, expect, test } from "vitest";

import type { KpiCard } from "../../../src/engines/types/kpi/card";
import {
  compared,
  money,
  salesCard,
  trendOf,
  wholeCard,
} from "../../../src/engines/types/kpi/sheet_cards";
import { ENGLISH, IN_ENGLISH, IN_SPANISH, SPANISH, figure, read, shown } from "./support";

describe("the sentence of a card", () => {
  test("kpi_1_14_the_test_case_12_the_whole_card_is_read_in_its_order", () => {
    const { sentence } = read(wholeCard(IN_ENGLISH), ENGLISH, true);
    expect(sentence).toBe(
      "Net sales: USD 4,812,360. What was sold, less returns and discounts" +
        " Up 8.4% vs previous period 1–31 Oct." +
        " Down 3.4% vs same period last year 1–30 Nov 2025." +
        " 96.2% of target USD 5,000,000. Status: Close to the target." +
        " Trend over 12 months: from USD 5,120,400 to USD 4,812,360;" +
        " lowest USD 3,610,200, highest USD 5,120,400." +
        " Data as of 1 Dec 2026, 05:40.",
    );
  });

  test("kpi_1_14_the_test_case_12_in_spanish_with_the_change_in_words", () => {
    const { sentence } = read(wholeCard(IN_SPANISH), SPANISH, true);
    expect(sentence).toBe(
      "Ventas netas: 4.812.360 USD. Lo vendido, menos devoluciones y descuentos" +
        " Sube 8,4 % frente al periodo anterior 1–31 oct." +
        " Baja 3,4 % frente al mismo periodo del año anterior 1–30 nov 2025." +
        " 96,2 % del objetivo de 5.000.000 USD. Estado: Cerca del objetivo." +
        " Tendencia de 12 meses: de 5.120.400 USD a 4.812.360 USD;" +
        " mínimo 3.610.200 USD, máximo 5.120.400 USD." +
        " Datos al 1 dic 2026, 05:40.",
    );
  });

  test("kpi_1_14_what_has_no_clause_is_read_after_it_once", () => {
    const { after, sentence } = read(wholeCard(IN_ENGLISH));
    expect(after).toEqual([
      "vs previous period 1–31 Oct: USD 4,439,450.",
      "vs same period last year 1–30 Nov 2025: USD 4,980,120.",
      "author's reference",
      "New customers: 2,318.",
      "Units sold: 61,204.",
      "Sale per order: USD 254.06.",
      "Centro: USD 1,204,870.",
      "Norte: USD 986,410.",
      "Sur: USD 742,300.",
      "Includes the opening of the shop in Potosí",
    ]);
    expect(after.filter((text) => sentence.includes(text))).toEqual([]);
  });

  test("kpi_1_14_kpi_2_1_the_moment_of_the_data_is_read_when_the_card_shows_it", () => {
    expect(read(salesCard(IN_ENGLISH)).sentence).not.toContain("Data as of");
    expect(read(salesCard(IN_ENGLISH), ENGLISH, true).sentence).toContain("Data as of 1 Dec 2026");
  });

  test("kpi_1_14_kpi_1_3_a_missing_base_and_no_change_are_said_in_words", () => {
    const [base] = salesCard(IN_ENGLISH).comparisons ?? [];
    const withChange = (difference: string, percentage: string): KpiCard => {
      const calculated = (text: string) => (text === "no_basis" ? text : figure(text));
      const { comparisons: _, trend: __, ...card } = salesCard(IN_ENGLISH);
      const change = {
        kind: "calculated",
        difference: calculated(difference),
        percentage: calculated(percentage),
      } as const;
      return {
        ...card,
        comparisons: [compared(money(IN_ENGLISH, "0.00"), change, { show: base?.show ?? [] })],
      };
    };
    expect(read(withChange("no_basis", "no_basis")).sentence).toBe(
      "Net sales: USD 4,812,360. No basis for comparison vs previous period 1–31 Oct.",
    );
    expect(read(withChange("0.00", "0.00")).sentence).toBe(
      "Net sales: USD 4,812,360. No change vs previous period 1–31 Oct.",
    );
  });

  test("kpi_1_2_kpi_1_14_a_comparison_in_progress_is_read_after_the_sentence", () => {
    const card: KpiCard = {
      ...salesCard(IN_ENGLISH),
      comparisons: [compared(money(IN_ENGLISH, "10.00"), { kind: "in_progress" })],
    };
    expect(read(card).sentence).not.toContain("previous period");
    expect(read(card).after).toEqual(["vs previous period 1–31 Oct: USD 10.", "in progress"]);
  });
});

describe("what is not there is said", () => {
  test("kpi_1_7_the_test_case_10_no_row_is_no_value_and_never_zero", () => {
    const card: KpiCard = {
      id: "c",
      title: "Sales",
      value: { ok: true, part: { figure: figure(null) } },
    };
    expect(shown(card).value).toEqual({ kind: "no_value" });
    expect(read(card).sentence).toBe("Sales: no value.");
    expect(read(card, SPANISH).sentence).toBe("Sales: sin valor.");
  });

  test("kpi_1_7_a_secondary_value_and_a_member_without_a_value_are_said_and_have_no_bar", () => {
    const none = { figure: figure(null) };
    const card: KpiCard = {
      ...salesCard(IN_ENGLISH),
      secondary: [{ name: "Units", answer: { ok: true, part: none } }],
      ranking: { ok: true, part: [{ name: "Centro", value: none }] },
    };
    expect(shown(card).secondary).toEqual([{ name: "Units" }]);
    expect(shown(card).ranking).toEqual({ kind: "drawn", members: [{ name: "Centro", part: 0 }] });
    expect(read(card).after).toEqual(
      expect.arrayContaining(["Units: no value.", "Centro: no value."]),
    );
  });

  test("kpi_1_23_the_test_case_18_a_card_without_a_description_shows_none", () => {
    expect(shown(salesCard(IN_ENGLISH)).description).toBeUndefined();
    expect(shown(wholeCard(IN_ENGLISH)).description).toBe(
      "What was sold, less returns and discounts",
    );
  });

  test("kpi_1_14_kpi_1_20_a_trend_whose_first_period_has_no_value_says_so", () => {
    const card = salesCard(IN_ENGLISH);
    const part = trendOf(IN_ENGLISH, [null, "2.00", "1.00"]);
    expect(read({ ...card, trend: { ok: true, part } }).sentence).toContain(
      "Trend over 3 months: from no value to USD 1; lowest USD 1, highest USD 2.",
    );
    const empty = trendOf(IN_ENGLISH, [null, null]);
    expect(read({ ...card, trend: { ok: true, part: empty } }).sentence).not.toContain("Trend");
  });

  test("kpi_1_20_the_test_case_13_the_trend_says_what_it_covers", () => {
    const caption = (writing = ENGLISH) => {
      const { trend } = shown(salesCard(IN_ENGLISH), writing);
      return trend?.kind === "drawn" ? trend.caption : undefined;
    };
    expect(caption()).toBe("last 12 months");
    expect(caption(SPANISH)).toBe("últimos 12 meses");
  });

  test("kpi_1_18_the_test_case_17_a_part_that_failed_is_kept_apart_from_the_others", () => {
    const failure = { kind: "code", code: "CYX_ADM_CALL_TIMEOUT" } as const;
    const card = shown({ ...wholeCard(IN_ENGLISH), trend: { ok: false, failure } });
    expect(card.trend).toEqual({ kind: "missing", failure });
    expect(card.value.kind).toBe("figure");
    expect(card.comparisons).toHaveLength(2);
  });
});

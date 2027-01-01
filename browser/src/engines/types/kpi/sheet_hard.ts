/**
 * The cards of the sheet whose data is as hard as it gets (UXQ-3.2): nothing, one row, gaps, values
 * that are equal, on both sides of zero or a million times apart, names of every length and script, and
 * the most of everything a card may have.
 */
import type { Box } from "../../panel/size_class";
import type { KpiCard } from "./card";
import type { KpiOptions } from "./options";
import {
  type Maker,
  changeOf,
  compared,
  money,
  salesCard,
  trendOf,
  wholeCard,
} from "./sheet_cards";

/** A hard case of the sheet. */
export interface HardCard {
  /** Its name. */
  readonly name: string;
  /** Its card. */
  readonly card: KpiCard;
  /** Its box; that of a small panel when absent. */
  readonly box?: Box;
  /** Its options. */
  readonly options?: Partial<KpiOptions>;
}

/** Names no line holds, and in scripts the interface typeface does not have. */
const LONG_NAME = "Net sales of the shops of the northern region before returns, by order date. "
  .repeat(3)
  .slice(0, 200);
const NO_SPACES = "NetSalesOfTheShopsOfTheNorthernRegionBeforeReturnsByOrderDate".repeat(3);
const ARABIC = "صافي مبيعات المتاجر في المنطقة الشمالية";
const CHINESE = "北部地区商店的净销售额（按订单日期）";
const EMOJI = "Sales 🛒👩‍👩‍👧 of the 🏬 of the north 🧭";

/** The most periods a trend has (KPI-1.20). */
const MOST_PERIODS = 60;

/** The cards whose value and trend are hard. */
function hardFigures(maker: Maker): readonly HardCard[] {
  const { figure } = maker;
  const base = salesCard(maker);
  const { comparisons: _, trend: __, ...alone } = base;
  const valued = (value: string | null, trend: readonly (string | null)[]): KpiCard => ({
    ...alone,
    value: { ok: true, part: money(maker, value) },
    trend: { ok: true, part: trendOf(maker, trend) },
  });
  const many = Array.from({ length: MOST_PERIODS }, (___, place) =>
    String(4_000_000 + ((place * 7919) % 97) * 12_000),
  );
  return [
    { name: "no_row", card: valued(null, [null, null, null]) },
    { name: "one_row", card: valued("4812360.00", ["4812360.00"]) },
    {
      name: "no_value_among_values",
      card: valued("4812360.00", ["3988100", null, "4102700", "4210300", null, null, "4812360"]),
    },
    { name: "all_equal", card: valued("4812360.00", Array(12).fill("4812360")) },
    { name: "zero", card: valued("0.00", ["120", "80", "0", "0", "0"]) },
    {
      name: "negative_and_positive",
      card: valued("-1234567.00", ["820000", "310000", "-240000", "-90000", "410000", "-1234567"]),
    },
    {
      name: "negative_and_positive_bars",
      card: valued("-1234567.00", ["820000", "310000", "-240000", "-90000", "410000", "-1234567"]),
      options: { trendStyle: "bars" },
    },
    {
      name: "a_million_times_apart",
      card: valued("5120400000000.00", ["5120400", "3", "7020", "5120400000000"]),
    },
    {
      name: "longest_figure",
      card: {
        ...alone,
        value: { ok: true, part: { figure: figure("1234567890.12"), unit: "USD" } },
      },
      box: { width: 180, height: 144 },
    },
    {
      name: "most_periods",
      card: { ...valued("4812360.00", many), comparisons: base.comparisons ?? [] },
    },
  ];
}

/** The cards whose names are hard. */
function hardNames(maker: Maker): readonly HardCard[] {
  const whole = wholeCard(maker);
  const named = (name: string): KpiCard => ({
    ...whole,
    title: name,
    description: name,
    note: name,
    secondary: (whole.secondary ?? []).map((value) => ({ ...value, name })),
    ranking: {
      ok: true,
      part: [0, 1, 2].map((place) => ({
        name,
        value: money(maker, String(9_870_000 - place * 1_000_000)),
      })),
    },
  });
  const box = { width: 360, height: 720 };
  const options = { showsDescription: true };
  return [
    { name: "name_of_200_characters", card: named(LONG_NAME), box, options },
    { name: "name_without_spaces", card: named(NO_SPACES), box, options },
    { name: "name_in_arabic", card: named(ARABIC), box, options },
    { name: "name_in_chinese", card: named(CHINESE), box, options },
    { name: "name_with_emoji", card: named(EMOJI), box, options },
  ];
}

/** The card with the most of everything. */
function most(maker: Maker): HardCard {
  const whole = wholeCard(maker);
  const against = compared(money(maker, "5210000.00"), changeOf(maker, "-397640.00", "-7.632"), {
    against: { kind: "metric", name: LONG_NAME.slice(0, 40) },
    show: ["percent_difference", "difference", "value"],
  });
  return {
    name: "most_of_everything",
    card: { ...whole, comparisons: [...(whole.comparisons ?? []), against] },
    box: { width: 420, height: 900 },
    options: { showsDescription: true, showsTrendMarks: true, showsDataAsOf: true },
  };
}

/** Every hard case. */
export function hardCards(maker: Maker): readonly HardCard[] {
  return [...hardFigures(maker), ...hardNames(maker), most(maker)];
}

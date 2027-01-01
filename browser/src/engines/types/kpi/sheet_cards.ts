/**
 * The invented cards of the sheet of the type (TST-1.5): a shop that sells in several towns. No
 * figure of a card comes from anywhere but this file.
 */
import type { DateRange } from "../../../design_layer";
import type { SheetInput } from "../../sheet";
import type {
  Calculated,
  Change,
  Compared,
  KpiCard,
  KpiComparison,
  KpiFigure,
  KpiTrend,
} from "./card";

/** What a card of the sheet is made with. */
export type Maker = SheetInput;

/** The month of the figures, and the one before. */
export const NOVEMBER: DateRange = { from: "2026-11-01", to: "2026-11-30" };
export const DECEMBER: DateRange = { from: "2026-12-01", to: "2026-12-08" };
const OCTOBER: DateRange = { from: "2026-10-01", to: "2026-10-31" };
const LAST_NOVEMBER: DateRange = { from: "2025-11-01", to: "2025-11-30" };

/** The net sales of the last twelve months. */
const SALES = [
  "5120400.00",
  "3610200.00",
  "3702900.00",
  "3988100.00",
  "3895300.00",
  "4102700.00",
  "4046800.00",
  "4210300.00",
  "4288100.00",
  "4150900.00",
  "4439450.00",
  "4812360.00",
];

/** The names of the sheet, in each interface language, as the catalog of a model gives them. */
const NAMES = {
  en: {
    sales: "Net sales",
    about: "What was sold, less returns and discounts",
    margin: "Margin",
    orders: "Orders",
    ticket: "Sale per order",
    returns: "Returns",
    customers: "New customers",
    units: "Units sold",
    budget: "Budget",
    towns: ["Centro", "Norte", "Sur"],
    close: "Close to the target",
    note: "Includes the opening of the shop in Potosí",
    title: "The month in figures",
  },
  es: {
    sales: "Ventas netas",
    about: "Lo vendido, menos devoluciones y descuentos",
    margin: "Margen",
    orders: "Pedidos",
    ticket: "Venta por pedido",
    returns: "Devoluciones",
    customers: "Clientes nuevos",
    units: "Unidades vendidas",
    budget: "Presupuesto",
    towns: ["Centro", "Norte", "Sur"],
    close: "Cerca del objetivo",
    note: "Incluye la apertura de la tienda de Potosí",
    title: "El mes en cifras",
  },
} as const;

/** The names of the sheet in the language of `maker`. */
export function namesOf({ language }: Maker) {
  return NAMES[language];
}

/** The two digits of `number`. */
function twoDigits(number: number): string {
  return String(number).padStart(2, "0");
}

/** The month `back` months before November 2026. */
function monthBefore(back: number): DateRange {
  const months = 2026 * 12 + 10 - back;
  const [year, month] = [Math.floor(months / 12), (months % 12) + 1];
  const isLeap = year % 4 === 0;
  const days = [31, isLeap ? 29 : 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][month - 1] ?? 30;
  const start = `${String(year)}-${twoDigits(month)}`;
  return { from: `${start}-01`, to: `${start}-${twoDigits(days)}` };
}

/** The trend by month of `values`, the last one November 2026, `isOpen` when it is in progress. */
export function trendOf(
  { figure }: Maker,
  values: readonly (string | null)[],
  isOpen = false,
): KpiTrend {
  return {
    level: "month",
    points: values.map((value, place) => ({
      range: monthBefore(values.length - 1 - place),
      figure: figure(value),
      isInProgress: isOpen && place === values.length - 1,
    })),
  };
}

/** The change of a difference and a percentage; a reason in the place of one not calculated. */
export function changeOf(
  { figure }: Maker,
  difference: string,
  percentage: string,
): Extract<Change, { readonly kind: "calculated" }> {
  const calculated = (text: string): Calculated =>
    text === "no_basis" || text === "negative_base" || text === "overflow" ? text : figure(text);
  return {
    kind: "calculated",
    difference: calculated(difference),
    percentage: calculated(percentage),
  };
}

/** A comparison that shows its percentage alone, as one nobody touched, and what else `rest` says. */
export function compared(
  value: KpiFigure,
  change: Change,
  rest: Partial<KpiComparison> & Pick<Compared, "range"> = {},
): KpiComparison {
  const { range = OCTOBER, ...others } = rest;
  return {
    against: { kind: "previous_period" },
    show: ["percent_difference"],
    direction: "up_is_good",
    answer: { ok: true, part: { value, range, change } },
    ...others,
  };
}

/** The money `text`, without decimals. */
export function money({ figure }: Maker, text: string | null): KpiFigure {
  return { figure: figure(text), unit: "USD", decimals: 0 };
}

/** The comparison of the sales with those of the month before. */
function withOctober(maker: Maker): KpiComparison {
  return compared(money(maker, "4439450.00"), changeOf(maker, "372910.00", "8.39991440"));
}

/** The card of the net sales with nothing but its value, a comparison and its trend. */
export function salesCard(maker: Maker): KpiCard {
  return {
    id: "sales",
    title: namesOf(maker).sales,
    value: { ok: true, part: money(maker, "4812360.00") },
    range: NOVEMBER,
    comparisons: [withOctober(maker)],
    trend: { ok: true, part: trendOf(maker, SALES) },
    dataAsOf: { instant: "2026-12-01T09:40:00Z", timeZone: "America/La_Paz" },
  };
}

/** The card the face of a dashboard has (KPI-2.4, KPI-2.5): its value, a change, its target and its trend. */
export function faceCard(maker: Maker): KpiCard {
  const { target } = wholeCard(maker);
  return { ...salesCard(maker), ...(target === undefined ? {} : { target }) };
}

/** The three towns that sold most. */
function towns(maker: Maker): NonNullable<KpiCard["ranking"]> {
  const amounts = ["1204870.00", "986410.00", "742300.00"];
  const part = namesOf(maker).towns.map((name, place) => ({
    name,
    value: money(maker, amounts[place] ?? null),
  }));
  return { ok: true, part };
}

/** The card with every part it can have (KPI-2.1). */
export function wholeCard(maker: Maker): KpiCard {
  const { figure } = maker;
  const { about, customers, units, note, close, ticket } = namesOf(maker);
  const show = ["percent_difference", "value"] as const;
  return {
    ...salesCard(maker),
    description: about,
    icon: "gauge",
    comparisons: [
      { ...withOctober(maker), show },
      compared(money(maker, "4980120.00"), changeOf(maker, "-167760.00", "-3.36859354"), {
        against: { kind: "last_year" },
        range: LAST_NOVEMBER,
        show,
      }),
    ],
    target: {
      ok: true,
      part: {
        value: {
          kind: "author",
          constant: { digits: 5_000_000n, scale: 0 },
          unit: "USD",
        },
        percentage: figure("96.24720000"),
      },
    },
    rules: [
      { on: "percent_of_target", from: { digits: 100n, scale: 0 }, status: "good" },
      { on: "percent_of_target", from: { digits: 90n, scale: 0 }, status: "warning", text: close },
      { on: "percent_of_target", status: "bad" },
    ],
    secondary: [
      { name: customers, answer: { ok: true, part: { figure: figure("2318") } } },
      { name: units, answer: { ok: true, part: { figure: figure("61204") } } },
      {
        name: ticket,
        answer: { ok: true, part: { figure: figure("254.06"), unit: "USD" } },
      },
    ],
    ranking: towns(maker),
    note,
  };
}

/** The other metrics of the shop, one card each. */
export function monthCards(maker: Maker): readonly [KpiCard, ...KpiCard[]] {
  const { figure } = maker;
  const { margin, orders, returns } = namesOf(maker);
  const share = (text: string): KpiFigure => ({ figure: figure(text), unit: "%" });
  const of = (values: string): KpiTrend => trendOf(maker, values.split(" "));
  return [
    salesCard(maker),
    {
      id: "margin",
      title: margin,
      value: { ok: true, part: share("31.8") },
      range: NOVEMBER,
      comparisons: [compared(share("30.6"), changeOf(maker, "1.2", "3.9215686"))],
      trend: {
        ok: true,
        part: of("29.4 28.8 29.1 29.9 30.2 30.0 30.5 30.1 30.8 30.4 30.6 31.8"),
      },
    },
    {
      id: "orders",
      title: orders,
      value: { ok: true, part: { figure: figure("18942") } },
      range: NOVEMBER,
      comparisons: [compared({ figure: figure("19310") }, changeOf(maker, "-368", "-1.905748"))],
      trend: {
        ok: true,
        part: of("21800 16120 16480 17010 17240 17900 18020 18460 18800 18330 19310 18942"),
      },
    },
    {
      id: "returns",
      title: returns,
      value: { ok: true, part: share("2.4") },
      range: NOVEMBER,
      comparisons: [
        compared(share("2.1"), changeOf(maker, "0.3", "14.2857143"), {
          direction: "down_is_good",
        }),
      ],
      trend: { ok: true, part: of("2.9 2.7 2.5 2.4 2.4 2.3 2.2 2.3 2.2 2.2 2.1 2.4") },
    },
  ];
}

/** What each town sold in November and in October, with its difference and its percentage. */
const TOWNS = [
  {
    now: "1204870.00",
    before: "1100000.00",
    more: "104870.00",
    percentage: "9.53363636",
    trend: ["980000", "1010000", "1100000", "1204870"],
  },
  {
    now: "986410.00",
    before: "970000.00",
    more: "16410.00",
    percentage: "1.69175258",
    trend: ["1020000", "990000", "970000", "986410"],
  },
  {
    now: "742300.00",
    before: "700000.00",
    more: "42300.00",
    percentage: "6.04285714",
    trend: ["610000", "655000", "700000", "742300"],
  },
] as const;

/** The net sales of each town, one card for each (KPI-1.13). */
export function townCards(maker: Maker): [KpiCard, ...KpiCard[]] {
  const names = namesOf(maker).towns;
  const cardOf = (
    { now, before, more, percentage, trend }: (typeof TOWNS)[number],
    name: string,
  ) => ({
    ...salesCard(maker),
    id: name,
    title: name,
    value: { ok: true, part: money(maker, now) } as const,
    comparisons: [compared(money(maker, before), changeOf(maker, more, percentage))],
    trend: { ok: true, part: trendOf(maker, trend) } as const,
  });
  const [centro, norte, sur] = TOWNS;
  return [cardOf(centro, names[0]), cardOf(norte, names[1]), cardOf(sur, names[2])];
}

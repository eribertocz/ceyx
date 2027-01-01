/**
 * The scene of the gallery: a dashboard of an invented shop as a person finds it, whose cards take the
 * state that is chosen and whose data can change, so that its movements are seen.
 */
import type { PanelState } from "../src/chart_format";
import type { KpiCard, KpiData, KpiOptions } from "../src/engines/types/kpi";
import {
  NOVEMBER,
  changeOf,
  compared,
  faceCard,
  money,
  monthCards,
  namesOf,
  trendOf,
  wholeCard,
  type Maker,
} from "../src/engines/types/kpi/sheet_cards";

/** The states a card of the scene can be put in, the first when none is chosen. */
export const SCENE_STATES = [
  "ready",
  "first_load",
  "updating",
  "no_results",
  "waiting_for_filter",
  "partial",
  "not_current",
  "error",
] as const satisfies readonly PanelState<unknown>["kind"][];

/** A state of the scene. */
export type SceneState = (typeof SCENE_STATES)[number];

/** Which figures the scene has: those of the shop, or those of one town. */
export type SceneData = "shop" | "town";

/** A panel of the scene. */
export interface ScenePanel {
  readonly id: string;
  readonly title: string;
  readonly state: PanelState<KpiData>;
  /** What its author chose for it. */
  readonly options: Partial<KpiOptions>;
  /** Whether it takes the room of four. */
  readonly isLarge: boolean;
}

/** The sales of one town, for the change of the data. */
const TOWN = "1010200 742000 760300 811500 798200 842600 831900 866000 879400 851300 912700 986410";

/** What an order was, by month. */
const TICKETS =
  "234.88 223.96 224.69 234.46 225.95 229.20 224.57 228.08 228.09 226.45 229.90 254.06";

/** The first card of the scene, whose data changes. */
function largeCard(maker: Maker, data: SceneData): KpiCard {
  const face = faceCard(maker);
  return data === "shop"
    ? face
    : {
        ...face,
        value: { ok: true, part: money(maker, "986410.00") },
        comparisons: [
          compared(money(maker, "912700.00"), changeOf(maker, "73710.00", "8.07603813")),
        ],
        target: {
          ok: true,
          part: {
            value: { kind: "metric", figure: money(maker, "980000.00") },
            percentage: maker.figure("100.65408163"),
          },
        },
        trend: { ok: true, part: trendOf(maker, TOWN.split(" ")) },
      };
}

/** `card` in the state `kind`. */
function inState(
  card: KpiCard,
  kind: SceneState,
  language: Maker["language"],
): PanelState<KpiData> {
  const data: KpiData = { cards: [card] };
  const town = { id: "town", name: language === "es" ? "Ciudad" : "Town", value: "Potosí" };
  const failure = {
    kind: "code",
    code: "CYX_ADM_CALL_TIMEOUT",
    requestId: "0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0a1b",
  } as const;
  switch (kind) {
    case "ready":
    case "first_load":
      return kind === "ready" ? { kind, data } : { kind };
    case "updating":
      return { kind, data };
    case "no_results":
      return { kind, filters: [town] };
    case "waiting_for_filter":
      return { kind, filter: town };
    case "partial":
      return { kind, data: { cards: [{ ...card, trend: { ok: false, failure } }] } };
    case "not_current":
      return { kind, data, reason: "past_only" };
    case "error":
      return { kind, failure };
  }
}

/** The panels of the scene in the state `kind`, with the figures of `data`. */
export function scenePanels(
  maker: Maker,
  kind: SceneState,
  data: SceneData,
): readonly ScenePanel[] {
  const [, ...months] = monthCards(maker);
  const { ranking, secondary = [] } = wholeCard(maker);
  const { towns, sales, customers, ticket } = namesOf(maker);
  const [first, ...others] = secondary;
  const moment = wholeCard(maker).dataAsOf;
  const cards: readonly KpiCard[] = [
    largeCard(maker, data),
    ...months,
    {
      id: "ticket",
      title: ticket,
      value: { ok: true, part: { figure: maker.figure("254.06"), unit: "USD" } },
      range: NOVEMBER,
      comparisons: [
        compared(
          { figure: maker.figure("229.90"), unit: "USD" },
          changeOf(maker, "24.16", "10.50891692"),
        ),
      ],
      trend: { ok: true, part: trendOf(maker, TICKETS.split(" ")) },
    },
    {
      id: "towns",
      title: `${sales}: ${towns.join(", ")}`,
      value: { ok: true, part: money(maker, "2933580.00") },
      ...(ranking === undefined ? {} : { ranking }),
    },
    {
      id: "customers",
      title: customers,
      value: first?.answer ?? { ok: true, part: money(maker, null) },
      secondary: others,
    },
  ];
  return cards.map((card, place) => ({
    id: card.id,
    title: card.title,
    state: inState(moment ? { ...card, dataAsOf: moment } : card, kind, maker.language),
    // The first card of a dashboard is the highlighted one, and the next ones are plain (KPI-2.5).
    options: place === 0 ? { background: "highlighted" } : {},
    isLarge: place === 0,
  }));
}

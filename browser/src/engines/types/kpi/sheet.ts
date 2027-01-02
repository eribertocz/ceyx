/**
 * The sheet of the type (UXQ-3.1, UXQ-3.2): the card in every size class, state and option, with
 * each thing it may have to say and with data as hard as it gets. The gallery draws it.
 */
import type { PanelState } from "../../../chart_format";
import type { Box } from "../../panel/size_class";
import type { Sheet, SheetPanel, SheetSection } from "../../sheet";
import type { KpiCard, KpiData, KpiFigure, KpiTarget } from "./card";
import type { KpiOptions } from "./options";
import { HIDE_ORDER } from "./options";
import {
  DECEMBER,
  type Maker,
  NOVEMBER,
  changeOf,
  compared,
  faceCard,
  money,
  monthCards,
  namesOf,
  salesCard,
  townCards,
  trendOf,
  wholeCard,
} from "./sheet_cards";
import { hardCards } from "./sheet_hard";

/** What the component of the type is given by a sheet. */
export interface KpiSheetPanel {
  readonly state: PanelState<KpiData>;
  readonly title: string;
  readonly options?: Partial<KpiOptions>;
}

/** A panel of each size class, and the least panel of the type (LAY-1.12). */
export const BOXES = {
  large: { width: 720, height: 360 },
  medium: { width: 420, height: 440 },
  small: { width: 280, height: 236 },
  low: { width: 640, height: 200 },
  very_small: { width: 160, height: 128 },
  least: { width: 112, height: 112 },
} as const satisfies Record<string, Box>;

/** The panel `name` of `cards` in `box`, ready unless `state` says another thing. */
function panelOf(
  name: string,
  box: Box,
  card: KpiCard,
  rest: Partial<KpiSheetPanel> = {},
): SheetPanel<KpiSheetPanel> {
  const state = { kind: "ready", data: { cards: [card] } } as const;
  return { name, box, properties: { state, title: card.title, ...rest } };
}

/** What an author chooses for a highlighted panel. */
const HIGHLIGHTED = { background: "highlighted" } as const;

/** `panels`, each followed by the same one highlighted (KPI-2.2). */
function onBoth(
  panels: readonly SheetPanel<KpiSheetPanel>[],
): readonly SheetPanel<KpiSheetPanel>[] {
  return panels.flatMap((panel) => {
    const { name, box, properties } = panel;
    const options = { ...properties.options, ...HIGHLIGHTED };
    return [panel, { name: `${name}_highlighted`, box, properties: { ...properties, options } }];
  });
}

/** Every option that adds something to a card. */
const EVERYTHING = { showsDescription: true, showsTrendMarks: true, showsDataAsOf: true } as const;

/** The panels of `state` in each size class. */
function inEachSize(
  maker: Maker,
  state: PanelState<KpiData>,
): readonly SheetPanel<KpiSheetPanel>[] {
  const { sales } = namesOf(maker);
  const panels = (["large", "medium", "small", "very_small"] as const).map((size) => ({
    name: size,
    box: size === "medium" ? { width: 400, height: 280 } : BOXES[size],
    properties: { state, title: sales },
  }));
  return onBoth(panels);
}

/** A card in each size class, and one with every part in the room it takes (KPI-1.12, KPI-2.4). */
function sizes(maker: Maker): SheetSection<KpiSheetPanel> {
  const card = faceCard(maker);
  const panels = Object.entries(BOXES).map(([name, box]) => panelOf(name, box, card));
  const everything = panelOf("everything", { width: 420, height: 820 }, wholeCard(maker), {
    options: EVERYTHING,
  });
  return { name: "sizes", panels: onBoth([...panels, everything]) };
}

/** The eight states of a panel, each in the four size classes (DSH-6.11). */
function states(maker: Maker): readonly SheetSection<KpiSheetPanel>[] {
  const data: KpiData = { cards: [salesCard(maker)] };
  const isSpanish = maker.language === "es";
  const town = { id: "town", name: isSpanish ? "Ciudad" : "Town", value: "Potosí" };
  const failure = {
    kind: "code",
    code: "CYX_ADM_CALL_TIMEOUT",
    requestId: "0193a1b2-7c3d-7e4f-8a5b-6c7d8e9f0a1b",
  } as const;
  const missing: KpiCard = { ...salesCard(maker), trend: { ok: false, failure } };
  const all: Readonly<Record<string, PanelState<KpiData>>> = {
    first_load: { kind: "first_load" },
    updating: { kind: "updating", data, waitedSeconds: 12 },
    ready: { kind: "ready", data },
    no_results: { kind: "no_results", filters: [town] },
    waiting_for_filter: { kind: "waiting_for_filter", filter: town },
    partial: { kind: "partial", data: { cards: [missing] } },
    not_current: { kind: "not_current", data, reason: "publication_gone" },
    error: { kind: "error", failure },
  };
  return Object.entries(all).map(([name, state]) => ({
    name: `state_${name}`,
    panels: inEachSize(maker, state),
  }));
}

/** Each option of the type, beside its default (CON-38.6, CON-38.9). */
function options(maker: Maker): SheetSection<KpiSheetPanel> {
  const card = salesCard(maker);
  const box = BOXES.small;
  const isOpen: KpiCard = {
    ...card,
    trend: {
      ok: true,
      part: trendOf(
        maker,
        "3988100 3895300 4102700 4046800 4210300 4439450 4100000".split(" "),
        true,
      ),
    },
  };
  const styles = (["line", "area", "bars"] as const).flatMap((trendStyle) => [
    panelOf(`trend_${trendStyle}`, box, card, { options: { trendStyle } }),
    panelOf(`trend_${trendStyle}_in_progress`, box, isOpen, { options: { trendStyle } }),
  ]);
  const trendFirst = ["trend", ...HIDE_ORDER.filter((part) => part !== "trend")] as const;
  return {
    name: "options",
    panels: [
      ...onBoth(styles),
      panelOf("trend_marks", BOXES.medium, card, { options: { showsTrendMarks: true } }),
      panelOf(
        "description",
        BOXES.medium,
        { ...wholeCard(maker), ...card },
        {
          options: { showsDescription: true },
        },
      ),
      panelOf("data_as_of", box, card, { options: { showsDataAsOf: true } }),
      panelOf("hide_order", BOXES.medium, wholeCard(maker), { options: { hideOrder: trendFirst } }),
    ],
  };
}

/** What a comparison and a target may have to say (KPI-1.2 to KPI-1.5). */
function comparisons(maker: Maker): SheetSection<KpiSheetPanel> {
  const { figure } = maker;
  const card = salesCard(maker);
  const box = BOXES.small;
  const share = (text: string) => ({ figure: figure(text), unit: "%" });
  // Eight days of December: what a month in progress has sold until then, with no trend.
  const { trend: _, comparisons: __, ...sold } = card;
  const early: KpiCard = {
    ...sold,
    value: { ok: true, part: money(maker, "1215000.00") },
    range: DECEMBER,
  };
  const withChange = (base: string, ...change: [difference: string, percentage: string]) => ({
    ...card,
    comparisons: [compared(money(maker, base), changeOf(maker, ...change))],
  });
  const toDate: KpiChange = {
    ...changeOf(maker, "90000.00", "8.00000000"),
    kind: "calculated",
    toDate: { now: DECEMBER, before: { from: "2026-11-01", to: "2026-11-08" } },
  };
  // The difference of the smallest base: its percentage has more digits than a decimal holds.
  const smallest: KpiFigure = { figure: figure("0.000000000000001"), unit: "USD" };
  return {
    name: "comparisons",
    panels: [
      panelOf("in_progress", box, {
        ...early,
        comparisons: [
          compared(money(maker, "4812360.00"), { kind: "in_progress" }, { range: NOVEMBER }),
        ],
      }),
      panelOf("to_date", box, {
        ...early,
        comparisons: [compared(money(maker, "1125000.00"), toDate)],
      }),
      panelOf("no_basis", box, withChange("0.00", "4812360.00", "no_basis")),
      panelOf("negative_base", box, withChange("-50000.00", "4862360.00", "negative_base")),
      panelOf("overflow", box, {
        ...card,
        comparisons: [compared(smallest, changeOf(maker, "4812359.999999999999999", "overflow"))],
      }),
      panelOf("points", box, {
        ...card,
        value: { ok: true, part: share("12.5") },
        comparisons: [compared(share("10.0"), changeOf(maker, "2.5", "25.0000000"))],
        trend: { ok: true, part: trendOf(maker, "9.8 9.9 10.4 10.1 10.0 12.5".split(" ")) },
      }),
      ...targets(maker, card, early),
    ],
  };
}

/** The target of the month in each case a card says of it (KPI-1.3, KPI-1.5, KPI-1.7). */
function targets(maker: Maker, card: KpiCard, early: KpiCard): SheetPanel<KpiSheetPanel>[] {
  const { figure } = maker;
  const ofAuthor = (digits: bigint, unit = "USD") =>
    ({ kind: "author", constant: { digits, scale: 0 }, unit }) as const;
  const withTarget = (of: KpiCard, part: KpiTarget): KpiCard => ({
    ...of,
    target: { ok: true, part },
  });
  return [
    panelOf(
      "target_in_progress",
      { width: 420, height: 236 },
      withTarget(early, {
        value: ofAuthor(3_000_000n),
        percentage: figure("40.50000000"),
        inProgress: DECEMBER,
      }),
    ),
    panelOf(
      "target_no_value",
      BOXES.medium,
      withTarget(card, {
        value: { kind: "metric", figure: money(maker, null) },
        percentage: "no_basis",
      }),
    ),
    panelOf(
      "other_unit",
      BOXES.small,
      withTarget(card, { value: ofAuthor(5_000_000n, "EUR"), percentage: figure("96.24720000") }),
    ),
  ];
}

/** The change of a comparison. */
type KpiChange = Parameters<typeof compared>[1];

/** Several cards in one panel (KPI-1.13): metrics, and one metric per member. */
function grids(maker: Maker): SheetSection<KpiSheetPanel> {
  const { title } = namesOf(maker);
  const months = monthCards(maker);
  const members = townCards(maker);
  const grid = (
    name: string,
    box: Box,
    data: KpiData,
    given: Partial<KpiOptions> = {},
  ): SheetPanel<KpiSheetPanel> => ({
    name,
    box,
    properties: { state: { kind: "ready", data }, title, options: given },
  });
  return {
    name: "grids",
    panels: [
      grid("metrics", { width: 1160, height: 240 }, { title, cards: months }),
      grid(
        "metrics_highlighted",
        { width: 1160, height: 240 },
        { title, cards: months },
        { background: "highlighted" },
      ),
      grid("metrics_two_rows", { width: 640, height: 480 }, { cards: months }),
      grid(
        "members_shared_scale",
        { width: 860, height: 220 },
        { cards: members, isPerMember: true },
      ),
      grid(
        "members_own_scale",
        { width: 860, height: 220 },
        { cards: members, isPerMember: true },
        { trendScale: "own" },
      ),
    ],
  };
}

/** Data as hard as it gets (UXQ-3.2). */
function hard(maker: Maker): SheetSection<KpiSheetPanel> {
  return {
    name: "hard_data",
    panels: hardCards(maker).map(({ name, box, card, options: given }) =>
      panelOf(name, box ?? BOXES.small, card, given === undefined ? {} : { options: given }),
    ),
  };
}

/** The sheet. */
export const sheet: Sheet<KpiSheetPanel> = (maker) => [
  sizes(maker),
  ...states(maker),
  options(maker),
  comparisons(maker),
  grids(maker),
  hard(maker),
];

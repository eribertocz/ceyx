/**
 * What of a card fits (KPI-1.6, KPI-1.11, KPI-1.12), from what its parts measure and from nothing
 * else: its value steps down through its four sizes and then takes its short form; the other parts
 * leave one at a time, in the order of the author; the value never does. The cards of a grid are
 * arranged together, so that their titles, values and trends align.
 */
import type { Box, SizeClass } from "../../panel/size_class";
import type { HidingPart } from "./options";

/** The sizes of the value, the largest first, by the token of each (DSG-4.2: 56, 40, 28 and 18). */
export const VALUE_SIZES = ["display", "figure", "title", "panel-title"] as const;

/** A size of the value. */
export type ValueSize = (typeof VALUE_SIZES)[number];

/** The parts of a card, each one block with its own height, from the top. */
export const SLOTS = [
  "title",
  "description",
  "value",
  "status",
  "other_unit",
  "comparison_1",
  "comparison_2",
  "comparison_3",
  "target_bar",
  "secondary",
  "ranking",
  "note",
  "data_as_of",
  "marks",
  "trend",
] as const;

/** A part of a card that has a height. */
export type Slot = (typeof SLOTS)[number];

/** What a card measures, in CSS px. */
export interface Measured {
  /** The height of each part it has, at the width of its column; that of a trend without its lines. */
  readonly heights: Readonly<Partial<Record<Slot, number>>>;
  /** The height of a line of the value in each size. */
  readonly lines: Readonly<Record<ValueSize, number>>;
  /** The width of the value in each size, whole and in its short form when it has one. */
  readonly widths: {
    readonly whole: Readonly<Record<ValueSize, number>>;
    readonly short?: Readonly<Record<ValueSize, number>>;
  };
  /** The width of the icon of its status beside the value, 0 without a status. */
  readonly statusIcon: number;
  /** The parts that say something that is never hidden to make room (UXQ-7.4), such as a failure. */
  readonly kept: readonly Slot[];
  /** Whether its trend has lines to draw, which take the room that is left. */
  readonly drawsTrend: boolean;
}

/** How the marks of a trend are shown: with their words and figures, as points, or not. */
export type MarksShown = "named" | "points" | "none";

/** How the status of a card is shown: with its word, as its icon beside the value, or not. */
export type StatusShown = "named" | "icon" | "none";

/** How a card is arranged. */
export interface Arrangement {
  /** The size of its value. */
  readonly size: ValueSize;
  /** Whether each card of the grid has its value in its short form. */
  readonly isShort: readonly boolean[];
  /** Whether not even the short form fits in one line, and its unit goes under it: no figure is cut. */
  readonly isTight: boolean;
  /** The parts shown. */
  readonly shows: ReadonlySet<Slot>;
  /** Whether the icon of the title is shown. */
  readonly hasIcon: boolean;
  /** Whether the status has its text, or its icon alone beside the value, or neither (KPI-1.12). */
  readonly status: StatusShown;
  /** How the marks of the trend are shown. */
  readonly marks: MarksShown;
  /** The box of the lines of the trend; none when it has none. */
  readonly trend?: Box;
  /** Whether the first and the last period are named under the ends of the trend (KPI-1.20). */
  readonly hasNames: boolean;
  /** Whether the trend stands beside the figures, not under them. */
  readonly isWide: boolean;
}

/** The least height of the lines of a trend, in CSS px. */
const LEAST_TREND = 32;

/** The space over the trend, in CSS px: `space.12`. */
export const OVER_TREND = 12;

/** The room under the lines of a trend, down to the edge of the panel: with names in it, and without. */
export const UNDER_NAMED = 32;
export const UNDER_TREND = 16;

/** The largest size the value has in each class: the cards of a row are alike (KPI-1.11). */
const LARGEST: Readonly<Record<SizeClass, ValueSize>> = {
  large: "display",
  medium: "figure",
  small: "title",
  very_small: "title",
};

/** The trend stands beside the figures in a card at least this wide and under this high (KPI-2.3). */
const WIDE = 560;
const LOW = 240;

/** The part of the width the figures of a wide card take, and the room between its two columns. */
const FIGURES_PART = 0.42;
export const COLUMN_GAP = 24;

/** The parts of the second column of a wide card. */
const BESIDE: readonly Slot[] = ["marks", "trend"];

/** What is shown while it is looked for what fits. */
interface Trial {
  readonly shows: ReadonlySet<Slot>;
  readonly hasIcon: boolean;
  readonly status: StatusShown;
  readonly marks: MarksShown;
}

/** Whether the trend of a card of the box `cell`, its space around included, stands beside its figures. */
export function standsBeside(cell: Box): boolean {
  return cell.width >= WIDE && cell.height < LOW;
}

/** The widths of the columns of a card whose parts have `width`: two when its trend stands beside. */
export function columnsOf(width: number, isBeside: boolean): readonly [number, number] | [number] {
  if (!isBeside) {
    return [width];
  }
  const figures = Math.round((width - COLUMN_GAP) * FIGURES_PART);
  return [figures, width - COLUMN_GAP - figures];
}

/** `shows` without `slots`. */
function without(shows: ReadonlySet<Slot>, ...slots: readonly Slot[]): ReadonlySet<Slot> {
  return new Set([...shows].filter((slot) => !slots.includes(slot)));
}

/** `trial` once `part` left, or a step nearer to it: the words of the marks go before the marks. */
function after(trial: Trial, part: HidingPart): readonly Trial[] {
  switch (part) {
    case "status_text":
      return [{ ...trial, status: "icon", shows: without(trial.shows, "status") }];
    case "icon":
      return [{ ...trial, hasIcon: false }];
    case "marks": {
      const shows = without(trial.shows, "marks");
      return [
        { ...trial, shows, marks: "points" },
        { ...trial, shows, marks: "none" },
      ];
    }
    case "trend":
      return [{ ...trial, shows: without(trial.shows, "trend", "marks"), marks: "none" }];
    default:
      return [{ ...trial, shows: without(trial.shows, part) }];
  }
}

/** Every trial, from all the parts to the value alone, in the order the parts leave. */
function trialsOf(
  first: Trial,
  hideOrder: readonly HidingPart[],
  kept: ReadonlySet<Slot>,
): readonly Trial[] {
  const trials = [first];
  const last = (): Trial => trials.at(-1) ?? first;
  for (const part of hideOrder) {
    const isKept = SLOTS.some((slot) => slot === part && kept.has(slot));
    trials.push(...(isKept ? [] : after(last(), part)));
  }
  // What is never hidden leaves only when nothing else is left but the value.
  for (const slot of kept) {
    trials.push({ ...last(), shows: without(last().shows, slot) });
  }
  return trials;
}

/** The most each part measures among `cards`: what aligns them (KPI-1.11). */
function together(cards: readonly Measured[]): Measured["heights"] {
  const heights: Partial<Record<Slot, number>> = {};
  for (const slot of SLOTS) {
    const own = cards.flatMap((card) => card.heights[slot] ?? []);
    if (own.length > 0) {
      heights[slot] = Math.max(...own);
    }
  }
  return heights;
}

/** The height the parts of `trial` take among `slots`, the value a line of `value`; not its trend. */
function heightOf(
  slots: readonly Slot[],
  { shows }: Trial,
  heights: Measured["heights"],
  value: number,
): number {
  return slots
    .filter((slot) => shows.has(slot))
    .reduce((sum, slot) => sum + (slot === "value" ? value : (heights[slot] ?? 0)), 0);
}

/** Which cards have their value in its short form for it to fit `width` in `size`; none if it cannot. */
function formsAt(
  cards: readonly Measured[],
  size: ValueSize,
  widthOf: (card: Measured) => number,
): readonly boolean[] | undefined {
  // A figure is whole while it fits in one of its sizes: only then does it take its short form.
  const forms = cards.map(({ widths }, place) => {
    const card = cards[place];
    const room = card === undefined ? 0 : widthOf(card);
    const fitsWhole = VALUE_SIZES.some((other) => widths.whole[other] <= room);
    const isShort = !fitsWhole && widths.short !== undefined;
    const used = isShort ? (widths.short ?? widths.whole) : widths.whole;
    return { isShort, fits: used[size] <= room };
  });
  return forms.every(({ fits }) => fits) ? forms.map(({ isShort }) => isShort) : undefined;
}

/** The first trial and size that fit, or the value alone at its smallest. */
interface Found {
  readonly trial: Trial;
  readonly size: ValueSize;
  readonly isShort: readonly boolean[];
  readonly isTight: boolean;
}

/** What is arranged: the cards of a panel in boxes of one size, and how their parts leave. */
export interface Arranging {
  /** What each card measures. */
  readonly cards: readonly Measured[];
  /** The room of the parts of each card, in CSS px. */
  readonly room: Box;
  /** The space around them, which the trend crosses to reach the edges of the panel (KPI-2.3). */
  readonly around: number;
  /** The size class of each card (LAY-1.12). */
  readonly sizeClass: SizeClass;
  /** The parts that hide, in the order they go. */
  readonly hideOrder: readonly HidingPart[];
}

/** The parts of a very small card (KPI-1.12). */
const LEAST_PARTS: readonly Slot[] = ["title", "value"];

/** The parts a card of `sizeClass` starts with, of those it has. */
function firstTrial(
  heights: Measured["heights"],
  sizeClass: SizeClass,
  kept: ReadonlySet<Slot>,
): Trial {
  const own = SLOTS.filter((slot) => heights[slot] !== undefined || slot === "value");
  const isLeast = sizeClass === "very_small";
  return {
    shows: new Set(
      isLeast ? own.filter((slot) => LEAST_PARTS.includes(slot) || kept.has(slot)) : own,
    ),
    hasIcon: !isLeast,
    status: isLeast ? "none" : "named",
    marks: own.includes("marks") && !isLeast ? "named" : "none",
  };
}

/** The slots of each column. */
function slotsOf(isWide: boolean): readonly (readonly Slot[])[] {
  return isWide ? [SLOTS.filter((slot) => !BESIDE.includes(slot)), BESIDE] : [SLOTS];
}

/** The least room a trend takes of that of the parts: its lines and what is under them. */
function leastTrend({ around }: Arranging, hasNames: boolean): number {
  // The space around the parts is crossed by the trend, so that it is no room of theirs.
  return OVER_TREND + LEAST_TREND + (hasNames ? UNDER_NAMED : UNDER_TREND) - around;
}

/** How the trend of the cards of a panel can stand. */
interface Standing {
  /** The width of the figures. */
  readonly figuresWidth: number;
  /** Whether it stands beside them while it is shown. */
  readonly isBeside: boolean;
  /** Whether its ends are named. */
  readonly hasNames: boolean;
}

/** Finds the first trial and size of the value that fit. */
function search(
  arranging: Arranging,
  heights: Measured["heights"],
  { figuresWidth, isBeside, hasNames }: Standing,
): Found {
  const { cards, room, sizeClass, hideOrder } = arranging;
  const drawsTrend = cards.some((card) => card.drawsTrend);
  const lines = cards[0]?.lines ?? { display: 0, figure: 0, title: 0, "panel-title": 0 };
  const kept = new Set(cards.flatMap((card) => card.kept));
  const first = firstTrial(heights, sizeClass, kept);
  const trials = trialsOf(first, hideOrder, kept);
  const formsOf = (size: ValueSize, { status }: Trial) =>
    formsAt(cards, size, ({ statusIcon }) =>
      status === "icon" ? figuresWidth - statusIcon : figuresWidth,
    );
  const fits = (trial: Trial, size: ValueSize): boolean =>
    slotsOf(isBeside && trial.shows.has("trend")).every((slots) => {
      const isDrawn = drawsTrend && slots.includes("trend") && trial.shows.has("trend");
      const trend = isDrawn ? leastTrend(arranging, hasNames) : 0;
      return heightOf(slots, trial, heights, lines[size]) + trend <= room.height;
    });
  const allowed = VALUE_SIZES.slice(VALUE_SIZES.indexOf(LARGEST[sizeClass]));
  for (const trial of trials) {
    const sizes = allowed.flatMap((size) => {
      const isShort = formsOf(size, trial);
      return isShort === undefined ? [] : [{ trial, size, isShort, isTight: false }];
    });
    // A part leaves before the value takes the size of a title: that one is only for its width.
    const read = sizes.filter(({ size }) => size !== "panel-title");
    const found = (read.length === 0 ? sizes : read).find(({ size }) => fits(trial, size));
    if (found !== undefined) {
      return found;
    }
  }
  const trial = trials.at(-1) ?? first;
  const isShort = formsOf("panel-title", trial);
  return {
    trial,
    size: "panel-title",
    isShort: isShort ?? cards.map(({ widths }) => widths.short !== undefined),
    isTight: isShort === undefined,
  };
}

/** How the cards of a panel are arranged, all alike. */
export function arrange(arranging: Arranging): Arrangement {
  const { cards, room, around, sizeClass } = arranging;
  const heights = together(cards);
  const drawsTrend = cards.some((card) => card.drawsTrend);
  const cell = { width: room.width + around * 2, height: room.height + around * 2 };
  const isBeside = drawsTrend && sizeClass !== "very_small" && standsBeside(cell);
  const [figuresWidth, beside] = columnsOf(room.width, isBeside);
  const hasNames = sizeClass === "large" || sizeClass === "medium";
  const found = search(arranging, heights, { figuresWidth, isBeside, hasNames });
  const { trial, size, isShort, isTight } = found;
  const hasTrend = trial.shows.has("trend");
  const isWide = beside !== undefined && hasTrend;
  const slots = slotsOf(isWide).find((column) => column.includes("trend")) ?? SLOTS;
  const taken = heightOf(slots, trial, heights, cards[0]?.lines[size] ?? 0) + OVER_TREND;
  const least = LEAST_TREND + (hasNames ? UNDER_NAMED : UNDER_TREND);
  // From edge to edge: to the two sides of the panel, or from the figures to the one at the end.
  const width = isWide ? beside + around : room.width + around * 2;
  const height = Math.max(least, Math.floor(room.height + around - taken));
  return {
    size,
    isShort,
    isTight,
    ...trial,
    ...(hasTrend && drawsTrend ? { trend: { width, height } } : {}),
    hasNames,
    isWide,
  };
}

/** The columns and the rows of a grid of cards. */
export interface GridShape {
  readonly columns: number;
  readonly rows: number;
}

/** How much wider than high a card reads best. */
const BEST_SHAPE = 1.6;

/** The shape of a grid of `count` cards in `room`, with `gap` between them. */
export function gridShape(
  count: number,
  room: Box,
  classOf: (box: Box) => number,
  gap = 0,
): GridShape {
  const shapes = Array.from({ length: count }, (_, index) => {
    const columns = index + 1;
    const rows = Math.ceil(count / columns);
    const width = (room.width - gap * (columns - 1)) / columns;
    const height = (room.height - gap * (rows - 1)) / rows;
    const empty = columns * rows - count;
    const away = Math.abs(Math.log(width / Math.max(height, 1) / BEST_SHAPE));
    return { columns, rows, order: [classOf({ width, height }), empty, away] };
  });
  shapes.sort((one, other) => {
    const at = one.order.findIndex((value, place) => value !== other.order[place]);
    return at < 0 ? 0 : (one.order[at] ?? 0) - (other.order[at] ?? 0);
  });
  const [best = { columns: 1, rows: count }] = shapes;
  return { columns: best.columns, rows: best.rows };
}

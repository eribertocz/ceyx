/**
 * What of a card fits (KPI-1.6, KPI-1.11, KPI-1.12), from what its parts measure and from nothing
 * else: its value steps down through its three sizes and then takes its short form; the other parts
 * leave one at a time, in the order of the author; the value never does. The cards of a grid are
 * arranged together, so that their titles, values and trends align.
 */
import type { Box, SizeClass } from "../../panel/size_class";
import type { HidingPart } from "./options";

/** The sizes of the value, the largest first, by the token of each (DSG-4.2: 40, 28 and 18). */
export const VALUE_SIZES = ["figure", "title", "panel-title"] as const;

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
  "trend",
  "marks",
  "secondary",
  "ranking",
  "note",
  "data_as_of",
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
  /** Whether the trend and what follows it stand beside the figures, not under them. */
  readonly isWide: boolean;
}

/** The least height of the lines of a trend without marks, with points, and with their words. */
const LEAST_TREND: Readonly<Record<MarksShown, number>> = { none: 24, points: 32, named: 48 };

/** The space over the lines of a trend, in CSS px: `space.8`. */
export const OVER_TREND = 8;

/** The largest size the value has in each class: the cards of a row are alike (KPI-1.11). */
const LARGEST: Readonly<Record<SizeClass, ValueSize>> = {
  large: "figure",
  medium: "figure",
  small: "title",
  very_small: "title",
};

/** From this width on, in CSS px, the trend stands beside the figures when there is one. */
const WIDE = 560;

/** The part of the width the figures of a wide card take, and the room between its two columns. */
const FIGURES_PART = 0.42;
export const COLUMN_GAP = 24;

/** The parts of the second column of a wide card. */
const BESIDE: readonly Slot[] = ["trend", "marks", "secondary", "ranking"];

/** What is shown while it is looked for what fits. */
interface Trial {
  readonly shows: ReadonlySet<Slot>;
  readonly hasIcon: boolean;
  readonly status: StatusShown;
  readonly marks: MarksShown;
}

/** The widths of the columns of a card `width` wide. */
export function columnsOf(width: number, hasTrend: boolean): readonly [number, number] | [number] {
  if (width < WIDE || !hasTrend) {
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

/** The height the parts of `trial` take among `slots`, the value in `size`. */
function heightOf(
  slots: readonly Slot[],
  { shows, marks }: Trial,
  heights: Measured["heights"],
  { value, drawsTrend }: { readonly value: number; readonly drawsTrend: boolean },
): number {
  const lines = shows.has("trend") && slots.includes("trend") && drawsTrend;
  return slots
    .filter((slot) => shows.has(slot))
    .reduce(
      (sum, slot) => sum + (slot === "value" ? value : (heights[slot] ?? 0)),
      lines ? LEAST_TREND[marks] + OVER_TREND : 0,
    );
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
  /** The room of each card, in CSS px. */
  readonly room: Box;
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
    marks: isLeast || !own.includes("marks") ? "none" : "named",
  };
}

/** The slots of each column. */
function slotsOf(isWide: boolean): readonly (readonly Slot[])[] {
  return isWide ? [SLOTS.filter((slot) => !BESIDE.includes(slot)), BESIDE] : [SLOTS];
}

/** Finds the first trial and size of the value that fit. */
function search(
  { cards, room, sizeClass, hideOrder }: Arranging,
  heights: Measured["heights"],
  figuresWidth: number,
): Found {
  const isWide = figuresWidth < room.width;
  const drawsTrend = cards.some((card) => card.drawsTrend);
  const lines = cards[0]?.lines ?? { figure: 0, title: 0, "panel-title": 0 };
  const kept = new Set(cards.flatMap((card) => card.kept));
  const first = firstTrial(heights, sizeClass, kept);
  const trials = trialsOf(first, hideOrder, kept);
  const formsOf = (size: ValueSize, { status }: Trial) =>
    formsAt(cards, size, ({ statusIcon }) =>
      status === "icon" ? figuresWidth - statusIcon : figuresWidth,
    );
  const fits = (trial: Trial, size: ValueSize): boolean =>
    slotsOf(isWide && trial.shows.has("trend")).every(
      (slots) => heightOf(slots, trial, heights, { value: lines[size], drawsTrend }) <= room.height,
    );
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
  const { cards, room, sizeClass } = arranging;
  const heights = together(cards);
  const drawsTrend = cards.some((card) => card.drawsTrend);
  const canBeWide = sizeClass !== "very_small" && drawsTrend;
  const [figures, beside] = columnsOf(room.width, canBeWide);
  const { trial, size, isShort, isTight } = search(arranging, heights, figures);
  const isWide = beside !== undefined && trial.shows.has("trend");
  const slots = slotsOf(isWide).find((column) => column.includes("trend")) ?? SLOTS;
  const value = cards[0]?.lines[size] ?? 0;
  const least = LEAST_TREND[trial.marks];
  const taken = heightOf(slots, trial, heights, { value, drawsTrend }) - least;
  const hasLines = trial.shows.has("trend") && drawsTrend;
  return {
    size,
    isShort,
    isTight,
    ...trial,
    ...(hasLines
      ? {
          trend: {
            width: isWide ? beside : room.width,
            height: Math.max(least, Math.floor(room.height - taken)),
          },
        }
      : {}),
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

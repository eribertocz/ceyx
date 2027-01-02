/**
 * The lines of a trend (VIS-5, KPI-1.8, KPI-2.1), drawn by the own engine on the scales and the
 * shapes of D3: from the values and a box it gives the paths and the places of the marks, and from
 * nothing else, so that the same input gives the same bytes (ENG-4.1, VIS-13.2). An area and bars
 * grow from zero, always; a line may not (VIS-2.1). A period without a value keeps its place and is
 * a gap (VIS-5.5).
 */
import { scaleBand, scaleLinear, scalePoint } from "d3-scale";
import { area, curveMonotoneX, line } from "d3-shape";

/** A period of what is drawn. */
export interface DrawnPeriod {
  /** Its value, to place its mark; none when it has none. */
  readonly value?: number | undefined;
  /** Whether it is in progress, and drawn dashed. */
  readonly isInProgress: boolean;
}

/** How it is drawn. */
export type SparklineStyle = "line" | "area" | "bars";

/** The least and the most of a scale. */
export type Extent = readonly [least: number, most: number];

/** The room at each edge of a drawing that holds no mark, in CSS px. */
export interface Around {
  readonly start: number;
  readonly end: number;
  readonly under: number;
}

/** What is drawn, and where. */
export interface SparklineInput {
  readonly periods: readonly DrawnPeriod[];
  readonly style: SparklineStyle;
  readonly width: number;
  readonly height: number;
  /** The room at each edge that holds no mark. */
  readonly around?: Around;
  /** The scale it shares with others; its own when absent (KPI-1.11). */
  readonly extent?: Extent | undefined;
}

/** A bar. */
export interface DrawnBar {
  /** The place of its period. */
  readonly place: number;
  /** Its path, rounded at the end of its value and square at zero (VIS-5.1). */
  readonly path: string;
  /** Whether its period is in progress. */
  readonly isInProgress: boolean;
}

/** The point of a period. */
export interface DrawnPoint {
  readonly x: number;
  /** Its height; none for a period without a value. */
  readonly y?: number;
}

/** The lines of a trend. */
export interface Sparkline {
  /** The line of the periods that ended. */
  readonly line: string;
  /** The line to the period in progress. */
  readonly inProgress: string;
  /** The fill under an area. */
  readonly area: string;
  /**
   * The fill under a line, from it to the bottom of the drawing, and the height it starts at: it tells no
   * amount, as the scale of a line does not start at zero (KPI-2.3).
   */
  readonly soft: string;
  readonly softFrom: number;
  /** The bars. */
  readonly bars: readonly DrawnBar[];
  /** The point of each period. */
  readonly points: readonly DrawnPoint[];
  /** The places of the values with no neighbor, which no line shows (VIS-5.2, VIS-5.6). */
  readonly alone: readonly number[];
  /** The height of zero, when it is drawn: values on both sides of it (VIS-2.9). */
  readonly zero?: number;
}

/** The room a mark and its outline need at each edge, in CSS px. */
const EDGE = 6;

/** The room at the edges of a drawing that says none. */
const NO_ROOM: Around = { start: 0, end: 0, under: 0 };

/** The decimals of a coordinate. */
const DIGITS = 2;

/** The thickness of a bar and the rounding of its end, in CSS px (DSG-5.10). */
const MOST_BAR = 48;
const LEAST_BAR = 4;
const ROUNDING = 4;
const BETWEEN_BARS = 2;

/** `value` with the decimals of a coordinate. */
function coordinate(value: number): number {
  return Number(value.toFixed(DIGITS));
}

/** The least and the most of the values of `periods`; none when it has none. */
export function extentOf(periods: readonly DrawnPeriod[]): Extent | undefined {
  const values = periods.flatMap(({ value }) => value ?? []);
  return values.length === 0 ? undefined : [Math.min(...values), Math.max(...values)];
}

/** The scale of the heights of `input`, whose values are in `extent`. */
function heightsOf({ style, height, periods, extent, around = NO_ROOM }: SparklineInput) {
  const [least, most] = extent ?? extentOf(periods) ?? [0, 0];
  const [from, to] = style === "line" ? [least, most] : [Math.min(0, least), Math.max(0, most)];
  const scale = scaleLinear().domain([from, to]);
  // A mark at the bottom is whole: its room is that of what is under it, or its own.
  const room = [height - Math.max(around.under, EDGE), EDGE];
  const [bottom = 0, top = 0] = room;
  // Values that are all equal are drawn in the middle, and not along an edge.
  return from === to ? scale.range([(bottom + top) / 2, (bottom + top) / 2]) : scale.range(room);
}

/** The places of `points` with a value and without a neighbor that has one. */
function aloneOf(points: readonly DrawnPoint[]): readonly number[] {
  return points.flatMap(({ y }, place) => {
    const hasNeighbor = points[place - 1]?.y !== undefined || points[place + 1]?.y !== undefined;
    return y === undefined || hasNeighbor ? [] : [place];
  });
}

/**
 * The line through `points` in two parts: up to the last period that ended, and from there on. Each
 * command of the path of D3 ends at a point that has a value, in their order.
 */
function lineParts(
  points: readonly DrawnPoint[],
  periods: readonly DrawnPeriod[],
): Pick<Sparkline, "line" | "inProgress"> {
  const whole = line<DrawnPoint>(
    ({ x }) => x,
    ({ y }) => y ?? 0,
  )
    .defined(({ y }) => y !== undefined)
    .curve(curveMonotoneX)
    .digits(DIGITS);
  // A point alone gives `M…Z`, which its own mark shows.
  const commands = (whole([...points]) ?? "").match(/[MCL][^MCLZ]*/gu) ?? [];
  const valued = points.flatMap(({ y }, place) => (y === undefined ? [] : [place]));
  let ended = "";
  let inProgress = "";
  commands.forEach((command, index) => {
    const place = valued[index] ?? 0;
    const before = points[place - 1];
    if (periods[place]?.isInProgress !== true) {
      ended += command;
    } else if (!command.startsWith("M") && before?.y !== undefined) {
      inProgress += `M${String(before.x)},${String(before.y)}${command}`;
    }
  });
  return { line: ended, inProgress };
}

/** The path of a bar from `zero` to `end`, `width` wide from `x`. */
function barPath(x: number, width: number, zero: number, end: number): string {
  const rounding = Math.min(ROUNDING, width / 2, Math.abs(end - zero));
  const inner = coordinate(end + (end < zero ? rounding : -rounding));
  const [left, right] = [coordinate(x), coordinate(x + width)];
  return (
    `M${String(left)},${String(coordinate(zero))}V${String(inner)}` +
    `Q${String(left)},${String(coordinate(end))} ${String(coordinate(left + rounding))},${String(coordinate(end))}` +
    `H${String(coordinate(right - rounding))}` +
    `Q${String(right)},${String(coordinate(end))} ${String(right)},${String(inner)}` +
    `V${String(coordinate(zero))}Z`
  );
}

/** The points and the bars of `input`. */
function barsOf(input: SparklineInput): Pick<Sparkline, "bars" | "points"> {
  const { periods, width, around = NO_ROOM } = input;
  const heights = heightsOf(input);
  const places = scaleBand<number>()
    .domain(periods.map((_, place) => place))
    .range([around.start, width - around.end]);
  const step = places.step();
  const thickness = Math.max(Math.min(step - BETWEEN_BARS, MOST_BAR), Math.min(LEAST_BAR, step));
  const zero = heights(0);
  const points = periods.map(({ value }, place): DrawnPoint => {
    const x = coordinate((places(place) ?? 0) + step / 2);
    return value === undefined ? { x } : { x, y: coordinate(heights(value)) };
  });
  const bars = periods.flatMap(({ value, isInProgress }, place) => {
    const { x = 0, y } = points[place] ?? {};
    return value === undefined || y === undefined
      ? []
      : [{ place, isInProgress, path: barPath(x - thickness / 2, thickness, zero, y) }];
  });
  return { bars, points };
}

/** The point of each period of `input` drawn as a line. */
function pointsOf(input: SparklineInput): readonly DrawnPoint[] {
  const { periods, width, around = NO_ROOM } = input;
  const heights = heightsOf(input);
  const places = scalePoint<number>()
    .domain(periods.map((_, place) => place))
    .range([Math.max(around.start, EDGE), width - Math.max(around.end, EDGE)]);
  return periods.map(({ value }, place) => {
    const x = coordinate(places(place) ?? width / 2);
    return value === undefined ? { x } : { x, y: coordinate(heights(value)) };
  });
}

/** The height of zero of `input`, when its values are on both sides of it. */
function zeroOf(input: SparklineInput): number | undefined {
  const [least, most] = input.extent ?? extentOf(input.periods) ?? [0, 0];
  return least < 0 && (most > 0 || input.style !== "line")
    ? coordinate(heightsOf(input)(0))
    : undefined;
}

/** The fill of an area through `points` down to `zero`. */
function areaPath(points: readonly DrawnPoint[], zero: number): string {
  const fill = area<DrawnPoint>(
    ({ x }) => x,
    zero,
    ({ y }) => y ?? zero,
  )
    .defined(({ y }) => y !== undefined)
    .curve(curveMonotoneX)
    .digits(DIGITS);
  return fill([...points]) ?? "";
}

/** The lines of `input`. */
export function sparkline(input: SparklineInput): Sparkline {
  const zero = zeroOf(input);
  const drawnZero = zero === undefined ? {} : { zero };
  if (input.style === "bars") {
    const none = { line: "", inProgress: "", area: "", soft: "", softFrom: 0, alone: [] };
    return { ...none, ...barsOf(input), ...drawnZero };
  }
  const points = pointsOf(input);
  const isLine = input.style === "line";
  return {
    ...lineParts(points, input.periods),
    area: input.style === "area" ? areaPath(points, coordinate(heightsOf(input)(0))) : "",
    soft: isLine ? areaPath(points, input.height) : "",
    softFrom: isLine ? Math.min(input.height, ...points.flatMap(({ y }) => y ?? [])) : 0,
    bars: [],
    points,
    alone: aloneOf(points),
    ...drawnZero,
  };
}

/** The place of the period nearest to `x` that is within the room of its neighbors. */
export function nearestPlace(points: readonly DrawnPoint[], x: number): number {
  let nearest = 0;
  points.forEach((point, place) => {
    if (Math.abs(point.x - x) < Math.abs((points[nearest]?.x ?? Infinity) - x)) {
      nearest = place;
    }
  });
  return nearest;
}

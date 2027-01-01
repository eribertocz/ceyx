<!--
  The trend of a card (KPI-1.8, KPI-1.20, KPI-2.3), from edge to edge of the panel: a line with a soft fill
  under it, an area or bars, with a point on the latest and, when the author asked, on the lowest and the
  highest; a period in progress drawn dashed; and under its ends, the names of the first period and the last. The pointer, a
  touch and the keys show the value of each period in the detail window (VIS-8, VIS-14.5); it is one tab
  stop, and each move is said once. Its lines are a function of its input alone (`sparkline.ts`).
-->
<script lang="ts">
  import { untrack } from "svelte";

  import { voiceInUse } from "../../../base_components";
  import { markMoves, marksGrow, onMarksShow } from "../../../base_components/movement";
  import type { Writing } from "../../../design_layer";
  import { nearestPlace, sparkline, type Extent } from "../../own/sparkline";
  import DetailWindow from "../../panel/DetailWindow.svelte";
  import type { Box } from "../../panel/size_class";
  import { wordsOf } from "./figures";
  import { UNDER_NAMED, UNDER_TREND, type MarksShown } from "./fit";
  import type { TrendStyle } from "./options";
  import { exactTextOf } from "./details";
  import { numberOf } from "./shown";
  import type { ShownTrend } from "./trend";

  /** The properties of the trend. */
  interface Properties {
    /** What it says. */
    trend: ShownTrend;
    /** The title of its card, which names it. */
    title: string;
    /** The box of its drawing, which reaches the edges of the panel. */
    box: Box;
    /** The space around the parts of its card, where no mark stands. */
    around: number;
    /** Whether it stands beside the figures, and only reaches the edge of its own side. */
    isBeside: boolean;
    /** Whether its ends are named. */
    hasNames: boolean;
    /** How it is drawn. */
    style: TrendStyle;
    /** The scale it shares; its own when absent. */
    extent?: Extent | undefined;
    /** How its marks are shown. */
    marks: MarksShown;
    /** How its figures are written. */
    writing: Writing;
  }

  const {
    trend,
    title,
    box,
    around,
    isBeside,
    hasNames,
    style,
    extent,
    marks,
    writing,
  }: Properties = $props();

  /** How far over the edge of the panel the soft fill has ended, in CSS px. */
  const OVER_EDGE = 4;

  const say = voiceInUse();
  const id = $props.id();
  let drawing: HTMLElement | undefined = $state.raw();
  /** The period whose value is shown, by its place; none while none is asked. */
  let place: number | undefined = $state();

  const lines = $derived(
    sparkline({
      periods: trend.points.map(({ exact, isInProgress }) => ({
        value: exact && numberOf(exact),
        isInProgress,
      })),
      style,
      width: box.width,
      height: box.height,
      around: {
        start: isBeside ? 0 : around,
        end: around,
        under: hasNames ? UNDER_NAMED : UNDER_TREND,
      },
      extent,
    }),
  );
  const base = $derived(lines.zero ?? box.height);
  const first = $derived(trend.points[0]?.period);
  const last = $derived(trend.points.length > 1 ? trend.points.at(-1)?.period : undefined);
  const point = $derived(place === undefined ? undefined : trend.points[place]);
  const drawn = $derived(place === undefined ? undefined : lines.points[place]);

  /** The points drawn: those of the marks, and those no line shows. */
  const points = $derived.by(() => {
    const own = trend.marks === undefined ? [] : [trend.marks.last];
    const both =
      trend.marks === undefined || marks === "none"
        ? []
        : [trend.marks.lowest, trend.marks.highest];
    return [...new Set([...lines.alone, ...both, ...own])].flatMap((at) => {
      const { x, y } = lines.points[at] ?? {};
      return x === undefined || y === undefined
        ? []
        : [{ at, x, y, isLast: at === own[0], isOpen: trend.points[at]?.isInProgress === true }];
    });
  });

  /** What the detail window says of `at`. */
  function valueAt(at: number): string {
    const value = trend.points[at]?.value;
    return value === undefined ? wordsOf(writing, "kpi.no_value") : exactTextOf(value);
  }

  /** Shows the period at `next`, and says it when the keys moved there. */
  function show(next: number, isSaid: boolean): void {
    if (next === place) {
      return;
    }
    place = next;
    const period = trend.points[next]?.period;
    if (isSaid && period !== undefined) {
      say({ key: "kpi.read.value", arguments: { title: period, value: valueAt(next) } });
    }
  }

  function onPointer(event: PointerEvent): void {
    const left = drawing?.getBoundingClientRect().left ?? 0;
    show(nearestPlace(lines.points, event.clientX - left), false);
  }

  /** The place each key goes to, from the one shown or from the last (VIS-14.5). */
  function placeOf(key: string): number | undefined {
    const last = trend.points.length - 1;
    const from = place ?? last;
    const page = Math.max(1, Math.round(trend.points.length / 10));
    const moves: Readonly<Record<string, number>> = {
      ArrowLeft: from - 1,
      ArrowRight: from + 1,
      PageUp: from - page,
      PageDown: from + page,
      Home: 0,
      End: last,
    };
    const next = moves[key];
    return next === undefined ? undefined : Math.min(last, Math.max(0, next));
  }

  function onKey(event: KeyboardEvent): void {
    if (event.key === "Escape" && place !== undefined) {
      event.stopPropagation();
      place = undefined;
      return;
    }
    const next = placeOf(event.key);
    if (next !== undefined && !event.altKey && !event.ctrlKey && !event.metaKey) {
      event.preventDefault();
      show(next, true);
    }
  }

  /** A touch outside closes what a touch showed (VIS-8.5). */
  $effect(() => {
    if (place === undefined) {
      return undefined;
    }
    const outside = (event: PointerEvent): void => {
      if (event.target instanceof Node && drawing?.contains(event.target) !== true) {
        place = undefined;
      }
    };
    addEventListener("pointerdown", outside);
    return () => {
      removeEventListener("pointerdown", outside);
    };
  });

  /** The box of the point shown, in the window of the browser. */
  function beside() {
    const frame = drawing?.getBoundingClientRect();
    if (frame === undefined || drawn === undefined) {
      return undefined;
    }
    const x = frame.left + drawn.x;
    return { left: x, right: x, top: frame.top, bottom: frame.bottom };
  }

  /** The role of a chart and its place among what takes the focus (VIS-14.5). */
  const chart = $derived({
    role: "application",
    tabindex: 0,
    "aria-label": wordsOf(writing, "kpi.read.value", { title, value: trend.caption }),
  });

  /** What a mark is drawn from: its path, and the trend it is of. */
  interface Drawn {
    readonly path: string;
    readonly of: ShownTrend;
  }

  /** A mark goes from its old path to the new one when its data changes, and not when its room does. */
  function moving(mark: Element, drawnNow: Drawn) {
    let before = drawnNow;
    return {
      update: (next: Drawn) => {
        if (next.of !== before.of) {
          markMoves(mark, before.path, next.path);
        }
        before = next;
      },
    };
  }

  /** The marks come in when the trend does, and never again (VIS-12.11). */
  function arriving(marked: Element, how: "grows" | "shows"): void {
    untrack(() => (how === "grows" ? marksGrow(marked) : onMarksShow(marked)));
  }
</script>

<div
  class="kpi-trend-trend"
  {...chart}
  bind:this={drawing}
  style:block-size={`${String(box.height)}px`}
  style:margin-inline={`${String(isBeside ? 0 : -around)}px ${String(-around)}px`}
  onpointermove={onPointer}
  onpointerdown={onPointer}
  onpointerleave={(event) => {
    if (event.pointerType !== "touch") {
      place = undefined;
    }
  }}
  onfocusout={() => (place = undefined)}
  onkeydown={onKey}
>
  <svg
    width={box.width}
    height={box.height}
    viewBox={`0 0 ${String(box.width)} ${String(box.height)}`}
    aria-hidden="true"
    data-part="lines"
  >
    {#if lines.soft !== ""}
      <defs>
        <linearGradient
          id={`${id}-soft`}
          gradientUnits="userSpaceOnUse"
          x1="0"
          x2="0"
          y1={lines.softFrom}
          y2={box.height - OVER_EDGE}
        >
          <stop class="kpi-trend-soft-from" offset="0" />
          <stop class="kpi-trend-soft-to" offset="1" />
        </linearGradient>
      </defs>
    {/if}
    <g class="grows" style:transform-origin={`0 ${String(base)}px`} use:arriving={"grows"}>
      {#if lines.soft !== ""}<path
          class="kpi-trend-soft"
          fill={`url(#${id}-soft)`}
          d={lines.soft}
          use:moving={{ path: lines.soft, of: trend }}
        />{/if}
      {#if lines.area !== ""}<path
          class="kpi-trend-area"
          d={lines.area}
          use:moving={{ path: lines.area, of: trend }}
        />{/if}
      {#each lines.bars as bar (bar.place)}
        <path
          class="kpi-trend-bar"
          data-open={bar.isInProgress ? "" : undefined}
          data-last={bar.place === trend.marks?.last ? "" : undefined}
          d={bar.path}
          use:moving={{ path: bar.path, of: trend }}
        />
      {/each}
      {#if lines.line !== ""}<path
          class="kpi-trend-line"
          d={lines.line}
          use:moving={{ path: lines.line, of: trend }}
        />{/if}
      {#if lines.inProgress !== ""}
        <path
          class="kpi-trend-line"
          data-open=""
          d={lines.inProgress}
          use:moving={{ path: lines.inProgress, of: trend }}
        />
      {/if}
    </g>
    {#if lines.zero !== undefined}
      <line
        class="kpi-trend-zero"
        x1={isBeside ? 0 : around}
        x2={box.width - around}
        y1={lines.zero}
        y2={lines.zero}
      />
    {/if}
    {#if drawn !== undefined}
      <line class="kpi-trend-guide" x1={drawn.x} x2={drawn.x} y1="0" y2={box.height} />
    {/if}
    {#if style !== "bars"}
      <g use:arriving={"shows"}>
        {#each points as { at, x, y, isLast, isOpen } (at)}
          <circle
            class="kpi-trend-point"
            data-last={isLast ? "" : undefined}
            data-open={isOpen ? "" : undefined}
            cx={x}
            cy={y}
            r={isLast ? 4 : 3}
          />
        {/each}
      </g>
    {/if}
    {#if drawn?.y !== undefined}
      <circle class="kpi-trend-point" data-pointed="" cx={drawn.x} cy={drawn.y} r="4" />
    {/if}
  </svg>
  {#if hasNames && first !== undefined}
    <div class="kpi-trend-names" style:margin-inline={`${String(around)}px`} aria-hidden="true">
      <span>{first}</span>
      {#if last !== undefined}<span>{last}</span>{/if}
    </div>
  {/if}
  <DetailWindow
    {id}
    isShown={point !== undefined}
    heading={point?.period ?? ""}
    rows={place === undefined
      ? []
      : [
          {
            name: title,
            value: valueAt(place),
            isMarked: true,
            note: point?.isInProgress === true ? wordsOf(writing, "kpi.in_progress") : undefined,
          },
        ]}
    {beside}
  />
</div>

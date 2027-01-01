/**
 * What the parts of a card measure as they are drawn (KPI-1.6, KPI-1.12): read once, with every part
 * in the page, so that a card of any text, typeface and spacing is arranged by what it takes. Nothing
 * is decided here: that is `fit.ts`.
 */
import type { WrittenNumber } from "../../../design_layer";
import { SLOTS, VALUE_SIZES, type Measured, type Slot, type ValueSize } from "./fit";
import type { ShownCard } from "./shown";

/** The attribute that names the part of an element. */
export const SLOT_ATTRIBUTE = "data-slot";

/** The attribute of what may be cut, such as a name in a line. */
export const CUT_ATTRIBUTE = "data-may-cut";

/** Whether something with a name in one line of `card` is cut. */
export function isCutIn(card: HTMLElement): boolean {
  return [...card.querySelectorAll<HTMLElement>(`[${CUT_ATTRIBUTE}]`)].some(
    (name) => name.scrollWidth > name.clientWidth,
  );
}

/** The heights of the parts of `card`. */
function heightsOf(card: HTMLElement): Measured["heights"] {
  const heights: Partial<Record<Slot, number>> = {};
  for (const slot of SLOTS) {
    const part = card.querySelector<HTMLElement>(`[${SLOT_ATTRIBUTE}="${slot}"]`);
    if (part !== null) {
      // Marks that take two lines have no room for their words.
      const isOver = slot === "marks" && part.scrollWidth > part.clientWidth;
      heights[slot] = isOver ? Infinity : part.getBoundingClientRect().height;
    }
  }
  return heights;
}

/** The parts of `card` that are never hidden to make room: what failed, and what warns (UXQ-7.4). */
function keptOf(card: ShownCard): readonly Slot[] {
  const { comparisons, target, trend, ranking, secondary, hasOtherUnit, dataAsOf } = card;
  const failed = comparisons.flatMap(({ kind }, place) =>
    kind === "missing" ? SLOTS.filter((slot) => slot === `comparison_${String(place + 1)}`) : [],
  );
  const holds: readonly (readonly [Slot, boolean])[] = [
    ["secondary", secondary.some(({ failure }) => failure !== undefined)],
    ["ranking", ranking?.kind === "missing"],
    ["data_as_of", dataAsOf !== undefined],
    ["trend", trend?.kind === "missing"],
    ["target_bar", target?.kind === "missing"],
    ["other_unit", hasOtherUnit],
  ];
  return [...holds.flatMap(([slot, isKept]) => (isKept ? [slot] : [])), ...failed];
}

/** The copies of the value of `card` in each size, put beside it to be measured. */
function copiesOf(value: HTMLElement, texts: readonly WrittenNumber[]): HTMLElement[] {
  return texts.flatMap(({ parts }) =>
    VALUE_SIZES.map((size) => {
      const copy = value.cloneNode(true) as HTMLElement;
      copy.removeAttribute("id");
      copy.dataset["size"] = size;
      copy.setAttribute("aria-hidden", "true");
      copy.style.position = "absolute";
      copy.style.visibility = "hidden";
      copy.style.inlineSize = "max-content";
      const figure = copy.querySelector(".figure");
      const [unit] = copy.querySelectorAll(".unit");
      figure?.replaceChildren(
        ...parts.map(({ kind, text }) => {
          const part =
            kind === "unit" && unit !== undefined
              ? (unit.cloneNode(false) as HTMLElement)
              : document.createElement("span");
          part.textContent = text;
          return part;
        }),
      );
      return copy;
    }),
  );
}

/** One number for each size of the value, in their order. */
function bySize(numbers: readonly number[]): Readonly<Record<ValueSize, number>> {
  const [display = 0, figure = 0, title = 0, smallest = 0] = numbers;
  return { display, figure, title, "panel-title": smallest };
}

/** The room the icon of a status takes beside the value: its size and the space before it. */
const STATUS_ICON = 28;

/** What `card`, drawn as `shown` says with every part in the page, measures. */
export function measureCard(card: HTMLElement, shown: ShownCard): Measured {
  const { value, status, trend } = shown;
  const drawsTrend = trend?.kind === "drawn" && trend.marks !== undefined;
  // The lines of a trend take what is left: their part has no height of its own.
  const heights = { ...heightsOf(card), ...(drawsTrend ? { trend: 0 } : {}) };
  const button = card.querySelector<HTMLElement>("[data-part='value']");
  const figure = value.kind === "figure" ? value.figure : undefined;
  const statusIcon = status === undefined ? 0 : STATUS_ICON;
  const kept = keptOf(shown);
  if (button === null || figure === undefined) {
    const width = button?.offsetWidth ?? 0;
    const height = heights.value ?? 0;
    return {
      heights,
      lines: bySize(VALUE_SIZES.map(() => height)),
      widths: { whole: bySize(VALUE_SIZES.map(() => width)) },
      statusIcon,
      kept,
      drawsTrend,
    };
  }
  const texts = figure.short === undefined ? [figure.whole] : [figure.whole, figure.short];
  const copies = copiesOf(button, texts);
  button.after(...copies);
  const widths = copies.map((copy) => Math.ceil(copy.getBoundingClientRect().width));
  const lines = copies.map((copy) => Math.ceil(copy.getBoundingClientRect().height));
  copies.forEach((copy) => {
    copy.remove();
  });
  const sizes = VALUE_SIZES.length;
  return {
    heights,
    lines: bySize(lines),
    widths: {
      whole: bySize(widths),
      ...(figure.short === undefined ? {} : { short: bySize(widths.slice(sizes)) }),
    },
    statusIcon,
    kept,
    drawsTrend,
  };
}

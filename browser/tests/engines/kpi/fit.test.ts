// Which parts of a card fit and how its value is written (KPI-1.6, KPI-1.11, KPI-1.12, LAY-1.12).
import { describe, expect, test } from "vitest";

import { sizeClassOf } from "../../../src/engines/panel/size_class";
import {
  arrange,
  columnsOf,
  OVER_TREND,
  type Arrangement,
  type Measured,
} from "../../../src/engines/types/kpi/fit";
import { gridShape } from "../../../src/engines/types/kpi/grid_shape";
import { HIDE_ORDER, type HidingPart } from "../../../src/engines/types/kpi/options";

/** The lines of the value in each size, as the design system draws them (DSG-5.10). */
const LINES = { display: 62, figure: 48, title: 34, "panel-title": 23 };

/** The space around the parts of a card, in CSS px. */
const AROUND = 16;

/** A card with every part, whose value is as wide as `whole` at 40 px. */
function card(whole = 200, short = whole / 3): Measured {
  const widths = (width: number) => ({
    display: width * 1.4,
    figure: width,
    title: width * 0.7,
    "panel-title": width * 0.45,
  });
  return {
    heights: {
      title: 24,
      description: 20,
      status: 28,
      comparison_1: 28,
      comparison_2: 28,
      comparison_3: 28,
      target_bar: 40,
      trend: 0,
      marks: 24,
      secondary: 72,
      ranking: 96,
      note: 20,
    },
    lines: LINES,
    widths: { whole: widths(whole), short: widths(short) },
    statusIcon: 28,
    kept: [],
    drawsTrend: true,
  };
}

/** The arrangement of `cards`, each in a content box of `width` by `height`. */
function arranged(
  width: number,
  height: number,
  cards: readonly Measured[] = [card()],
  hideOrder: readonly HidingPart[] = HIDE_ORDER,
): Arrangement {
  const whole = { width: width + 32, height: height + 32 };
  const room = { width, height };
  return arrange({ cards, whole, room, around: AROUND, sizeClass: sizeClassOf(whole), hideOrder });
}

/** The parts of `arrangement` that hide, by the names of the author. */
function hiddenOf({ shows, marks, status, hasIcon }: Arrangement): readonly string[] {
  return HIDE_ORDER.filter((part) => {
    switch (part) {
      case "marks":
        return marks === "none";
      case "status_text":
        return status !== "named";
      case "icon":
        return !hasIcon;
      default:
        return !shows.has(part);
    }
  });
}

describe("the size class of a panel (LAY-1.12)", () => {
  test("lay_1_12_kpi_1_12_it_is_the_highest_whose_width_and_height_it_reaches", () => {
    const classOf = (width: number, height: number) => sizeClassOf({ width, height });
    expect(classOf(640, 320)).toBe("large");
    expect(classOf(639, 320)).toBe("medium");
    expect(classOf(2000, 240)).toBe("medium");
    expect(classOf(240, 144)).toBe("small");
    expect(classOf(239, 1000)).toBe("very_small");
    expect(classOf(1000, 143)).toBe("very_small");
  });
});

describe("the parts that hide (KPI-1.12)", () => {
  test("kpi_1_12_the_test_case_11_they_leave_in_their_order_and_the_value_never_does", () => {
    let before = 0;
    let classBefore = "";
    for (let height = 620; height >= 40; height -= 4) {
      const arrangement = arranged(368, height);
      const hidden = hiddenOf(arrangement);
      const sizeClass = sizeClassOf({ width: 400, height: height + 32 });
      const isVerySmall = sizeClass === "very_small";
      const inOrder = isVerySmall ? hidden : HIDE_ORDER.slice(0, hidden.length);
      expect([height, hidden]).toEqual([height, inOrder]);
      // A small card does not name the ends of its trend, which is room for a part (KPI-1.20).
      expect(hidden.length).toBeGreaterThanOrEqual(sizeClass === classBefore ? before : before - 1);
      classBefore = sizeClass;
      expect(arrangement.shows.has("value")).toBe(true);
      before = hidden.length;
    }
    expect(before).toBe(HIDE_ORDER.length);
  });

  test("kpi_1_12_what_is_shown_takes_no_more_than_the_room_there_is", () => {
    const measured = card();
    for (let height = 112; height <= 620; height += 12) {
      for (const width of [208, 368, 608, 900]) {
        const { shows, size, trend, isWide } = arranged(width, height);
        const columns = isWide ? [["trend", "marks"], undefined] : [undefined];
        for (const only of columns) {
          const others = isWide ? ["trend", "marks"] : [];
          const own = [...shows].filter((slot) =>
            only === undefined ? !others.includes(slot) : only.includes(slot),
          );
          const taken = own.reduce(
            (sum, slot) => sum + (slot === "value" ? LINES[size] : (measured.heights[slot] ?? 0)),
            // The trend crosses the space under the parts, down to the edge.
            own.includes("trend") ? (trend?.height ?? 0) + OVER_TREND - AROUND : 0,
          );
          expect([width, height, taken <= height]).toEqual([width, height, true]);
        }
      }
    }
  });

  test("kpi_1_12_the_author_changes_the_order", () => {
    const first: readonly HidingPart[] = [
      "trend",
      ...HIDE_ORDER.filter((part) => part !== "trend"),
    ];
    const height = 500;
    expect(hiddenOf(arranged(368, height))).toEqual(["note"]);
    expect(hiddenOf(arranged(368, height, [card()], first))).toContain("trend");
    expect(hiddenOf(arranged(368, height, [card()], first))).not.toContain("note");
  });

  test("kpi_1_12_a_very_small_card_has_its_value_and_its_title_when_it_fits", () => {
    expect([...arranged(88, 88, [card(80)]).shows]).toEqual(["title", "value"]);
    expect([...arranged(88, 40, [card(80)]).shows]).toEqual(["value"]);
  });

  test("kpi_2_1_the_trend_takes_the_room_that_is_left_and_stands_beside_when_it_is_wide", () => {
    const alone: Measured = { ...card(), heights: { title: 24, trend: 0 } };
    expect(arranged(208, 200, [alone])).toMatchObject({
      isWide: false,
      trend: { width: 208 + AROUND * 2, height: 200 + AROUND - 24 - 34 - OVER_TREND },
    });
    const [figures = 0, beside = 0] = columnsOf(900, true);
    expect(figures + beside).toBeLessThan(900);
    expect(arranged(900, 200, [alone])).toMatchObject({
      isWide: true,
      trend: { width: beside + AROUND, height: 200 + AROUND - OVER_TREND },
    });
  });
});

describe("what is never hidden to make room (UXQ-7.4)", () => {
  test("kpi_1_12_kpi_1_18_a_part_that_failed_leaves_after_every_other", () => {
    const failed: Measured = { ...card(), kept: ["trend"], drawsTrend: false };
    expect(arranged(208, 112, [failed]).shows.has("trend")).toBe(true);
    expect(arranged(88, 80, [failed]).shows.has("trend")).toBe(true);
    expect([...arranged(88, 30, [{ ...failed, widths: card(80).widths }]).shows]).toEqual([
      "value",
    ]);
  });
});

describe("the value (KPI-1.6)", () => {
  test("kpi_1_6_the_test_case_9_it_steps_down_and_then_takes_its_short_form", () => {
    const valueAt = (whole: number, short: number) => {
      const { size, isShort } = arranged(408, 300, [
        { ...card(whole * 2.04, short * 2.04), drawsTrend: false },
      ]);
      return [size, isShort[0]];
    };
    expect(valueAt(200, 90)).toEqual(["figure", false]);
    expect(valueAt(260, 90)).toEqual(["title", false]);
    expect(valueAt(420, 90)).toEqual(["panel-title", false]);
    expect(valueAt(460, 90)).toEqual(["figure", true]);
    expect(valueAt(900, 260)).toEqual(["title", true]);
  });

  test("kpi_1_6_a_part_leaves_before_the_value_gets_as_small_as_a_title", () => {
    const { size } = arranged(368, 130);
    expect(size).not.toBe("panel-title");
  });

  test("kpi_1_6_the_icon_of_a_status_without_its_text_keeps_its_place_beside_the_value", () => {
    const { size, status } = arranged(208, 112, [card(280)]);
    expect([size, status]).toEqual(["panel-title", "icon"]);
  });
});

describe("a grid of cards (KPI-1.11, KPI-1.13)", () => {
  test("kpi_1_11_every_card_has_the_same_parts_size_and_trend", () => {
    const short: Measured = { ...card(80), heights: { title: 24, comparison_1: 28, trend: 0 } };
    const tall: Measured = { ...card(260), heights: { title: 44, comparison_1: 48, trend: 0 } };
    const together = arranged(208, 220, [short, tall]);
    expect(together.size).toBe("title");
    expect(together.trend?.height).toBe(220 + AROUND - 44 - 34 - 48 - OVER_TREND);
    expect(together.isShort).toEqual([false, false]);
  });

  test("kpi_1_6_kpi_1_11_only_the_card_whose_value_does_not_fit_takes_its_short_form", () => {
    expect(arranged(200, 300, [card(100), card(900, 150)]).isShort).toEqual([false, true]);
  });

  test("kpi_1_13_a_grid_takes_the_shape_that_gives_its_cards_the_most_room", () => {
    const rank = (box: { width: number; height: number }) =>
      ["large", "medium", "small", "very_small"].indexOf(sizeClassOf(box));
    expect(gridShape(4, { width: 1200, height: 200 }, rank)).toEqual({ columns: 4, rows: 1 });
    expect(gridShape(4, { width: 600, height: 400 }, rank)).toEqual({ columns: 2, rows: 2 });
    expect(gridShape(3, { width: 300, height: 600 }, rank)).toEqual({ columns: 1, rows: 3 });
    expect(gridShape(1, { width: 300, height: 600 }, rank)).toEqual({ columns: 1, rows: 1 });
  });
});

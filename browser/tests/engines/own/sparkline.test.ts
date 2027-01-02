// The lines of a trend (VIS-2.1, VIS-2.9, VIS-5, KPI-1.8, KPI-2.1), drawn from their input alone.
import { describe, expect, test } from "vitest";

import {
  extentOf,
  nearestPlace,
  sparkline,
  type DrawnPeriod,
  type SparklineStyle,
} from "../../../src/engines/own/sparkline";

/** The periods of `values`; the last in progress when `isOpen`. */
function periods(values: readonly (number | undefined)[], isOpen = false): readonly DrawnPeriod[] {
  return values.map((value, place) => ({
    value,
    isInProgress: isOpen && place === values.length - 1,
  }));
}

/** The lines of `values` in a box of 200 by 60. */
function drawn(
  values: readonly (number | undefined)[],
  style: SparklineStyle = "line",
  isOpen = false,
) {
  return sparkline({ periods: periods(values, isOpen), style, width: 200, height: 60 });
}

/** Every number of the paths of `lines`. */
function numbersOf(...paths: readonly string[]): readonly number[] {
  return paths.flatMap((path) => (path.match(/-?\d+(?:\.\d+)?/gu) ?? []).map(Number));
}

describe("the line of a trend", () => {
  test("vis_13_2_kpi_2_1_the_same_input_gives_the_same_bytes", () => {
    const values = [5120400, 3610200, 3702900, 4812360];
    expect(JSON.stringify(drawn(values))).toBe(JSON.stringify(drawn(values)));
    expect(drawn([1, 3, 2]).line).toBe("M6,54C37.33,30,68.67,6,100,6C131.33,6,162.67,18,194,30");
  });

  test("vis_2_1_a_line_uses_its_room_and_an_area_starts_at_zero", () => {
    const heights = (style: SparklineStyle) => drawn([100, 110], style).points.map(({ y }) => y);
    expect(heights("line")).toEqual([54, 6]);
    expect(heights("area")[1]).toBe(6);
    expect(heights("area")[0]).toBeLessThan(12);
    expect(drawn([100, 110], "area").area).toMatch(/L194,54/u);
  });

  test("kpi_1_8_vis_5_5_a_period_in_progress_is_a_line_of_its_own", () => {
    const { line, inProgress, points } = drawn([1, 3, 2, 2.5], "line", true);
    expect(line.match(/[MC]/gu)).toEqual(["M", "C", "C"]);
    expect(inProgress.startsWith(`M${String(points[2]?.x)},${String(points[2]?.y)}C`)).toBe(true);
    expect(line + inProgress.slice(inProgress.indexOf("C"))).toBe(drawn([1, 3, 2, 2.5]).line);
    expect(drawn([1, 3, 2, 2.5]).inProgress).toBe("");
  });

  test("vis_5_5_vis_2_8_a_period_without_a_value_is_a_gap_and_keeps_its_place", () => {
    const { line, points } = drawn([1, 2, undefined, 2, 1]);
    expect(line.match(/M/gu)).toHaveLength(2);
    expect(points[2]).toEqual({ x: 100 });
    expect(points[3]?.x).toBe(147);
  });

  test("vis_5_2_vis_5_6_a_value_without_neighbors_is_a_point", () => {
    expect(drawn([5]).alone).toEqual([0]);
    expect(drawn([5]).points).toEqual([{ x: 100, y: 30 }]);
    expect(drawn([1, undefined, 2, undefined, 3, 4]).alone).toEqual([0, 2]);
    expect(drawn([undefined, undefined])).toMatchObject({ line: "", alone: [] });
  });

  test("uxq_3_2_equal_values_are_a_line_in_the_middle_and_far_ones_stay_in_the_box", () => {
    expect(drawn([7, 7, 7]).points.map(({ y }) => y)).toEqual([30, 30, 30]);
    const { line } = drawn([0.000001, 5, 1_000_000, -3]);
    for (const number of numbersOf(line)) {
      expect(number >= 0 && number <= 200).toBe(true);
    }
  });

  test("kpi_1_11_a_shared_scale_places_equal_values_at_one_height", () => {
    const shared = (values: readonly number[]) =>
      sparkline({
        periods: periods(values),
        style: "line",
        width: 200,
        height: 60,
        extent: [0, 10],
      }).points.map(({ y }) => y);
    expect(shared([5, 6])[0]).toBe(shared([5, 10])[0]);
    expect(extentOf(periods([3, undefined, -1]))).toEqual([-1, 3]);
    expect(extentOf([])).toBeUndefined();
  });
});

describe("the bars of a trend", () => {
  test("vis_2_1_vis_2_9_bars_grow_from_zero_in_both_directions", () => {
    const { bars, zero } = drawn([10, -10], "bars");
    expect(zero).toBe(30);
    expect(bars.map(({ path }) => path.split("V")[0])).toEqual(["M26,30", "M126,30"]);
    expect(drawn([10, 20], "bars").zero).toBeUndefined();
    expect(drawn([10, 20], "bars").bars[0]?.path.startsWith("M26,54V")).toBe(true);
  });

  test("vis_5_1_vis_5_5_a_bar_has_its_thickness_and_says_whether_it_is_in_progress", () => {
    const { bars } = drawn([1, 2, 3], "bars", true);
    expect(bars.map(({ isInProgress }) => isInProgress)).toEqual([false, false, true]);
    const widths = (count: number) => {
      const [bar] = drawn(
        Array.from({ length: count }, () => 1),
        "bars",
      ).bars;
      const numbers = numbersOf(bar?.path ?? "");
      // `M<left>,<zero>V<…>Q<4 numbers>H<…>Q<right>,…`
      return Math.round((numbers[8] ?? 0) - (numbers[0] ?? 0));
    };
    expect(widths(2)).toBe(48);
    expect(widths(60)).toBeLessThanOrEqual(4);
  });
});

test("vis_8_4_the_nearest_period_answers", () => {
  const { points } = drawn([1, 2, 3, 4, 5]);
  expect([-50, 6, 70, 100, 900].map((x) => nearestPlace(points, x))).toEqual([0, 0, 1, 2, 4]);
});

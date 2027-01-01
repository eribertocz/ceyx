// @vitest-environment jsdom
// The style of the card (KPI-2.2 to KPI-2.4) and what it brought to the size of the value, the names of the
// comparisons, the ends of the trend and the description (KPI-1.6, KPI-1.10, KPI-1.20, KPI-1.23).
import { cleanup, render } from "@testing-library/svelte";
import { afterEach, describe, expect, test } from "vitest";

import type { PanelState } from "../../../src/chart_format";
import {
  THEMES,
  TOKENS_DOCUMENT,
  brandColors,
  contrastRatio,
  leastContrast,
  type Theme,
} from "../../../src/design_layer";
import { piecesOf } from "../../../src/engines/panel/pieces";
import type { KpiCard, KpiData, KpiOptions } from "../../../src/engines/types/kpi";
import {
  NOVEMBER,
  compared,
  salesCard,
  wholeCard,
} from "../../../src/engines/types/kpi/sheet_cards";
import { tokenValue } from "../../design_layer/token-value";
import { layOut } from "./laid_out";
import Speaking from "./Speaking.svelte";
import { ENGLISH, IN_ENGLISH, SPANISH, figure, plain, read, shown } from "./support";

let undo = (): void => undefined;

afterEach(() => {
  cleanup();
  undo();
});

/** Draws a panel of `box` in `state` with `options`; its element. */
function draw(
  state: PanelState<KpiData>,
  options: Partial<KpiOptions> = {},
  box = { width: 420, height: 440 },
): HTMLElement {
  undo();
  undo = layOut(box);
  const acts = {
    onRetry: () => undefined,
    onCancel: () => undefined,
    onRemoveFilter: () => undefined,
    onChoose: () => undefined,
    onUpdate: () => undefined,
  };
  const { container } = render(Speaking, {
    props: { state, title: "Net sales", formats: "en-GB", acts, options, onSaid: () => undefined },
  });
  const panel = container.querySelector<HTMLElement>("[data-panel-state]");
  if (panel === null) {
    throw new Error("no panel was drawn");
  }
  return panel;
}

/** A panel with the card `card`, ready. */
function ready(card: KpiCard = salesCard(IN_ENGLISH)): PanelState<KpiData> {
  return { kind: "ready", data: { cards: [card] } };
}

/** The text of `element` with plain spaces. */
function textOf(element: Element | null): string {
  return (element?.textContent ?? "").replaceAll(/\s+/gu, " ").trim();
}

const HIGHLIGHTED = { background: "highlighted" } as const;

describe("the background (KPI-2.2)", () => {
  /** The surface of a highlighted panel in `state`, and whether it has its light. */
  function surfaceOf(state: PanelState<KpiData>): readonly [string, boolean] {
    const panel = draw(state, HIGHLIGHTED);
    const surface = panel.dataset["surface"] ?? "plain";
    return [surface, panel.querySelector("[data-part='light']") !== null];
  }

  test("kpi_2_2_the_test_case_26_only_figures_or_their_shape_are_highlighted", () => {
    const data = { cards: [salesCard(IN_ENGLISH)] } as const;
    const town = { id: "town", name: "Town", value: "Potosí" };
    expect(surfaceOf({ kind: "first_load" })).toEqual(["deep", true]);
    expect(surfaceOf({ kind: "ready", data })).toEqual(["deep", true]);
    expect(surfaceOf({ kind: "updating", data })).toEqual(["deep", false]);
    expect(surfaceOf({ kind: "partial", data })).toEqual(["deep", true]);
    expect(surfaceOf({ kind: "error", failure: { kind: "no_connection" } })).toEqual([
      "plain",
      false,
    ]);
    expect(surfaceOf({ kind: "no_results", filters: [town] })).toEqual(["plain", false]);
    expect(surfaceOf({ kind: "waiting_for_filter", filter: town })).toEqual(["plain", false]);
  });

  test("kpi_2_2_the_light_ends_where_the_trend_starts_and_changes_side_with_it", () => {
    const lightOf = (box: { width: number; height: number }) => {
      const panel = draw(ready(), HIGHLIGHTED, box);
      const light = panel.querySelector<HTMLElement>("[data-part='light']");
      const trend = Number(panel.querySelector("[data-part='lines']")?.getAttribute("height"));
      const { side } = light?.dataset ?? {};
      return { side, block: light?.style.blockSize, trend };
    };
    const under = lightOf({ width: 420, height: 440 });
    expect(under).toMatchObject({ side: "end", block: `${String(440 - under.trend)}px` });
    expect(lightOf({ width: 640, height: 200 })).toMatchObject({ side: "start", block: "100%" });
    expect(draw(ready()).querySelector("[data-part='light']")).toBeNull();
  });

  /** The color `role` of `theme`, the one of `brand` when it has it. */
  function colorOf(theme: Theme, role: string, brand?: readonly string[]): string {
    const own = brand && brandColors(brand).get(theme)?.get(role);
    return own ?? tokenValue(TOKENS_DOCUMENT[theme].color[role])?.hex ?? "";
  }

  /** `part` of `over` on `under`, as `color-mix` gives it in sRGB. */
  function mixed(over: string, under: string, part: number): string {
    const channel = (color: string, at: number) => parseInt(color.slice(at, at + 2), 16);
    return `#${[1, 3, 5]
      .map((at) => Math.round(channel(over, at) * part + channel(under, at) * (1 - part)))
      .map((value) => value.toString(16).padStart(2, "0"))
      .join("")}`;
  }

  /** Four invented brands, each of another hue, whose pairs pass as DSG-2.5 asks. */
  const brands = [
    "#fef2f2 #fee2e2 #fecaca #fca5a5 #f87171 #dc2626 #b91c1c #991b1b #7f1d1d",
    "#f0fdf4 #dcfce7 #bbf7d0 #86efac #4ade80 #15803d #166534 #14532d #052e16",
    "#f0fdfa #ccfbf1 #99f6e4 #5eead4 #2dd4bf #0f766e #115e59 #134e4a #042f2e",
    "#faf5ff #f3e8ff #e9d5ff #d8b4fe #c084fc #7e22ce #6b21a8 #581c87 #3b0764",
  ].map((scale) => scale.split(" "));

  test("kpi_2_2_the_test_case_25_every_text_and_mark_has_its_contrast_in_each_theme_and_brand", () => {
    for (const theme of THEMES) {
      for (const brand of [undefined, ...brands]) {
        const [ink, surface, glow] = ["hero-text", "hero-surface", "hero-glow"].map((role) =>
          colorOf(theme, role, brand),
        ) as [string, string, string];
        const text = leastContrast("text", theme);
        const mark = leastContrast("mark", theme);
        const ratio = (one: string, other: string) => contrastRatio(one, other) ?? 0;
        // All of it on the surface and on its light, and while new figures are awaited.
        expect(ratio(ink, surface)).toBeGreaterThanOrEqual(text);
        expect(ratio(ink, glow)).toBeGreaterThanOrEqual(text);
        expect(ratio(mixed(ink, surface, 0.7), surface)).toBeGreaterThanOrEqual(4.5);
        // The text of a chip that is neither good nor bad, and the bars that are not the last.
        expect(ratio(ink, mixed(ink, surface, 0.18))).toBeGreaterThanOrEqual(4.5);
        expect(ratio(mixed(ink, surface, 0.6), surface)).toBeGreaterThanOrEqual(mark);
        // In high contrast there is no light: its two ends are equal.
        expect(glow === surface).toBe(theme.startsWith("high-contrast"));
      }
    }
  });

  test("kpi_2_2_the_test_case_27_a_good_and_a_bad_change_are_the_chips_of_a_plain_card", () => {
    const card = wholeCard(IN_ENGLISH);
    const chipsOf = (options: Partial<KpiOptions>) =>
      [
        ...draw(ready(card), options, { width: 420, height: 820 }).querySelectorAll<HTMLElement>(
          ".kpi-comparison-change, .kpi-card-pill",
        ),
      ].map((chip) => [chip.className, chip.dataset["tone"], chip.dataset["status"], textOf(chip)]);
    expect(chipsOf(HIGHLIGHTED)).toEqual(chipsOf({}));
    expect(chipsOf({}).map(([, tone, status]) => tone ?? status)).toEqual([
      "warning",
      "positive",
      "negative",
    ]);
  });
});

describe("the trend (KPI-2.3, KPI-1.20)", () => {
  test("kpi_2_3_the_test_case_28_one_point_on_the_last_value_and_what_is_under_each_style", () => {
    for (const background of ["plain", "highlighted"] as const) {
      const drawn = (["line", "area", "bars"] as const).map((trendStyle) => {
        const panel = draw(ready(), { trendStyle, background });
        const points = [...panel.querySelectorAll<SVGElement>(".kpi-trend-point")];
        const last = [...panel.querySelectorAll(".kpi-trend-bar")].map((bar) =>
          bar.hasAttribute("data-last"),
        );
        return {
          points: points.map((point) => point.hasAttribute("data-last")),
          soft: panel.querySelectorAll(".kpi-trend-soft").length,
          area: panel.querySelectorAll(".kpi-trend-area").length,
          last,
        };
      });
      expect(drawn).toEqual([
        { points: [true], soft: 1, area: 0, last: [] },
        { points: [true], soft: 0, area: 1, last: [] },
        { points: [], soft: 0, area: 0, last: [...Array<boolean>(11).fill(false), true] },
      ]);
    }
  });

  test("kpi_2_1_kpi_2_4_the_lowest_and_the_highest_come_with_their_option_and_their_figures", () => {
    const panel = draw(ready(), { showsTrendMarks: true });
    expect(panel.querySelectorAll(".kpi-trend-point")).toHaveLength(3);
    expect(textOf(panel.querySelector("[data-slot='marks']"))).toBe(
      "Lowest 3.6 MHighest 5.1 MLatest 4.8 M",
    );
  });

  test("kpi_2_3_the_test_case_29_it_stands_under_the_figures_or_beside_them_in_a_low_card", () => {
    const widthIn = (box: { width: number; height: number }) => {
      const panel = draw(ready(), {}, box);
      const wide = panel.querySelector(".kpi-card-figures")?.hasAttribute("data-wide");
      return [wide, Number(panel.querySelector("[data-part='lines']")?.getAttribute("width"))];
    };
    expect(widthIn({ width: 640, height: 360 })).toEqual([false, 640]);
    const [isWide, width] = widthIn({ width: 640, height: 200 });
    expect(isWide).toBe(true);
    expect(width).toBeLessThan(640 * 0.6);
    expect(widthIn({ width: 559, height: 200 })[0]).toBe(false);
    expect(widthIn({ width: 640, height: 240 })[0]).toBe(false);
  });

  test("kpi_1_20_the_test_case_13_its_ends_are_named_but_in_a_small_card", () => {
    const namesIn = (box: { width: number; height: number }) =>
      textOf(draw(ready(), {}, box).querySelector(".kpi-trend-names"));
    expect(namesIn({ width: 640, height: 360 })).toBe("Dec 2025 Nov 2026");
    expect(namesIn({ width: 400, height: 280 })).toBe("Dec 2025 Nov 2026");
    expect(namesIn({ width: 280, height: 236 })).toBe("");
    const panel = draw(ready());
    expect(textOf(panel.querySelector("[role='tooltip'][id$='-detail']"))).toContain(
      "last 12 months",
    );
  });
});

describe("the least that says it (KPI-2.4)", () => {
  test("kpi_2_4_the_test_case_30_title_value_change_with_its_label_and_line_and_nothing_else", () => {
    const panel = draw(ready({ ...salesCard(IN_ENGLISH), description: "What was sold" }));
    const slots = [...panel.querySelectorAll<HTMLElement>("[data-slot]")];
    expect(slots.map(({ dataset }) => dataset["slot"])).toEqual(["title", "value", "comparison_1"]);
    expect(textOf(panel.querySelector("[data-slot='comparison_1']"))).toBe("+8.4% vs October");
    expect(panel.querySelector(".kpi-trend-line")).not.toBeNull();
  });

  test("kpi_1_23_the_test_case_24_the_description_is_in_the_detail_window_until_it_is_asked", () => {
    const card = { ...salesCard(IN_ENGLISH), description: "What was sold" };
    const placesOf = (options: Partial<KpiOptions>) => {
      const panel = draw(ready(card), options);
      const value = panel.querySelector("[data-part='value']");
      return [
        textOf(panel.querySelector("[data-slot='description']")),
        textOf(panel.querySelector("[id$='-detail']")).includes("What was sold"),
        value?.getAttribute("aria-label")?.includes("What was sold"),
      ];
    };
    expect(placesOf({})).toEqual(["", true, true]);
    expect(placesOf({ showsDescription: true })).toEqual(["What was sold", false, true]);
  });
});

describe("the size of the value (KPI-1.6)", () => {
  test("kpi_1_6_the_test_case_23_it_is_the_largest_in_a_panel_that_is_the_face_of_its_dashboard", () => {
    const sizeIn = (box: { width: number; height: number }) =>
      draw(ready(), {}, box).querySelector<HTMLElement>("[data-part='value']")?.dataset["size"];
    expect(sizeIn({ width: 608, height: 488 })).toBe("display");
    expect(sizeIn({ width: 480, height: 320 })).toBe("display");
    expect(sizeIn({ width: 479, height: 320 })).toBe("figure");
    expect(sizeIn({ width: 480, height: 319 })).toBe("figure");
    expect(sizeIn({ width: 280, height: 236 })).toBe("title");
  });
});

describe("a comparison with one whole period (KPI-1.10)", () => {
  /** How the value of `now` calls its comparison with `range`. */
  function called(now: KpiCard["range"], range: { from: string; to: string }, writing = ENGLISH) {
    const card: KpiCard = {
      ...salesCard(IN_ENGLISH),
      ...(now === undefined ? {} : { range: now }),
      comparisons: [
        compared({ figure: figure("10") }, { kind: "in_progress" }, { show: [], range }),
      ],
    };
    const [comparison] = shown(card, writing).comparisons;
    return comparison?.kind === "answered" ? plain(comparison.label) : undefined;
  }

  test("kpi_1_10_the_test_case_22_it_has_the_name_of_its_period", () => {
    const october = { from: "2026-10-01", to: "2026-10-31" };
    const lastYear = { from: "2025-11-01", to: "2025-11-30" };
    expect(called(NOVEMBER, october)).toBe("vs October");
    expect(called(NOVEMBER, october, SPANISH)).toBe("frente a octubre");
    expect(called(NOVEMBER, lastYear)).toBe("vs November 2025");
    expect(called(NOVEMBER, lastYear, SPANISH)).toBe("frente a noviembre de 2025");
    const december = { from: "2026-12-01", to: "2026-12-08" };
    expect(called(december, { from: "2026-11-01", to: "2026-11-08" })).toBe(
      "vs previous period 1–8 Nov",
    );
  });

  test("kpi_1_10_a_week_a_quarter_and_a_year_are_periods_and_any_other_range_is_not", () => {
    expect(called(NOVEMBER, { from: "2026-10-26", to: "2026-11-01" })).toBe("vs W44 2026");
    expect(called(NOVEMBER, { from: "2026-07-01", to: "2026-09-30" })).toBe("vs Q3 2026");
    expect(called(NOVEMBER, { from: "2025-01-01", to: "2025-12-31" })).toBe("vs 2025");
    expect(called(NOVEMBER, { from: "2024-02-01", to: "2024-02-29" })).toBe("vs February 2024");
    for (const [from, to] of [
      ["2026-10-27", "2026-11-02"],
      ["2026-02-01", "2026-04-30"],
      ["2026-10-01", "2026-10-30"],
      ["2024-02-01", "2024-02-28"],
      ["2026-09-01", "2026-10-31"],
    ] as const) {
      expect(called(NOVEMBER, { from, to })).toContain("vs previous period");
    }
  });

  test("kpi_1_10_kpi_1_22_its_dates_and_its_value_are_in_the_detail_window", () => {
    const panel = draw(ready());
    const detail = textOf(panel.querySelector("[id$='-detail']"));
    expect(detail).toContain("vs October1 – 31 Oct 2026");
    expect(detail).toContain("4,439,450.00");
    expect(read(salesCard(IN_ENGLISH)).sentence).toContain("Up 8.4% vs October.");
  });
});

describe("a range of dates in a text", () => {
  test("kpi_1_10_a_range_is_one_piece_and_what_is_around_it_another", () => {
    const wholeOf = (text: string, ranges: readonly string[]) =>
      piecesOf(text, ranges).map((piece) => [piece.text, piece.isWhole]);
    expect(wholeOf("Dec 1 – 8 against Nov 1 – 8", ["Dec 1 – 8", "Nov 1 – 8"])).toEqual([
      ["Dec 1 – 8", true],
      [" against ", false],
      ["Nov 1 – 8", true],
    ]);
    expect(wholeOf("vs October", [])).toEqual([["vs October", false]]);
    expect(wholeOf("vs October", ["Nov 1 – 8", ""])).toEqual([["vs October", false]]);
  });
});

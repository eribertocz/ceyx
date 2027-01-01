// @vitest-environment jsdom
// The KPI card in the page: its eight states and what is done in each (KPI-1.18, DSH-6.11), what is
// read of it (KPI-1.14), its trend by the keys (VIS-14.5), its copy (KPI-1.22) and its whole sheet
// (UXQ-3.1), a function of its data alone (ENG-4.1).
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";

import { sheetOf, type KpiSheetPanel } from "./sheet";
import type { PanelState } from "../../../src/chart_format";
import { signOf, type Decimal } from "../../../src/design_layer";
import type { KpiData } from "../../../src/engines/types/kpi";
import { PANEL_TYPES, isPanelType } from "../../../src/engines";
import { salesCard, wholeCard } from "../../../src/engines/types/kpi/sheet_cards";
import { layOut } from "./laid_out";
import Speaking from "./Speaking.svelte";
import { IN_ENGLISH, figure } from "./support";

let undo = (): void => undefined;

beforeEach(() => {
  undo = layOut({ width: 420, height: 700 });
});

afterEach(() => {
  cleanup();
  undo();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

const DATA: KpiData = { cards: [wholeCard(IN_ENGLISH)] };

/** Whether `whole` is `one` and `other` together, exactly. */
function isSum(whole: Decimal, one: Decimal, other: Decimal): boolean {
  const scale = Math.max(whole.scale, one.scale, other.scale);
  const at = (value: Decimal): bigint => value.digits * 10n ** BigInt(scale - value.scale);
  return at(whole) === at(one) + at(other);
}

/** The acts of a panel, each heard. */
function heard() {
  return {
    onRetry: vi.fn<() => void>(),
    onCancel: vi.fn<() => void>(),
    onRemoveFilter: vi.fn<(id: string) => void>(),
    onChoose: vi.fn<(id: string) => void>(),
    onUpdate: vi.fn<() => void>(),
  };
}

/** Draws a panel in `state`: its element, and what was heard and said. */
function draw(state: PanelState<KpiData>, rest: Partial<KpiSheetPanel> = {}) {
  const acts = heard();
  const said: string[] = [];
  const drawn = render(Speaking, {
    props: {
      state,
      title: "Net sales",
      formats: "en-GB",
      acts,
      ...rest,
      onSaid: (text) => said.push(text),
    },
  });
  const panel = drawn.container.querySelector<HTMLElement>("[data-panel-state]");
  if (panel === null) {
    throw new Error("no panel was drawn");
  }
  return { ...drawn, acts, said, panel };
}

/** Presses the button `name` of `panel`. */
async function press(panel: HTMLElement, name: string | RegExp): Promise<void> {
  await fireEvent.click(within(panel).getByRole("button", { name }));
}

const FAILURE = { kind: "code", code: "CYX_ADM_CALL_TIMEOUT", requestId: "0193a1b2-7c3d" } as const;

describe("the eight states (KPI-1.18)", () => {
  test("kpi_1_18_a_first_load_is_a_shape_that_says_what_it_loads", () => {
    const { panel } = draw({ kind: "first_load" });
    expect(panel.getAttribute("aria-busy")).toBe("true");
    expect(panel.textContent).toContain('Loading "Net sales"');
    expect(panel.querySelectorAll(".ceyx-skeleton")).toHaveLength(4);
  });

  test("kpi_1_18_updating_keeps_the_figures_dimmed_and_offers_to_cancel_after_a_while", async () => {
    const { panel, acts } = draw({ kind: "updating", data: DATA, waitedSeconds: 12 });
    expect(panel.querySelector("[data-card][data-dimmed]")).not.toBeNull();
    expect(panel.textContent).toContain("Waiting for 12 seconds");
    await press(panel, "Cancel the request");
    expect(acts.onCancel).toHaveBeenCalledOnce();
    cleanup();
    expect(draw({ kind: "updating", data: DATA }).panel.textContent).not.toContain("Waiting");
  });

  test("kpi_1_18_no_results_has_the_filters_and_one_way_out_and_is_never_zero", async () => {
    const filters = [
      { id: "a", name: "Year", value: "2026" },
      { id: "b", name: "Town", value: "Potosí" },
    ];
    const { panel, acts } = draw({ kind: "no_results", filters });
    expect(panel.textContent).toContain("No data with these filters");
    expect(panel.textContent).toContain("Town: Potosí");
    expect(within(panel).getAllByRole("button")).toHaveLength(1);
    await press(panel, 'Remove the filter "Town"');
    expect(acts.onRemoveFilter).toHaveBeenCalledWith("b");
    cleanup();
    const none = draw({ kind: "no_results", filters: [] }).panel;
    expect(none.textContent).toContain("There is no data for this figure yet");
    cleanup();
    const own = draw({ kind: "no_results", filters: [], text: "Nothing was sold" }).panel;
    expect(own.textContent).toContain("Nothing was sold");
  });

  test("kpi_1_18_a_filter_without_a_value_is_chosen_from_the_panel", async () => {
    const { panel, acts } = draw({
      kind: "waiting_for_filter",
      filter: { id: "town", name: "Town" },
    });
    expect(panel.textContent).toContain('Choose "Town" to see this panel');
    await press(panel, "Choose");
    expect(acts.onChoose).toHaveBeenCalledWith("town");
  });

  test("kpi_1_18_the_test_case_17_a_failed_trend_is_replaced_by_its_reason_and_retry", async () => {
    const card = { ...wholeCard(IN_ENGLISH), trend: { ok: false, failure: FAILURE } } as const;
    const { panel, acts } = draw({ kind: "partial", data: { cards: [card] } });
    expect(panel.textContent).toContain("The trend could not be obtained");
    expect(panel.textContent).toContain("This took longer than allowed.");
    expect(panel.textContent).toContain("4,812,360");
    await press(panel, "Retry");
    expect(acts.onRetry).toHaveBeenCalledOnce();
  });

  test("kpi_1_18_every_part_that_failed_says_which_one_it_is", () => {
    const failed = { ok: false, failure: { kind: "no_connection" } } as const;
    const whole = wholeCard(IN_ENGLISH);
    const card = {
      ...whole,
      value: failed,
      comparisons:
        whole.comparisons?.map((comparison) => ({ ...comparison, answer: failed })) ?? [],
      target: failed,
      ranking: failed,
      secondary: [{ name: "Units", answer: failed }],
    };
    const { panel } = draw({ kind: "partial", data: { cards: [card] } });
    for (const part of ["value", "comparison", "target", "ranking"]) {
      expect(panel.textContent).toContain(`The ${part} could not be obtained`);
    }
    expect(panel.textContent).toContain("A secondary value could not be obtained");
    expect(panel.textContent).toContain("The connection was lost.");
  });

  test("kpi_1_18_uxq_7_4_figures_that_are_not_current_say_from_when_they_are", async () => {
    for (const reason of ["publication_gone", "model_changed", "past_only"] as const) {
      const { panel, acts } = draw({ kind: "not_current", data: DATA, reason });
      expect(panel.textContent).toContain("Not current");
      expect(panel.textContent).toContain("Data as of 1 Dec 2026, 05:40.");
      expect(panel.textContent).toContain("These figures stay until you update.");
      expect(within(panel).getByRole("button", { name: /Data as of 1 Dec 2026/u })).toBeDefined();
      await press(panel, "Update");
      expect(acts.onUpdate).toHaveBeenCalledOnce();
      cleanup();
    }
  });

  test("kpi_1_18_dsh_6_4_an_error_says_what_happened_what_to_do_and_its_identifier", async () => {
    const { panel, acts } = draw({ kind: "error", failure: FAILURE });
    expect(panel.textContent).toContain("This took longer than allowed.");
    expect(panel.textContent).toContain("Try again in a moment.");
    expect(panel.textContent).toContain("0193a1b2");
    await press(panel, "Retry");
    expect(acts.onRetry).toHaveBeenCalledOnce();
    cleanup();
    const cancelled = draw({ kind: "error", failure: { kind: "cancelled" } }).panel;
    expect(cancelled.textContent).toContain("You cancelled this request.");
    cleanup();
    const later = draw({ kind: "error", failure: { kind: "code", code: "ACC_NEW" } }).panel;
    expect(later.textContent).toContain("Something failed.");
  });
});

/** What a screen reader finds in `element`: the names of its controls and its texts not hidden. */
function readOf(element: HTMLElement): string {
  const copy = element.cloneNode(true) as HTMLElement;
  copy.querySelectorAll("[aria-hidden='true'], [hidden]").forEach((hidden) => hidden.remove());
  copy.querySelectorAll("[aria-label]").forEach((named) => {
    named.textContent = named.getAttribute("aria-label");
  });
  return (copy.textContent ?? "").replaceAll(/\s+/gu, " ");
}

describe("the icons of the figures (UXQ-5.6, UXQ-6.2)", () => {
  test("uxq_5_6_uxq_6_2_the_first_panel_makes_them_ready_and_lets_them_go", async () => {
    const asked: HTMLImageElement[] = [];
    vi.stubGlobal("requestIdleCallback", (next: () => void) => setTimeout(next));
    vi.stubGlobal("Image", function picture() {
      const element = document.createElement("img");
      asked.push(element);
      return element;
    });
    const { unmount } = draw({ kind: "first_load" });
    // The second panel of a page asks for none of them again.
    draw({ kind: "first_load" });
    await waitFor(() => expect(asked).toHaveLength(1));
    asked[0]?.dispatchEvent(new Event("load"));
    await waitFor(() => expect(asked).toHaveLength(2));
    unmount();
    asked[1]?.dispatchEvent(new Event("load"));
    await new Promise((next) => setTimeout(next, 20));
    expect(asked).toHaveLength(2);
  });
});

describe("the card in the page", () => {
  test("kpi_1_14_the_sentence_is_read_once_and_no_figure_of_it_twice", () => {
    const { panel } = draw({ kind: "ready", data: DATA });
    const read = readOf(panel);
    expect(read.split("Up 8.4% vs October")).toHaveLength(2);
    expect(read.split("Trend over 12 months")).toHaveLength(2);
    expect(read.split("New customers: 2,318.")).toHaveLength(2);
    expect(read.split("4,812,360")).toHaveLength(3);
  });

  test("kpi_1_7_a_card_without_a_value_shows_a_dash_and_says_no_value", () => {
    const card = {
      id: "c",
      title: "Sales",
      value: { ok: true, part: { figure: figure(null) } },
    } as const;
    const { panel } = draw({ kind: "ready", data: { cards: [card] } });
    expect(panel.querySelector("[data-part='value']")?.textContent).toMatch(/—\s*no value/u);
  });

  test("kpi_1_7_a_part_without_a_value_shows_a_dash_and_says_no_value", () => {
    const none = { figure: figure(null), unit: "USD" } as const;
    const card = {
      ...salesCard(IN_ENGLISH),
      target: {
        ok: true,
        part: { value: { kind: "metric", figure: none }, percentage: "no_basis" },
      },
      secondary: [{ name: "Units", answer: { ok: true, part: none } }],
      ranking: { ok: true, part: [{ name: "Centro", value: none }] },
    } as const;
    const { panel } = draw({ kind: "ready", data: { cards: [card] } });
    const textOf = (slot: string) =>
      panel.querySelector(`[data-slot='${slot}']`)?.textContent?.replaceAll(/\s+/gu, " ").trim();
    expect(textOf("target_bar")).toBe("vs target — no value");
    expect(textOf("secondary")).toBe("Units — no value");
    expect(textOf("ranking")).toBe("Centro — no value");
    expect(panel.querySelector(".kpi-target-bar")).toBeNull();
  });

  test("kpi_1_3_a_target_without_a_percentage_shows_why_in_its_place", () => {
    const value = { kind: "metric", figure: { figure: figure("5"), unit: "USD" } } as const;
    const card = {
      ...salesCard(IN_ENGLISH),
      target: { ok: true, part: { value, percentage: "overflow" } },
    } as const;
    const { panel } = draw({ kind: "ready", data: { cards: [card] } });
    expect(panel.querySelector(".kpi-target-percentage")?.textContent?.trim()).toBe(
      "The change is too large to calculate",
    );
  });

  test("kpi_1_9_a_figure_changes_at_once_and_no_number_between_is_shown", async () => {
    const { panel, rerender } = draw({ kind: "ready", data: { cards: [salesCard(IN_ENGLISH)] } });
    const card = {
      ...salesCard(IN_ENGLISH),
      value: { ok: true, part: { figure: figure("12.00"), unit: "USD" } },
    } as const;
    await rerender({ state: { kind: "ready", data: { cards: [card] } } });
    expect(panel.querySelector("[data-part='value'] .figure")?.textContent?.trim()).toMatch(
      /^USD\s12\.00$/u,
    );
  });

  test("kpi_1_22_a_second_press_of_the_keys_before_the_focus_is_in_the_menu_copies", async () => {
    const write = vi.fn<(items: unknown) => Promise<void>>(async () => undefined);
    vi.stubGlobal("navigator", { clipboard: { write } });
    vi.stubGlobal("ClipboardItem", class {});
    const { panel, said } = draw({ kind: "ready", data: DATA });
    const value = panel.querySelector<HTMLElement>("[data-part='value']") as HTMLElement;
    await fireEvent.click(value, { detail: 0 });
    // Nothing is chosen from a menu that is not seen yet.
    await fireEvent.click(value, { detail: 0 });
    expect(write).not.toHaveBeenCalled();
    await fireEvent.click(value, { detail: 0 });
    await screen.findByRole("menuitem", { name: "Copy value" });
    await fireEvent.click(value, { detail: 0 });
    expect(write).toHaveBeenCalledOnce();
    await waitFor(() => expect(said).toEqual(["Copied"]));
    expect(value.getAttribute("aria-expanded")).toBe("false");
    // The pointer on the button closes the menu, as it always does.
    await fireEvent.click(value, { detail: 1 });
    await screen.findByRole("menuitem", { name: "Copy value" });
    await fireEvent.click(value, { detail: 1 });
    expect(write).toHaveBeenCalledOnce();
  });

  test("kpi_1_22_the_exact_value_shows_on_the_pointer_and_the_focus_and_escape_closes_it", async () => {
    vi.useFakeTimers();
    const { panel } = draw({ kind: "ready", data: DATA });
    const value = panel.querySelector<HTMLElement>("[data-part='value']");
    const detail = panel.querySelector<HTMLElement>("[role='tooltip'][id$='-detail']");
    expect(detail?.hidden).toBe(true);
    await fireEvent.focusIn(value as HTMLElement);
    await vi.advanceTimersByTimeAsync(400);
    expect(detail?.hidden).toBe(false);
    expect(detail?.textContent).toContain("96.2472%");
    expect(value?.getAttribute("aria-describedby")).toBe(detail?.id);
    await fireEvent.keyDown(window, { key: "Escape" });
    expect(detail?.hidden).toBe(true);
    await fireEvent.focusOut(value as HTMLElement);
    await fireEvent.pointerOver(panel.querySelector("[data-exact]") as HTMLElement);
    await vi.advanceTimersByTimeAsync(400);
    expect(detail?.hidden).toBe(false);
    await fireEvent.pointerOver(panel);
    await fireEvent.pointerLeave(panel.querySelector("[role='presentation']") as HTMLElement);
    expect(detail?.hidden).toBe(true);
  });

  test("kpi_1_22_dsg_4_6_the_menu_copies_the_two_forms_and_the_press_copies_nothing", async () => {
    const write = vi.fn<(items: readonly { data: Record<string, Blob> }[]) => Promise<void>>(() =>
      Promise.resolve(),
    );
    vi.stubGlobal("navigator", { clipboard: { write } });
    vi.stubGlobal(
      "ClipboardItem",
      class {
        constructor(readonly data: Record<string, Blob>) {}
      },
    );
    const { panel, said } = draw({ kind: "ready", data: DATA });
    await fireEvent.click(panel.querySelector("[data-part='value']") as HTMLElement);
    const item = await waitFor(() => screen.getByRole("menuitem", { name: "Copy value" }));
    expect(write).not.toHaveBeenCalled();
    await fireEvent.click(item);
    await waitFor(() => {
      expect(said).toEqual(["Copied"]);
    });
    const [[{ data } = { data: {} }] = []] = write.mock.calls[0] ?? [];
    expect(await data["text/plain"]?.text()).toBe("4812360.00");
    expect((await data["text/html"]?.text())?.replaceAll(/\s/gu, " ")).toBe("USD 4,812,360");
  });

  test("vis_14_5_kpi_2_1_the_keys_move_along_the_trend_and_each_move_is_said_once", async () => {
    const { panel, said } = draw({ kind: "ready", data: { cards: [salesCard(IN_ENGLISH)] } });
    const trend = within(panel).getByRole("application", { name: /last 12 months/u });
    for (const key of ["ArrowLeft", "Home", "ArrowLeft", "PageDown", "End", "x"]) {
      await fireEvent.keyDown(trend, { key });
    }
    expect(said.map((text) => text.replaceAll(/\s/gu, " "))).toEqual([
      "Oct 2026: USD 4,439,450.00.",
      "Dec 2025: USD 5,120,400.00.",
      "Jan 2026: USD 3,610,200.00.",
      "Nov 2026: USD 4,812,360.00.",
    ]);
    const detail = trend.querySelector<HTMLElement>("[role='tooltip']");
    expect(detail?.hidden).toBe(false);
    await fireEvent.keyDown(trend, { key: "Escape" });
    expect(detail?.hidden).toBe(true);
    await fireEvent.pointerMove(trend, { clientX: 6 });
    expect(detail?.textContent).toContain("Dec 2025");
    await fireEvent.pointerDown(document.body);
    expect(detail?.hidden).toBe(true);
  });
});

describe("the sheet (UXQ-3.1)", () => {
  test("uxq_3_5_the_catalog_loads_each_type_and_knows_no_other", async () => {
    expect(isPanelType("kpi")).toBe(true);
    expect(isPanelType("gauge")).toBe(false);
    expect((await PANEL_TYPES.kpi()).Panel).toBeDefined();
  });

  test.each(
    (["en", "es"] as const).flatMap((language) =>
      sheetOf(language).map((section) => ({ language, name: section.name, section })),
    ),
  )("uxq_3_1_uxq_3_2_kpi_1_13_every_panel_of_$name_is_drawn_in_$language", ({ section }) => {
    for (const { name, box, properties } of section.panels) {
      undo();
      undo = layOut(box);
      const { panel } = draw(properties.state, properties);
      const cards = "data" in properties.state ? properties.state.data.cards.length : 0;
      expect([name, panel.querySelectorAll("[data-card]").length]).toEqual([name, cards]);
      cleanup();
    }
  });

  test("uxq_3_2_the_figures_of_the_sheet_add_up", () => {
    const cards = sheetOf("en").flatMap(({ panels }) =>
      panels.flatMap(({ properties: { state } }) => ("data" in state ? state.data.cards : [])),
    );
    const wrong = cards.flatMap(({ title, value, comparisons = [] }) =>
      comparisons.flatMap(({ answer }) => {
        const now = value.ok ? value.part.figure.exact : undefined;
        if (!answer.ok || answer.part.change.kind !== "calculated" || now === undefined) {
          return [];
        }
        const before = answer.part.value.figure.exact;
        const { difference, percentage } = answer.part.change;
        const more = typeof difference === "string" ? undefined : difference.exact;
        const isZero = before !== undefined && signOf(before) === 0;
        const isWrong =
          (before !== undefined && more !== undefined && !isSum(now, before, more)) ||
          isZero !== (percentage === "no_basis" && before !== undefined);
        return isWrong ? [title] : [];
      }),
    );
    expect(wrong).toEqual([]);
  });

  test("uxq_3_4_without_an_option_every_state_and_size_class_is_in_the_sheet", () => {
    const names = sheetOf("en").map(({ name }) => name);
    for (const state of [
      "first_load",
      "updating",
      "ready",
      "no_results",
      "waiting_for_filter",
      "partial",
      "not_current",
      "error",
    ]) {
      const section = sheetOf("en").find(({ name }) => name === `state_${state}`);
      expect([state, section?.panels.map(({ name }) => name)]).toEqual([
        state,
        ["large", "medium", "small", "very_small"].flatMap((size) => [size, `${size}_highlighted`]),
      ]);
    }
    expect(names).toContain("hard_data");
  });

  test("kpi_2_1_eng_4_1_the_same_input_gives_the_same_bytes_whatever_the_machine", () => {
    const linesOf = (): string => {
      const { panel } = draw({ kind: "ready", data: DATA });
      const lines = panel.querySelector("[data-part='lines']")?.outerHTML ?? "";
      // What names the fill is unique in a page, and says nothing of what is drawn.
      const drawn = lines.replaceAll(/[\w-]+-soft\b/gu, "soft");
      const text = panel.querySelector("[data-part='value']")?.getAttribute("aria-label") ?? "";
      cleanup();
      return drawn + text;
    };
    const first = linesOf();
    expect(first).toContain("<path");
    vi.useFakeTimers({ now: new Date("2031-05-06T00:00:00Z") });
    vi.stubGlobal("navigator", { language: "ar-EG", languages: ["ar-EG"] });
    vi.stubEnv("TZ", "Pacific/Kiritimati");
    expect(linesOf()).toBe(first);
    vi.unstubAllEnvs();
  });
});

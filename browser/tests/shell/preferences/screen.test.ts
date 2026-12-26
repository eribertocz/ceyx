// @vitest-environment jsdom
// The Preferences screen drawn by the root of the Shell at `/preferences` (NAV-14): its order of
// headings and controls and the card of the person (NAV-14.2, navigation-preferences test cases 2
// and 3), its rows (NAV-14.3), the saving of a change and its failure (NAV-14.4, test cases 4 and
// 5), the sessions (NAV-14.5, test case 6), the index (NAV-14.6, test case 7), the column and its
// cards (NAV-14.1), its headings and landmarks (NAV-6.6, navigation test case 35) and the focus
// after a session is ended (DSG-5.8, design-system test case 25).
import { cleanup, fireEvent, waitFor, within } from "@testing-library/svelte";
import { tick } from "svelte";
import { afterEach, assert, describe, expect, test, vi } from "vitest";

import "../../base_components/resize_observer";
import { chooseIn } from "../../base_components/select";
import { catalogOf } from "../../../src/texts";
import { SESSIONS, type DrawnScreen, drawPreferences, handleOf, personState } from "./screen";

afterEach(() => {
  vi.restoreAllMocks();
  cleanup();
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

const SPANISH = catalogOf("es").texts;

/** The polite live region of the screen (NAV-6.9). */
function liveRegion(view: DrawnScreen["view"]): HTMLElement {
  const region = view.getByRole("main").querySelector<HTMLElement>('[aria-live="polite"]');
  if (region === null) {
    throw new Error("the screen has no live region");
  }
  return region;
}

/** The rows of the sessions of the screen drawn in `view`, once listed. */
async function sessionRows(view: DrawnScreen["view"]): Promise<HTMLElement[]> {
  const card = view.getByRole("heading", { name: "Your sessions" }).closest("section");
  if (card === null) {
    return [];
  }
  return within(card as HTMLElement).findAllByRole("listitem");
}

/** The names of the controls of `main`, in document order. */
function controlNames(main: HTMLElement): string[] {
  return [...main.querySelectorAll('[role="radiogroup"], [role="combobox"], button')].flatMap(
    (control) => {
      const label = control.getAttribute("aria-labelledby");
      const named = label === null ? null : document.getElementById(label.split(" ")[0] ?? "");
      const name = (named?.textContent ?? control.textContent ?? "").trim();
      return name === "" ? [] : [name];
    },
  );
}

describe("the order of the screen (NAV-14.2, navigation-preferences test case 2)", () => {
  test("nav_14_2_one_h1_three_h2_and_the_controls_in_order", async () => {
    const { view } = await drawPreferences();
    const main = view.getByRole("main");
    await waitFor(() =>
      expect(within(main).getAllByRole("button", { name: "End session" })).toHaveLength(2),
    );
    const headings = within(main).getAllByRole("heading");
    expect(headings.map((heading) => [heading.tagName, heading.textContent?.trim()])).toEqual([
      ["H1", "Preferences"],
      ["H2", "Language and formats"],
      ["H2", "Appearance"],
      ["H2", "Your sessions"],
    ]);
    expect(
      within(main).getByText("Your choices follow you on every device and apply at once."),
    ).toBeTruthy();
    const names = controlNames(main).filter((name) => !name.startsWith("Close"));
    expect(names.slice(0, 6)).toEqual([
      "Language",
      "Number and date formats",
      "Theme",
      "High contrast",
      "Reduce motion",
      "Density",
    ]);
    expect(names.slice(6)).toEqual(["End session", "End session"]);
  });

  test("nav_14_2_the_person_card_shows_the_initials_the_name_and_the_email", async () => {
    const { view } = await drawPreferences();
    const main = view.getByRole("main");
    expect(within(main).getByText("MR")).toBeTruthy();
    expect(within(main).getByText("Mariana Rojas")).toBeTruthy();
    expect(within(main).getByText("mariana.rojas@andina.example")).toBeTruthy();
  });

  test("nav_14_2_without_a_name_the_email_alone", async () => {
    const { view } = await drawPreferences({
      state: personState({}, { email: "solo@andina.example" }),
    });
    const main = view.getByRole("main");
    expect(within(main).getByText("solo@andina.example")).toBeTruthy();
    expect(within(main).queryByText("MR")).toBeNull();
  });

  test("nav_14_2_without_a_name_and_without_an_email_no_card_of_the_person", async () => {
    const { view } = await drawPreferences({ state: personState({}, {}) });
    const cards = view.getByRole("main").querySelectorAll("section");
    expect(cards).toHaveLength(3);
  });

  test("nav_14_2_the_languages_are_each_written_in_their_own_language_and_lang", async () => {
    const { view } = await drawPreferences();
    const group = view.getByRole("radiogroup", { name: "Language" });
    expect(within(group).getByText("English").closest("[lang]")?.getAttribute("lang")).toBe("en");
    expect(within(group).getByText("Español").closest("[lang]")?.getAttribute("lang")).toBe("es");
  });

  test("nav_14_2_the_formats_example_follows_the_chosen_format", async () => {
    const { view } = await drawPreferences({ state: personState({ formats: "es-ES" }) });
    expect(view.getByText("Example: 1.234.567,89 · 18/12/2026")).toBeTruthy();
  });

  test("nav_14_2_the_theme_is_a_radiogroup_of_three_previews_with_the_chosen_one_checked", async () => {
    const { view } = await drawPreferences({ state: personState({ theme: "dark" }) });
    const group = view.getByRole("radiogroup", { name: "Theme" });
    const radios = within(group).getAllByRole("radio");
    expect(radios.map((radio) => radio.closest("label")?.textContent?.trim())).toEqual([
      "Light",
      "Dark",
      "As the system",
    ]);
    expect(radios.map((radio) => (radio as HTMLInputElement).checked)).toEqual([
      false,
      true,
      false,
    ]);
    expect(radios[1]?.closest("label")?.querySelector('[data-icon="check"]')).not.toBeNull();
  });

  test("nav_14_2_each_theme_name_has_its_icon_sun_moon_and_monitor", async () => {
    const { view } = await drawPreferences();
    const radios = within(view.getByRole("radiogroup", { name: "Theme" })).getAllByRole("radio");
    expect(
      radios.map((radio) =>
        radio.closest("label")?.querySelector(".text [data-icon]")?.getAttribute("data-icon"),
      ),
    ).toEqual(["sun", "moon", "monitor"]);
  });
});

describe("the rows (NAV-14.3)", () => {
  test("nav_14_3_from_640_px_the_control_is_at_the_end_of_the_row", async () => {
    const { view } = await drawPreferences({ width: 640 });
    const rows = view.getByRole("main").querySelectorAll(".row");
    expect(rows.length).toBe(5);
    expect([...rows].every((row) => !row.hasAttribute("data-stacked"))).toBe(true);
  });

  test("nav_14_3_under_640_px_each_control_is_under_its_label", async () => {
    const { view } = await drawPreferences({ width: 390 });
    const rows = view.getByRole("main").querySelectorAll(".row");
    expect([...rows].every((row) => row.hasAttribute("data-stacked"))).toBe(true);
  });
});

describe("saving a change (NAV-14.4, navigation-preferences test cases 4 and 5)", () => {
  test("nav_14_4_language_changed_to_espanol_redraws_the_screen_in_spanish_without_a_reload", async () => {
    const { view, editor, writes } = await drawPreferences();
    const banner = view.getByRole("banner");
    await fireEvent.click(view.getByText("Español"));
    await tick();
    expect(writes.at(-1)).toEqual({ preferences: { language: "es" } });
    const main = view.getByRole("main");
    expect(within(main).getByRole("heading", { level: 1 }).textContent).toBe(
      SPANISH["screen.preferences"],
    );
    expect(view.getByRole("banner")).toBe(banner);
    const region = liveRegion(view);
    expect(region.textContent?.trim()).toBe("");
    editor.held(personState({ language: "es" }));
    await tick();
    expect(region.textContent?.trim()).toBe(SPANISH["preferences.saved"]);
    expect(within(region).getAllByText(SPANISH["preferences.saved"])).toHaveLength(1);
    expect(main.querySelector(".ceyx-head .ceyx-chip")?.textContent?.trim()).toBe(
      SPANISH["preferences.saved"],
    );
    editor.held(personState({ language: "es" }));
    await tick();
    expect(within(region).getAllByText(SPANISH["preferences.saved"])).toHaveLength(1);
  });

  test("nav_14_4_saved_stays_until_the_next_change", async () => {
    const { view, editor } = await drawPreferences();
    await fireEvent.click(
      within(view.getByRole("radiogroup", { name: "Theme" })).getAllByRole(
        "radio",
      )[1] as HTMLElement,
    );
    editor.held(personState({ theme: "dark" }));
    await tick();
    expect(view.getByRole("main").querySelector(".ceyx-head .ceyx-chip")?.textContent?.trim()).toBe(
      "Saved",
    );
    await fireEvent.click(
      within(view.getByRole("radiogroup", { name: "Theme" })).getAllByRole(
        "radio",
      )[0] as HTMLElement,
    );
    await tick();
    expect(view.getByRole("main").querySelector(".ceyx-head .ceyx-chip")).toBeNull();
  });

  test("nav_14_4_a_change_the_server_refuses_is_undone_with_an_error_notice_in_its_card", async () => {
    const { view, editor } = await drawPreferences({ state: personState({ theme: "light" }) });
    const theme = view.getByRole("radiogroup", { name: "Theme" });
    await fireEvent.click(within(theme).getAllByRole("radio")[1] as HTMLElement);
    await tick();
    expect((within(theme).getAllByRole("radio")[1] as HTMLInputElement).checked).toBe(true);
    editor.failed({ kind: "unreachable" });
    await tick();
    expect((within(theme).getAllByRole("radio")[0] as HTMLInputElement).checked).toBe(true);
    const card = theme.closest("section");
    expect(card).not.toBeNull();
    assert(card !== null);
    const notice = within(card).getByText(
      "The connection was lost. Ceyx tries again when it returns.",
    );
    expect(notice.closest('[data-component="notice"]')?.getAttribute("data-tone")).toBe("negative");
    expect(view.getByRole("main").querySelector(".ceyx-head .ceyx-chip")).toBeNull();
    expect(liveRegion(view).textContent?.trim()).toBe(
      "The connection was lost. Ceyx tries again when it returns.",
    );
  });
});

describe("the sessions (NAV-14.5, navigation-preferences test case 6)", () => {
  test("nav_14_5_one_row_per_session_the_current_marked_this_device_without_a_button", async () => {
    const { view } = await drawPreferences();
    const rows = await sessionRows(view);
    expect(rows).toHaveLength(3);
    expect(within(rows[0] as HTMLElement).getByText("Computer")).toBeTruthy();
    expect(within(rows[0] as HTMLElement).getByText("This device")).toBeTruthy();
    expect(within(rows[0] as HTMLElement).queryByRole("button")).toBeNull();
    expect(within(rows[1] as HTMLElement).getByText("Phone")).toBeTruthy();
    expect(within(rows[1] as HTMLElement).getByText(/^Started /u)).toBeTruthy();
    expect(within(rows[1] as HTMLElement).getByText(/^Last used /u)).toBeTruthy();
    expect(within(rows[2] as HTMLElement).getByText("Tablet")).toBeTruthy();
  });

  test("nav_14_5_each_row_has_the_icon_of_its_device_kind", async () => {
    const { view } = await drawPreferences();
    const rows = await sessionRows(view);
    expect(
      rows.map((row) => row.querySelector(".device [data-icon]")?.getAttribute("data-icon")),
    ).toEqual(["monitor", "smartphone", "tablet"]);
  });

  test("nav_14_5_a_session_of_an_unknown_device_kind_has_no_icon", async () => {
    const unknown = { ...(SESSIONS[2] as (typeof SESSIONS)[number]), device: "unknown" as const };
    const { view } = await drawPreferences({ sessions: [unknown] });
    const rows = await sessionRows(view);
    expect(within(rows[0] as HTMLElement).getByText("Unknown device")).toBeTruthy();
    expect(rows[0]?.querySelector(".device [data-icon]")).toBeNull();
  });

  test("nav_14_5_end_session_on_the_phone_leaves_session_ended_in_its_place", async () => {
    const { view, ended } = await drawPreferences();
    const rows = await sessionRows(view);
    const phone = rows[1] as HTMLElement;
    await fireEvent.click(within(phone).getByRole("button", { name: "End session" }));
    await waitFor(() => expect(within(phone).getByText("Session ended")).toBeTruthy());
    expect(within(phone).queryByRole("button")).toBeNull();
    expect(ended).toEqual([handleOf("b")]);
    expect(within(rows[0] as HTMLElement).queryByRole("button")).toBeNull();
  });
});

describe("the index (NAV-14.6, navigation-preferences test case 7)", () => {
  test("nav_14_6_from_1024_px_a_navigation_named_sections_links_to_the_three_h2", async () => {
    const { view } = await drawPreferences({ width: 1024 });
    const index = view.getByRole("navigation", { name: "Sections" });
    const links = within(index).getAllByRole("link");
    expect(links.map((link) => [link.textContent?.trim(), link.getAttribute("href")])).toEqual([
      ["Language and formats", "#preferences-language"],
      ["Appearance", "#preferences-appearance"],
      ["Your sessions", "#preferences-sessions"],
    ]);
    for (const link of links) {
      const target = document.getElementById((link.getAttribute("href") ?? "").slice(1));
      expect(target?.tagName).toBe("H2");
    }
    expect(links.map((link) => link.getAttribute("aria-current"))).toEqual(["true", null, null]);
  });

  test("nav_14_6_nav_14_3_at_390_px_no_index_and_each_control_under_its_label", async () => {
    const { view } = await drawPreferences({ width: 390 });
    expect(view.queryByRole("navigation", { name: "Sections" })).toBeNull();
    expect(
      [...view.getByRole("main").querySelectorAll(".row")].every((row) =>
        row.hasAttribute("data-stacked"),
      ),
    ).toBe(true);
  });
});

describe("the look of the screen (NAV-14.1)", () => {
  test("nav_14_1_the_screen_is_inside_the_frame_with_its_cards_in_one_column", async () => {
    const { view } = await drawPreferences({ width: 1440 });
    const main = view.getByRole("main");
    const column = main.querySelector(".column");
    expect(column).not.toBeNull();
    expect(column?.querySelectorAll(":scope > section")).toHaveLength(4);
    expect(view.getByRole("banner")).toBeTruthy();
  });
});

describe("headings and landmarks (NAV-6.6, navigation test case 35)", () => {
  test("nav_6_6_the_preferences_screen_has_one_h1_no_skipped_level_banner_navigation_main", async () => {
    const { view } = await drawPreferences({ width: 1024 });
    const levels = view.getAllByRole("heading").map((heading) => Number(heading.tagName.slice(1)));
    expect(levels.filter((level) => level === 1)).toHaveLength(1);
    expect(
      levels.every((level, index) => index === 0 || level <= (levels[index - 1] ?? 0) + 1),
    ).toBe(true);
    expect(view.getAllByRole("banner")).toHaveLength(1);
    expect(view.getAllByRole("main")).toHaveLength(1);
    expect(view.getAllByRole("navigation").length).toBeGreaterThanOrEqual(1);
  });
});

describe("the focus after a session is ended (DSG-5.8, design-system test case 25)", () => {
  test("dsg_5_8_ending_the_focused_last_session_moves_the_focus_to_the_session_before_it", async () => {
    const { view } = await drawPreferences();
    const rows = await sessionRows(view);
    const last = rows[2] as HTMLElement;
    const button = within(last).getByRole("button", { name: "End session" });
    button.focus();
    await fireEvent.click(button);
    await waitFor(() => expect(within(last).getByText("Session ended")).toBeTruthy());
    expect(document.activeElement).toBe(
      within(rows[1] as HTMLElement).getByRole("button", { name: "End session" }),
    );
  });

  test("dsg_5_8_the_sessions_of_the_test_are_this_device_and_two_others", async () => {
    expect(SESSIONS.filter((session) => session.current)).toHaveLength(1);
  });
});

describe("every control of the screen saves its preference (NAV-14.2, NAV-14.4)", () => {
  test("nav_14_4_high_contrast_reduced_motion_and_density_are_saved_when_chosen", async () => {
    const { view, writes } = await drawPreferences({ state: personState({ density: "compact" }) });
    await fireEvent.click(
      within(view.getByRole("radiogroup", { name: "High contrast" })).getByText("On"),
    );
    await fireEvent.click(
      within(view.getByRole("radiogroup", { name: "Reduce motion" })).getByText("On"),
    );
    await fireEvent.click(
      within(view.getByRole("radiogroup", { name: "Density" })).getByText("As the dashboard"),
    );
    expect(writes).toEqual([
      { preferences: { density: "compact", high_contrast: "on" } },
      { preferences: { density: "compact", high_contrast: "on", reduced_motion: "on" } },
      { preferences: { high_contrast: "on", reduced_motion: "on" } },
    ]);
  });

  test("nav_14_4_the_formats_locale_is_saved_when_chosen", async () => {
    const { view, writes } = await drawPreferences();
    const formats = view.getByRole("combobox", { name: "Number and date formats" });
    await chooseIn(formats, "Spanish (Spain)");
    await tick();
    expect(writes).toEqual([{ preferences: { formats: "es-ES" } }]);
    expect(view.getByText("Example: 1.234.567,89 · 18/12/2026")).toBeTruthy();
  });

  test("nav_14_4_the_error_notice_of_each_card_closes", async () => {
    const { view, editor } = await drawPreferences({ ending: { kind: "unreachable" } });
    for (const card of ["Language and formats", "Appearance"] as const) {
      const section = view.getByRole("heading", { name: card }).closest("section");
      const choice = card === "Appearance" ? "Dark" : "Español";
      assert(section !== null);
      await fireEvent.click(within(section as HTMLElement).getAllByText(choice)[0] as HTMLElement);
      editor.failed({ kind: "unreachable" });
      await tick();
      const close = within(section as HTMLElement).getByRole("button", { name: /Close|Cerrar/u });
      await fireEvent.click(close);
      await tick();
      expect(section.querySelector('[data-component="notice"]')).toBeNull();
    }
  });

  test("nav_14_5_the_error_notice_of_the_sessions_closes", async () => {
    const { view } = await drawPreferences({ ending: { kind: "unreachable" } });
    const rows = await sessionRows(view);
    await fireEvent.click(
      within(rows[1] as HTMLElement).getByRole("button", { name: "End session" }),
    );
    const section = view.getByRole("heading", { name: "Your sessions" }).closest("section");
    expect(section).not.toBeNull();
    if (section === null) {
      return;
    }
    const close = await within(section as HTMLElement).findByRole("button", { name: "Close" });
    expect(liveRegion(view).textContent?.trim()).toBe(
      "The connection was lost. Ceyx tries again when it returns.",
    );
    await fireEvent.click(close);
    await tick();
    expect(section.querySelector('[data-component="notice"]')).toBeNull();
    expect(
      within(rows[1] as HTMLElement).getByRole("button", { name: "End session" }),
    ).toBeTruthy();
  });
});

describe("the section in view is marked as current (NAV-14.6)", () => {
  test("nav_14_6_scrolled_to_the_end_the_last_section_is_current_and_at_the_top_the_first", async () => {
    const { view } = await drawPreferences({ width: 1440 });
    const index = view.getByRole("navigation", { name: "Sections" });
    const links = within(index).getAllByRole("link");
    vi.stubGlobal("innerHeight", 800);
    vi.stubGlobal("scrollY", 400);
    window.dispatchEvent(new Event("scroll"));
    await tick();
    expect(links.map((link) => link.getAttribute("aria-current"))).toEqual([null, null, "true"]);
    vi.stubGlobal("scrollY", 0);
    vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue(
      new DOMRect(0, 900, 10, 10),
    );
    window.dispatchEvent(new Event("resize"));
    await tick();
    expect(links.map((link) => link.getAttribute("aria-current"))).toEqual(["true", null, null]);
  });
});

test("nav_6_2_a_screen_taken_away_before_it_is_painted_asks_the_page_for_nothing_more", async () => {
  const { view } = await drawPreferences();
  // What waits for a paint is held until the screen is gone.
  const frames = new Map<number, FrameRequestCallback>();
  let last = 0;
  vi.stubGlobal("requestAnimationFrame", (act: FrameRequestCallback) => {
    last += 1;
    frames.set(last, act);
    return last;
  });
  vi.stubGlobal("cancelAnimationFrame", (frame: number) => frames.delete(frame));
  view.unmount();
  const again = await drawPreferences();
  await tick();
  expect(frames.size).toBeGreaterThan(0);
  again.view.unmount();
  const asked = vi.spyOn(document, "querySelector");
  for (const act of frames.values()) {
    act(0);
  }
  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(asked.mock.calls.filter(([selector]) => selector === "main")).toEqual([]);
  asked.mockRestore();
});

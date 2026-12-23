// @vitest-environment jsdom
// The logic of the Preferences screen (NAV-14): the appearance the preferences give the document
// (DSG-9.2), the options of its controls and the formats it shows (NAV-14.2, NAV-14.5), the
// saving of a change and its undoing (NAV-14.4), the list of sessions (NAV-14.5) and the section
// in view (NAV-14.6).
import { describe, expect, test } from "vitest";

import type {
  Called,
  Ending,
  PersonChange,
  PersonState,
  Preferences,
  Session,
  SessionsDocument,
} from "../../../src/server_client/calls/index";
import { appearanceOf, applyAppearance } from "../../../src/shell/preferences/appearance";
import {
  DENSITY_CHOICES,
  HIGH_CONTRAST_CHOICES,
  LANGUAGE_CHOICES,
  REDUCED_MOTION_CHOICES,
  THEME_CHOICES,
  formatsChoices,
  formatsExample,
  momentText,
  withDensity,
} from "../../../src/shell/preferences/choices";
import { initialsOf } from "../../../src/base_components";
import { PreferencesEditor, failureMessage } from "../../../src/shell/preferences/editor";
import { scrolledToEnd, sectionInView } from "../../../src/shell/preferences/sections";
import { endRow, sessionsViewOf, type SessionsView } from "../../../src/shell/preferences/sessions";

const LIGHT_SYSTEM = { prefersDark: false, prefersMoreContrast: false };

/** The person's record, with `preferences`. */
function stateWith(preferences: Preferences, identity = "a"): PersonState {
  return {
    identity,
    person: {
      contract: "ceyx.person",
      contract_version: "1.0.0",
      id: { issuer: "https://identity.example.invalid", subject: "person-1" },
      last_sign_in: "2026-12-01",
      name: "Mariana Rojas",
      email: "mariana.rojas@andina.example",
      preferences,
    },
  };
}

describe("the appearance of the preferences (DSG-9.2)", () => {
  test("dsg_9_2_the_interface_language_is_the_persons_language_else_the_installations", () => {
    expect(appearanceOf({ language: "es" }, LIGHT_SYSTEM, "en").language).toBe("es");
    expect(appearanceOf({}, LIGHT_SYSTEM, "en").language).toBe("en");
  });

  test("dsg_9_2_theme_contrast_density_and_motion_follow_the_preferences", () => {
    expect(
      appearanceOf(
        { theme: "dark", high_contrast: "on", density: "compact", reduced_motion: "on" },
        LIGHT_SYSTEM,
        "en",
      ),
    ).toEqual({
      language: "en",
      theme: "high-contrast-dark",
      density: "compact",
      motion: "reduced",
    });
    expect(appearanceOf({}, { prefersDark: true, prefersMoreContrast: false }, "es")).toEqual({
      language: "es",
      theme: "dark",
      density: "comfortable",
      motion: "full",
    });
  });

  test("dsg_9_2_the_appearance_is_put_on_the_root_of_the_document", () => {
    const root = document.createElement("html");
    applyAppearance(root, { language: "es", theme: "dark", density: "compact", motion: "reduced" });
    expect([
      root.lang,
      root.dataset["theme"],
      root.dataset["density"],
      root.dataset["motion"],
    ]).toEqual(["es", "dark", "compact", "reduced"]);
    applyAppearance(root, {
      language: "en",
      theme: "light",
      density: "comfortable",
      motion: "full",
    });
    expect(root.dataset["motion"]).toBeUndefined();
    expect(root.lang).toBe("en");
  });
});

describe("the choices of the screen (NAV-14.2)", () => {
  test("nav_14_2_the_controls_offer_the_values_of_the_preferences_in_order", () => {
    expect(LANGUAGE_CHOICES.map((choice) => choice.text)).toEqual(["language.en", "language.es"]);
    expect(THEME_CHOICES.map((choice) => choice.value)).toEqual(["light", "dark", "system"]);
    expect(HIGH_CONTRAST_CHOICES.map((choice) => choice.value)).toEqual(["system", "on", "off"]);
    expect(REDUCED_MOTION_CHOICES.map((choice) => choice.value)).toEqual(["system", "on"]);
    expect(DENSITY_CHOICES.map((choice) => choice.value)).toEqual([
      "dashboard",
      "comfortable",
      "compact",
    ]);
  });

  test("nav_14_2_as_the_dashboard_removes_the_persons_density", () => {
    expect(withDensity({ theme: "dark", density: "compact" }, "dashboard")).toEqual({
      theme: "dark",
    });
    expect(withDensity({ theme: "dark" }, "compact")).toEqual({
      theme: "dark",
      density: "compact",
    });
  });

  test("nav_14_2_the_formats_locales_are_named_by_the_catalog_in_the_order_offered", () => {
    expect(formatsChoices(["es-MX", "en-GB", "fr-FR"])).toEqual([
      { value: "es-MX", text: "locale.es_mx" },
      { value: "en-GB", text: "locale.en_gb" },
    ]);
  });

  test("nav_14_2_the_example_is_a_number_and_a_date_in_the_chosen_format", () => {
    expect(formatsExample("en-US")).toBe("1,234,567.89 · 12/18/2026");
    expect(formatsExample("es-ES")).toBe("1.234.567,89 · 18/12/2026");
  });

  test("nav_14_2_the_initials_are_those_of_the_first_and_last_words_of_the_name", () => {
    expect(initialsOf("Mariana Rojas")).toBe("MR");
    expect(initialsOf("  ana maría lópez ")).toBe("AL");
    expect(initialsOf("Óscar")).toBe("Ó");
    expect(initialsOf(" ")).toBe("");
  });
});

/** An editor whose writes are kept in `writes`, and the preferences it applied. */
function editor() {
  const writes: PersonChange[] = [];
  const applied: Preferences[] = [];
  const edit = new PreferencesEditor((change) => writes.push(change), {
    applied: (preferences) => applied.push(preferences),
  });
  return { edit, writes, applied };
}

describe("saving a change (NAV-14.4)", () => {
  test("nav_14_4_a_change_applies_at_once_and_is_saved_with_the_whole_preferences", () => {
    const { edit, writes, applied } = editor();
    edit.held(stateWith({ theme: "dark", navigation: new Map() }));
    edit.choose("language", { ...edit.view.preferences, language: "es" });
    expect(applied.at(-1)?.language).toBe("es");
    expect(writes).toEqual([
      { preferences: { theme: "dark", navigation: new Map(), language: "es" } },
    ]);
    expect(edit.view.saved).toBe(false);
  });

  test("nav_14_4_saved_once_the_server_holds_what_is_shown_until_the_next_change", () => {
    const { edit } = editor();
    edit.held(stateWith({}));
    expect(edit.view.saved).toBe(false);
    edit.choose("appearance", { theme: "dark" });
    edit.choose("appearance", { theme: "dark", high_contrast: "on" });
    edit.held(stateWith({ theme: "dark" }, "b"));
    expect(edit.view.saved).toBe(false);
    edit.held(stateWith({ theme: "dark", high_contrast: "on" }, "c"));
    expect(edit.view.saved).toBe(true);
    edit.choose("appearance", { theme: "light", high_contrast: "on" });
    expect(edit.view.saved).toBe(false);
  });

  test("nav_14_4_a_change_that_fails_is_undone_and_shown_in_its_card", () => {
    const { edit, applied } = editor();
    edit.held(stateWith({ theme: "dark" }));
    edit.choose("appearance", { theme: "light" });
    edit.failed({
      kind: "error",
      status: 400,
      error: {
        error: {
          contract: "ceyx.error",
          contract_version: "1.0.0",
          code: "CYX_PERSON_PREFERENCE_INVALID",
          class: "invalid_document",
          source: "ceyx",
          message: "This preference value is not accepted.",
          request_id: "0193f1a2-7c4e-7a1b-9c2d-3e4f5a6b7c8d",
        },
        texts: {
          title: "error.person_preference_invalid.title",
          action: "error.person_preference_invalid.action",
        },
      },
    });
    expect(edit.view.preferences).toEqual({ theme: "dark" });
    expect(applied.at(-1)).toEqual({ theme: "dark" });
    expect(edit.view.failure).toEqual({
      card: "appearance",
      message: "error.person_preference_invalid.title",
    });
    edit.dismiss();
    expect(edit.view.failure).toBeUndefined();
  });

  test("nav_14_4_an_unreachable_server_is_shown_as_the_lost_connection", () => {
    const { edit } = editor();
    edit.held(stateWith({}));
    edit.choose("language", { language: "es" });
    edit.failed({ kind: "unreachable" });
    expect(edit.view.failure).toEqual({ card: "language", message: "connection.lost" });
    expect(edit.view.preferences).toEqual({});
  });

  test("nav_14_4_an_error_without_texts_or_an_unreadable_answer_is_shown_as_an_error", () => {
    expect(failureMessage({ kind: "unreadable", status: 502 })).toBe("common.error");
    expect(
      failureMessage({
        kind: "error",
        status: 422,
        error: {
          error: {
            contract: "ceyx.error",
            contract_version: "1.0.0",
            code: "CHECK_FINDING",
            class: "invalid_document",
            source: "ceyx",
            message: "A finding of the check.",
            request_id: "0193f1a2-7c4e-7a1b-9c2d-3e4f5a6b7c8d",
          },
          texts: undefined,
        },
      }),
    ).toBe("common.error");
  });

  test("nav_14_4_watchers_see_each_view_until_stopped", () => {
    const { edit } = editor();
    const seen: boolean[] = [];
    const stop = edit.watch((view) => seen.push(view.saved));
    edit.held(stateWith({}));
    stop();
    edit.held(stateWith({}));
    expect(seen).toEqual([false]);
  });
});

const HANDLE = (digit: string) => digit.repeat(64);

/** A session on `device`, current or not. */
function session(handle: string, device: Session["device"], current: boolean): Session {
  return {
    handle,
    kind: "person",
    device,
    started: "2026-12-17T19:40:00Z",
    last_used: "2026-12-18T07:55:00Z",
    current,
  };
}

/** The list of `sessions`. */
function listOf(...sessions: Session[]): Called<SessionsDocument> {
  return {
    kind: "document",
    value: { contract: "ceyx.sessions", contract_version: "1.0.0", sessions },
  };
}

describe("the sessions (NAV-14.5)", () => {
  test("nav_14_5_one_row_per_session_with_its_device_kind_and_the_current_one_marked", () => {
    const view = sessionsViewOf(
      listOf(session(HANDLE("a"), "computer", true), session(HANDLE("b"), "phone", false)),
    );
    expect(view.rows.map((row) => [row.device, row.state])).toEqual([
      ["preferences.sessions.device.computer", "current"],
      ["preferences.sessions.device.phone", "open"],
    ]);
    expect(view.failure).toBeUndefined();
  });

  test("nav_14_5_the_icon_of_each_device_kind_and_none_for_an_unknown_one", () => {
    const view = sessionsViewOf(
      listOf(
        session(HANDLE("a"), "computer", true),
        session(HANDLE("b"), "phone", false),
        session(HANDLE("c"), "tablet", false),
        session(HANDLE("d"), "unknown", false),
      ),
    );
    expect(view.rows.map((row) => row.icon)).toEqual([
      "monitor",
      "smartphone",
      "tablet",
      undefined,
    ]);
  });

  test("nav_14_5_a_list_that_cannot_be_read_is_the_error_of_the_card", () => {
    expect(sessionsViewOf({ kind: "unreachable" })).toEqual({
      rows: [],
      failure: "connection.lost",
    });
  });

  test("nav_14_5_ending_a_session_leaves_session_ended_in_its_place", async () => {
    let view: SessionsView = sessionsViewOf(
      listOf(session(HANDLE("a"), "computer", true), session(HANDLE("b"), "phone", false)),
    );
    const ended: string[] = [];
    const states: string[] = [];
    const server = {
      list: () => Promise.resolve(listOf()),
      end: (ending: Session): Promise<Ending> => {
        ended.push(ending.handle);
        return Promise.resolve({ kind: "document", value: "ended" });
      },
    };
    const phone = view.rows[1];
    if (phone !== undefined) {
      await endRow(
        server,
        phone,
        () => view,
        (next) => {
          view = next;
          states.push(next.rows[1]?.state ?? "");
        },
      );
    }
    expect(ended).toEqual([HANDLE("b")]);
    expect(states).toEqual(["ending", "ended"]);
    const current = view.rows[0];
    if (current !== undefined) {
      await endRow(
        server,
        current,
        () => view,
        (next) => (view = next),
      );
    }
    expect(ended).toEqual([HANDLE("b")]);
  });

  test("nav_14_5_an_end_that_fails_keeps_the_row_open_with_the_error_of_the_card", async () => {
    let view = sessionsViewOf(listOf(session(HANDLE("b"), "tablet", false)));
    const server = {
      list: () => Promise.resolve(listOf()),
      end: (): Promise<Ending> => Promise.resolve({ kind: "unreachable" }),
    };
    const row = view.rows[0];
    if (row !== undefined) {
      await endRow(
        server,
        row,
        () => view,
        (next) => (view = next),
      );
    }
    expect(view.rows[0]?.state).toBe("open");
    expect(view.failure).toBe("connection.lost");
  });

  test("nav_14_5_the_moments_are_in_the_persons_formats_to_the_minute", () => {
    const zone = Intl.DateTimeFormat().resolvedOptions().timeZone;
    const expected = new Intl.DateTimeFormat("en-US", {
      year: "numeric",
      month: "2-digit",
      day: "2-digit",
      hour: "2-digit",
      minute: "2-digit",
      hourCycle: "h23",
      timeZone: zone,
    }).format(new Date("2026-12-18T07:55:00Z"));
    expect(momentText("2026-12-18T07:55:00Z", "en-US")).toBe(expected);
    expect(momentText("2026-12-18T07:55:00Z", "es-ES")).toMatch(/^\d\d\/12\/2026/u);
  });
});

describe("the section in view (NAV-14.6)", () => {
  test("nav_14_6_the_section_in_view_is_the_last_heading_above_the_reading_line", () => {
    const places = [
      { id: "language", top: -300 },
      { id: "appearance", top: 200 },
      { id: "sessions", top: 900 },
    ];
    expect(sectionInView(places, 1000, false, "language")).toBe("appearance");
    const below = places.map((place) => ({ ...place, top: place.top + 800 }));
    expect(sectionInView(below, 1000, false, "language")).toBe("language");
    expect(sectionInView(places, 1000, true, "language")).toBe("sessions");
    expect(sectionInView([], 1000, true, "language")).toBe("language");
  });

  test("nav_14_6_the_end_is_reached_whichever_way_the_height_of_the_page_is_rounded", () => {
    // 1 491.80 px rounded up to 1 492, and 1 506.33 px rounded down to 1 506.
    expect(scrolledToEnd(691.8, 1492, 800)).toBe(true);
    expect(scrolledToEnd(706.33, 1506, 800)).toBe(true);
    expect(scrolledToEnd(690, 1492, 800)).toBe(false);
    expect(scrolledToEnd(0, 800, 800)).toBe(false);
    expect(scrolledToEnd(0, 801, 800)).toBe(false);
  });
});

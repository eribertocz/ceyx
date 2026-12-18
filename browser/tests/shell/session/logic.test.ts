// The logic of the session warning, read from its files, so that no component is loaded here:
// the text of the time left and how it follows the time (NAV-1.6), the address of Sign-in that
// "Continue" goes to before the longest life (SGN-4.7), and the reading of `ceyx.event`.
import { describe, expect, test } from "vitest";

import endOther from "../../../../contracts/test-kit/ceyx.event/end_other.json" with { type: "json" };
import withoutDetail from "../../../../contracts/test-kit/ceyx.event/session_ending_without_detail.json" with { type: "json" };
import sessionEnding from "../../../../contracts/examples/ceyx.event/session_ending.json" with { type: "json" };

import { EVENT, eventOf } from "../../../src/shell/session/event";
import {
  secondsLeftAt,
  signInAddress,
  timeLeftText,
  untilNextSecond,
  type Warning,
} from "../../../src/shell/session/warning";
import { catalogOf, formatText } from "../../../src/texts";

/** The text of `seconds` left, in `language`. */
function shown(seconds: number, language: "en" | "es" = "en"): string {
  const text = timeLeftText(seconds);
  const outcome = formatText(catalogOf(language), text.key, text.arguments);
  return outcome.ok ? outcome.text : text.key;
}

/** A warning of `secondsLeft` before an idle end, arrived at 1 000 ms. */
function warningOf(secondsLeft: number): Warning {
  return { end: "idle", secondsLeft, arrivedAt: 1000 };
}

describe("the text of the time left (NAV-1.6)", () => {
  test("nav_1_6_from_one_minute_the_whole_minutes_left_rounded_down", () => {
    expect(shown(300)).toBe("Your session ends in 5 minutes.");
    expect(shown(119)).toBe("Your session ends in 1 minute.");
    expect(shown(60)).toBe("Your session ends in 1 minute.");
    expect(timeLeftText(179)).toEqual({
      key: "session.ending.minutes",
      arguments: { minutes: { count: 2, shown: "2" } },
    });
  });

  test("nav_1_6_under_one_minute_the_whole_seconds_left", () => {
    expect(shown(59)).toBe("Your session ends in 59 seconds.");
    expect(shown(1)).toBe("Your session ends in 1 second.");
    expect(shown(0)).toBe("Your session ends in 0 seconds.");
  });

  test("nav_1_6_in_spanish_the_texts_of_the_catalog", () => {
    expect(shown(120, "es")).toBe("Su sesión termina en 2 minutos.");
    expect(shown(1, "es")).toBe("Su sesión termina en 1 segundo.");
  });
});

describe("the time left follows the time from the arrival of the event (NAV-1.6)", () => {
  test("nav_1_6_the_seconds_left_fall_by_one_each_whole_second_after_the_arrival", () => {
    const warning = warningOf(61);
    expect(secondsLeftAt(warning, 1000)).toBe(61);
    expect(secondsLeftAt(warning, 1999)).toBe(61);
    expect(secondsLeftAt(warning, 2000)).toBe(60);
    expect(secondsLeftAt(warning, 3000)).toBe(59);
  });

  test("nav_1_6_not_answered_it_stays_at_0", () => {
    const warning = warningOf(2);
    expect(secondsLeftAt(warning, 3000)).toBe(0);
    expect(secondsLeftAt(warning, 600_000)).toBe(0);
    expect(untilNextSecond(warning, 3000)).toBeUndefined();
  });

  test("nav_1_6_the_next_change_is_at_the_next_whole_second_after_the_arrival", () => {
    const warning = warningOf(10);
    expect(untilNextSecond(warning, 1000)).toBe(1000);
    expect(untilNextSecond(warning, 1250)).toBe(750);
    expect(untilNextSecond(warning, 2000)).toBe(1000);
  });

  test("nav_1_6_a_clock_before_the_arrival_counts_no_time", () => {
    const warning = warningOf(10);
    expect(secondsLeftAt(warning, 0)).toBe(10);
    expect(untilNextSecond(warning, 0)).toBe(1000);
  });
});

describe("Continue before the longest life (SGN-4.7)", () => {
  test("sgn_4_7_the_address_of_sign_in_holds_the_path_and_query_percent_encoded", () => {
    expect(signInAddress("/")).toBe("/signin?place=%2F");
    expect(signInAddress("/preferences?tab=a&b=c d")).toBe(
      "/signin?place=%2Fpreferences%3Ftab%3Da%26b%3Dc%20d",
    );
  });
});

/** A message of the stream whose data is `data`. */
function messageOf(data: string) {
  return { id: "f1:0000000000000042", event: "session_ending", data };
}

describe("the events the session part reads (CON-14)", () => {
  test("sgn_4_7_session_ending_is_read_with_its_time_left_and_its_end", async () => {
    const event = await eventOf(messageOf(JSON.stringify(sessionEnding)));
    expect(event?.event).toBe("session_ending");
    expect(event?.detail).toEqual({ seconds_left: 300, end: "idle" });
  });

  test("sgn_4_7_data_that_is_not_a_ceyx_event_is_ignored", async () => {
    for (const data of [
      "",
      "{",
      JSON.stringify(withoutDetail),
      JSON.stringify(endOther),
      JSON.stringify({ contract: "ceyx.error", contract_version: "1.0.0" }),
      `{"contract":"ceyx.event","contract_version":"1.0.0","id":"${"x".repeat(2100)}","event":"resync","at":"2026-12-14T09:55:00Z"}`,
    ]) {
      expect(await eventOf(messageOf(data))).toBeUndefined();
    }
  });

  test("sgn_4_7_another_contract_is_never_taken_for_an_event", () => {
    expect(
      EVENT.pick({
        contract: "ceyx.capabilities",
        value: { contract: "ceyx.capabilities", contract_version: "1.0.0" },
      } as Parameters<typeof EVENT.pick>[0]),
    ).toBeUndefined();
  });
});

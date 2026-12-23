// Whether the server that answers is read-only, as the browser hears it (REL-6.4): the event of
// the stream, and an act refused with `CYX_STO_READ_ONLY`.
import { describe, expect, test } from "vitest";

import type { Outcome } from "../../../src/server_client";
import type { EventDocument } from "../../../src/server_client/calls/index";
import { ReadOnlyMode } from "../../../src/shell/read_only";

/** The event `event` of a stream, with `more`. */
function event(event: string, more: Partial<EventDocument> = {}): EventDocument {
  return {
    contract: "ceyx.event",
    contract_version: "1.0.0",
    id: "s1",
    at: "2026-12-29T09:56:11Z",
    event,
    ...more,
  } as EventDocument;
}

/** The event that says whether the server is read-only. */
function changed(read_only: boolean): EventDocument {
  return event("read_only_changed", { read_only });
}

/** The outcome of an act refused with `code`. */
function refused(code = "CYX_STO_READ_ONLY"): Outcome {
  return { kind: "error", status: 503, error: { error: { code } } } as Outcome;
}

/** The outcome of an act a server accepted. */
const ACCEPTED: Outcome = { kind: "answer", response: new Response("{}") };

describe("what the stream says (REL-6.4)", () => {
  test("rel_6_4_at_the_start_there_is_none_and_the_event_shows_it_and_takes_it_away", () => {
    const mode = new ReadOnlyMode();
    expect(mode.shown).toBe(false);
    mode.heard(changed(true));
    expect(mode.shown).toBe(true);
    mode.heard(event("capabilities_changed"));
    mode.heard(changed(true));
    expect(mode.shown).toBe(true);
    mode.heard(changed(false));
    expect(mode.shown).toBe(false);
  });
});

describe("an act refused or accepted (REL-6.4)", () => {
  test("rel_6_4_test_case_33_a_refusal_shows_it_and_an_act_accepted_takes_it_away", () => {
    const mode = new ReadOnlyMode();
    mode.heard(changed(false));
    mode.acted(refused());
    expect(mode.shown).toBe(true);
    mode.acted(ACCEPTED);
    expect(mode.shown).toBe(false);
  });

  test("rel_6_4_the_event_that_the_server_writes_takes_the_line_of_a_refusal_away", () => {
    const mode = new ReadOnlyMode();
    mode.acted(refused());
    mode.heard(changed(false));
    expect(mode.shown).toBe(false);
  });

  test("rel_6_4_an_act_accepted_elsewhere_does_not_end_the_mode_the_stream_said", () => {
    const mode = new ReadOnlyMode();
    mode.heard(changed(true));
    mode.acted(refused());
    mode.acted(ACCEPTED);
    expect(mode.shown).toBe(true);
    mode.heard(changed(false));
    expect(mode.shown).toBe(false);
  });

  test("rel_6_4_no_other_outcome_shows_it_or_takes_it_away", () => {
    const others: Outcome[] = [
      refused("CYX_STO_UNAVAILABLE"),
      { kind: "unreadable", status: 503 },
      { kind: "unreachable" },
      { kind: "stopped" },
    ];
    const mode = new ReadOnlyMode();
    others.forEach((outcome) => mode.acted(outcome));
    expect(mode.shown).toBe(false);
    mode.acted(refused());
    others.forEach((outcome) => mode.acted(outcome));
    expect(mode.shown).toBe(true);
  });
});

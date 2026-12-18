import { describe, expect, test } from "vitest";

import {
  type PersonListener,
  type PersonRecord,
  type PersonState,
  ServerCalls,
  WRITE_INTERVAL_MILLISECONDS,
} from "../../../src/server_client/calls/index";
import { FakeTimers, errorAnswer, errorMembers, settle, settleUntil } from "../fakes";
import {
  PERSON_CANONICAL,
  RecordingServer,
  identityOfCanonical,
  jsonAnswer,
  person,
  recordingPorts,
} from "./documents";

/** A listener that keeps what it is told. */
class Heard implements PersonListener {
  readonly states: PersonState[] = [];
  readonly failures: string[] = [];

  changed(state: PersonState): void {
    this.states.push(state);
  }

  failed(failure: { readonly kind: string }): void {
    this.failures.push(failure.kind);
  }
}

/** The answer `CYX_PERSON_STATE_CHANGED` (CON-19.9). */
function stateChanged(): Response {
  return errorAnswer(
    409,
    errorMembers({
      code: "CYX_PERSON_STATE_CHANGED",
      class: "conflict",
      message: "Your settings changed in another window.",
      retry_after_seconds: undefined,
    }),
  );
}

/** An answer `unavailable` of a write. */
function unavailable(): Response {
  return errorAnswer(503, errorMembers());
}

/** The record of `server`, read once, with `timers` and what it tells `heard`. */
async function readRecord(
  server: RecordingServer,
  timers: FakeTimers,
  heard = new Heard(),
): Promise<PersonRecord> {
  const record = new ServerCalls(recordingPorts(server, timers)).person(heard);
  const read = await record.read("act");
  expect(read.kind).toBe("document");
  return record;
}

/** Timers that hold the waits of the interval between writes. */
function heldInterval(): FakeTimers {
  return new FakeTimers((milliseconds) => milliseconds === WRITE_INTERVAL_MILLISECONDS);
}

describe("reading the record", () => {
  test("con_19_8_the_test_case_12_the_preferences_are_read_from_the_server", async () => {
    const server = new RecordingServer([jsonAnswer(person({ theme: "dark", patterns: true }))]);
    const record = await readRecord(server, new FakeTimers());
    expect(server.routes).toEqual([["GET", "/api/v1/me"]]);
    expect(server.causes).toEqual(["act"]);
    expect(record.state?.person.preferences).toEqual({ theme: "dark", patterns: true });
  });

  test("con_19_9_the_state_read_has_the_identity_of_its_canonical_form", async () => {
    const server = new RecordingServer([jsonAnswer(person())]);
    const record = await readRecord(server, new FakeTimers());
    expect(record.state?.identity).toBe(await identityOfCanonical(PERSON_CANONICAL));
  });

  test("con_19_8_an_answer_over_256_kib_is_unreadable", async () => {
    const long = { ...person(), name: "a".repeat(200) };
    const padded = JSON.stringify(long).replace(":", `:${" ".repeat(262_144)}`);
    const server = new RecordingServer([new Response(padded, { status: 200 })]);
    const record = new ServerCalls(recordingPorts(server, new FakeTimers())).person(new Heard());
    expect(await record.read("act")).toEqual({ kind: "unreadable", status: 200 });
  });
});

describe("writing a change", () => {
  test("con_19_8_a_change_is_sent_at_once_on_the_state_read", async () => {
    const server = new RecordingServer([
      jsonAnswer(person()),
      jsonAnswer(person({ theme: "dark" })),
    ]);
    const heard = new Heard();
    const record = await readRecord(server, new FakeTimers(), heard);
    record.change({ preferences: { theme: "dark" } });
    await settleUntil(() => heard.states.length === 2);
    expect(server.routes[1]).toEqual(["PATCH", "/api/v1/me"]);
    expect(server.causes[1]).toBe("act");
    expect(server.recorded[1]?.headers.get("Content-Type")).toBe("application/json");
    expect(server.bodies[1]).toEqual({
      on: await identityOfCanonical(PERSON_CANONICAL),
      preferences: { theme: "dark" },
    });
    expect(record.state?.person.preferences).toEqual({ theme: "dark" });
  });

  test("con_19_8_changes_within_2_seconds_wait_and_go_together_the_later_replacing", async () => {
    const timers = heldInterval();
    const server = new RecordingServer([
      jsonAnswer(person()),
      jsonAnswer(person({ theme: "dark" })),
      jsonAnswer(person({ theme: "light", density: "compact" })),
    ]);
    const heard = new Heard();
    const record = await readRecord(server, timers, heard);
    record.change({ preferences: { theme: "dark" } });
    await settle();
    record.change({ preferences: { theme: "system" } });
    record.change({ preferences: { density: "compact" } });
    record.change({ preferences: { theme: "light" } });
    await settle();
    expect(server.recorded).toHaveLength(2);
    timers.asked.find((wait) => wait.milliseconds === WRITE_INTERVAL_MILLISECONDS)?.end();
    await settleUntil(() => heard.states.length === 3);
    expect(server.routes.slice(1)).toEqual([
      ["PATCH", "/api/v1/me"],
      ["PATCH", "/api/v1/me"],
    ]);
    expect(server.causes[2]).toBe("auto");
    const body = server.bodies[2] as Record<string, unknown>;
    expect(body["preferences"]).toEqual({ density: "compact", theme: "light" });
    expect(record.state?.person.preferences).toEqual({ theme: "light", density: "compact" });
  });

  test("con_19_8_a_change_after_2_seconds_is_sent_at_once", async () => {
    const server = new RecordingServer([
      jsonAnswer(person()),
      jsonAnswer(person({ theme: "dark" })),
      jsonAnswer(person({ theme: "dark", patterns: true })),
    ]);
    const heard = new Heard();
    const record = await readRecord(server, new FakeTimers(), heard);
    record.change({ preferences: { theme: "dark" } });
    await settleUntil(() => heard.states.length === 2);
    record.change({ preferences: { patterns: true } });
    await settleUntil(() => heard.states.length === 3);
    expect(server.causes).toEqual(["act", "act", "act"]);
    expect((server.bodies[2] as Record<string, unknown>)["preferences"]).toEqual({
      patterns: true,
    });
  });

  test("con_19_8_favorites_and_pinned_are_sent_whole", async () => {
    const server = new RecordingServer([
      jsonAnswer(person()),
      jsonAnswer({ ...person(), pinned: ["sales"] }),
    ]);
    const record = await readRecord(server, new FakeTimers());
    const { parseIdentifier } = await import("../../../src/contracts/index");
    const sales = parseIdentifier("sales");
    if (sales === undefined) {
      throw new Error("not an identifier");
    }
    record.change({ pinned: [sales] });
    await settleUntil(() => server.recorded.length === 2);
    expect(server.bodies[1]).toEqual({
      on: await identityOfCanonical(PERSON_CANONICAL),
      pinned: ["sales"],
    });
  });

  test("con_19_8_a_write_that_fails_keeps_its_changes_for_the_next_one", async () => {
    const heard = new Heard();
    const server = new RecordingServer([
      jsonAnswer(person()),
      unavailable(),
      jsonAnswer(person({ theme: "dark", patterns: true })),
    ]);
    const record = await readRecord(server, new FakeTimers(), heard);
    record.change({ preferences: { theme: "dark" } });
    await settleUntil(() => heard.failures.length === 1);
    expect(heard.failures).toEqual(["error"]);
    expect(server.recorded).toHaveLength(2);
    record.change({ preferences: { patterns: true } });
    await settleUntil(() => server.recorded.length === 3);
    expect((server.bodies[2] as Record<string, unknown>)["preferences"]).toEqual({
      theme: "dark",
      patterns: true,
    });
  });

  test("con_19_8_a_newer_change_replaces_the_kept_change_of_a_failed_write", async () => {
    const server = new RecordingServer([
      jsonAnswer(person()),
      "network_failure",
      jsonAnswer(person({ theme: "light" })),
    ]);
    const heard = new Heard();
    const record = await readRecord(server, new FakeTimers(), heard);
    record.change({ preferences: { theme: "dark" } });
    await settleUntil(() => heard.failures.length === 1);
    record.change({ preferences: { theme: "light" } });
    await settleUntil(() => server.recorded.length === 3);
    expect((server.bodies[2] as Record<string, unknown>)["preferences"]).toEqual({
      theme: "light",
    });
  });
});

describe("a change made on a state that changed", () => {
  test("con_19_9_the_test_case_11_it_reads_again_and_sends_only_the_refused_changes", async () => {
    const timers = heldInterval();
    const otherWindow = person({ density: "compact" });
    const otherCanonical = PERSON_CANONICAL.replace(
      '"preferences":{}',
      '"preferences":{"density":"compact"}',
    );
    const server = new RecordingServer([
      jsonAnswer(person()),
      stateChanged(),
      jsonAnswer(otherWindow),
      jsonAnswer(person({ density: "compact", theme: "dark" })),
    ]);
    const heard = new Heard();
    const record = await readRecord(server, timers, heard);
    record.change({ preferences: { theme: "dark" } });
    await settle();
    record.change({ preferences: { patterns: true } });
    await settleUntil(() => heard.states.length === 3);
    expect(server.routes).toEqual([
      ["GET", "/api/v1/me"],
      ["PATCH", "/api/v1/me"],
      ["GET", "/api/v1/me"],
      ["PATCH", "/api/v1/me"],
    ]);
    expect(server.causes).toEqual(["act", "act", "auto", "auto"]);
    expect(server.bodies[3]).toEqual({
      on: await identityOfCanonical(otherCanonical),
      preferences: { theme: "dark" },
    });
    expect(record.state?.person.preferences).toEqual({ density: "compact", theme: "dark" });
  });

  test("con_19_9_a_second_refusal_keeps_the_changes_for_the_next_write", async () => {
    const heard = new Heard();
    const server = new RecordingServer([
      jsonAnswer(person()),
      stateChanged(),
      jsonAnswer(person({ density: "compact" })),
      stateChanged(),
    ]);
    const record = await readRecord(server, new FakeTimers(), heard);
    record.change({ preferences: { theme: "dark" } });
    await settleUntil(() => heard.failures.length === 1);
    expect(server.recorded).toHaveLength(4);
    expect(heard.failures).toEqual(["error"]);
  });
});

import { describe, expect, test } from "vitest";

import { type EventDocument, ServerCalls } from "../../../src/server_client/calls/index";
import { FakeTimers, errorAnswer, errorMembers, settle } from "../fakes";
import { RecordingServer, capabilities, jsonAnswer, recordingPorts } from "./documents";

/** The identity of the first capabilities, as its `ETag`. */
const IDENTITY = `"sha256:${"5a".repeat(32)}"`;

/** The calls of `server`, with waits that end at once. */
function callsOf(server: RecordingServer): ServerCalls {
  return new ServerCalls(recordingPorts(server, new FakeTimers()));
}

/** An event of the stream named `name`. */
function eventNamed(name: EventDocument["event"]): EventDocument {
  return {
    contract: "ceyx.event",
    contract_version: "1.0.0",
    id: "e1",
    event: name,
    at: "2026-12-01T09:00:00Z",
  };
}

describe("the capabilities", () => {
  test("con_12_1_the_capabilities_are_read_as_ceyx_capabilities", async () => {
    const server = new RecordingServer([jsonAnswer(capabilities(), 200, { ETag: IDENTITY })]);
    const asked = callsOf(server).capabilities();
    const called = await asked.ask("act");
    expect(server.routes).toEqual([["GET", "/api/v1/capabilities"]]);
    expect(server.causes).toEqual(["act"]);
    expect(server.recorded[0]?.headers.get("If-None-Match")).toBeNull();
    expect(called.kind === "document" ? called.value.may : undefined).toEqual(["own_activity"]);
    expect(asked.current?.role).toBe("author");
  });

  test("con_29_6_the_test_case_8_capabilities_asked_again_with_their_etag_answer_304", async () => {
    const server = new RecordingServer([
      jsonAnswer(capabilities(), 200, { ETag: IDENTITY }),
      new Response(null, { status: 304, headers: { ETag: IDENTITY } }),
    ]);
    const asked = callsOf(server).capabilities();
    const first = await asked.ask("act");
    const again = await asked.heard(eventNamed("capabilities_changed"));
    expect(server.recorded[1]?.headers.get("If-None-Match")).toBe(IDENTITY);
    expect(server.causes).toEqual(["act", "auto"]);
    expect(again).toEqual(first);
  });

  test("con_12_1_capabilities_that_changed_replace_those_held", async () => {
    const server = new RecordingServer([
      jsonAnswer(capabilities(), 200, { ETag: IDENTITY }),
      jsonAnswer(capabilities("17.0.0"), 200, { ETag: `"sha256:${"6b".repeat(32)}"` }),
      new Response(null, { status: 304 }),
    ]);
    const asked = callsOf(server).capabilities();
    await asked.ask("act");
    await asked.heard(eventNamed("capabilities_changed"));
    expect(asked.current?.unicode_version).toBe("17.0.0");
    await asked.ask("act");
    expect(server.recorded[2]?.headers.get("If-None-Match")).toBe(`"sha256:${"6b".repeat(32)}"`);
  });

  test("con_29_6_a_weak_etag_is_no_identity_and_is_not_sent_again", async () => {
    const server = new RecordingServer([
      jsonAnswer(capabilities(), 200, { ETag: `W/${IDENTITY}` }),
      new Response(null, { status: 304 }),
    ]);
    const asked = callsOf(server).capabilities();
    await asked.ask("act");
    expect(await asked.ask("act")).toEqual({ kind: "unreadable", status: 304 });
    expect(server.recorded[1]?.headers.get("If-None-Match")).toBeNull();
  });

  test("con_12_1_another_event_asks_nothing", async () => {
    const server = new RecordingServer([jsonAnswer(capabilities(), 200, { ETag: IDENTITY })]);
    const asked = callsOf(server).capabilities();
    await asked.ask("act");
    expect(asked.heard(eventNamed("resync"))).toBeUndefined();
    expect(server.recorded).toHaveLength(1);
  });

  test("con_29_1_a_read_of_the_capabilities_that_states_a_wait_is_retried_once_as_auto", async () => {
    const server = new RecordingServer([
      errorAnswer(503, errorMembers()),
      jsonAnswer(capabilities(), 200, { ETag: IDENTITY }),
    ]);
    const called = await callsOf(server).capabilities().ask("act");
    expect(called.kind).toBe("document");
    expect(server.causes).toEqual(["act", "auto"]);
  });

  test("con_12_1_capabilities_of_0_2_0_with_a_panel_type_are_unreadable", async () => {
    const server = new RecordingServer([jsonAnswer({ ...capabilities(), panel_types: ["bar"] })]);
    expect(await callsOf(server).capabilities().ask("act")).toEqual({
      kind: "unreadable",
      status: 200,
    });
  });
  test("tst_1_9_capabilities_the_network_cannot_reach_are_unreachable", async () => {
    const server = new RecordingServer(["network_failure"]);
    expect(await callsOf(server).capabilities().ask("act")).toEqual({ kind: "unreachable" });
  });

  test("tst_1_9_capabilities_whose_read_fails_after_its_signal_aborted_are_stopped", async () => {
    const server = new RecordingServer(["network_failure"]);
    const stop = new AbortController();
    stop.abort();
    expect(await callsOf(server).capabilities().ask("act", stop.signal)).toEqual({
      kind: "stopped",
    });
  });

  test("tst_1_9_capabilities_stopped_during_the_wait_of_their_retry_are_not_asked_again", async () => {
    const server = new RecordingServer([errorAnswer(503, errorMembers())]);
    const timers = new FakeTimers(() => true);
    const stop = new AbortController();
    const asked = new ServerCalls(recordingPorts(server, timers)).capabilities();
    const called = asked.ask("act", stop.signal);
    await settle();
    stop.abort();
    expect(await called).toEqual({ kind: "stopped" });
    expect(server.causes).toEqual(["act"]);
  });
});

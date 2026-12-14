import { describe, expect, test } from "vitest";

import { ServerCalls, type Session } from "../../../src/server_client/calls/index";
import { FakeTimers, errorAnswer, errorMembers } from "../fakes";
import { RecordingServer, TWO_SESSIONS, jsonAnswer, recordingPorts } from "./documents";

/** The calls of `server`, with waits that end at once. */
function callsOf(server: RecordingServer): ServerCalls {
  return new ServerCalls(recordingPorts(server, new FakeTimers()));
}

/** The sessions of [`TWO_SESSIONS`], read through `calls`. */
async function twoSessions(calls: ServerCalls): Promise<readonly Session[]> {
  const called = await calls.sessions("act");
  if (called.kind !== "document") {
    throw new Error(`not read: ${called.kind}`);
  }
  return called.value.sessions;
}

/** The answer 404 of a handle that is not one of the person's (CON-44.3). */
function notFound(): Response {
  return errorAnswer(
    404,
    errorMembers({
      code: "CYX_HTTP_ROUTE_NOT_FOUND",
      class: "not_found",
      message: "Not found.",
      retry_after_seconds: undefined,
    }),
  );
}

describe("the person's sessions", () => {
  test("con_44_1_the_test_case_17_the_list_is_read_as_ceyx_sessions", async () => {
    const server = new RecordingServer([jsonAnswer(TWO_SESSIONS)]);
    const sessions = await twoSessions(callsOf(server));
    expect(server.routes).toEqual([["GET", "/api/v1/me/sessions"]]);
    expect(server.causes).toEqual(["act"]);
    expect(sessions.map((session) => [session.device, session.current])).toEqual([
      ["computer", true],
      ["phone", false],
    ]);
  });

  test("con_44_1_a_list_over_64_kib_or_of_101_sessions_is_unreadable", async () => {
    const first = TWO_SESSIONS.sessions[0];
    const many = { ...TWO_SESSIONS, sessions: Array.from({ length: 101 }, () => first) };
    const padded = JSON.stringify(TWO_SESSIONS).replace(":", `:${" ".repeat(65_536)}`);
    const server = new RecordingServer([jsonAnswer(many), new Response(padded, { status: 200 })]);
    const calls = callsOf(server);
    expect(await calls.sessions("act")).toEqual({ kind: "unreadable", status: 200 });
    expect(await calls.sessions("act")).toEqual({ kind: "unreadable", status: 200 });
  });

  test("con_44_3_the_test_case_18_ending_a_session_deletes_its_handle", async () => {
    const server = new RecordingServer([
      jsonAnswer(TWO_SESSIONS),
      new Response(null, { status: 204 }),
    ]);
    const calls = callsOf(server);
    const phone = (await twoSessions(calls))[1];
    if (phone === undefined) {
      throw new Error("no phone");
    }
    expect(await calls.endSession(phone, "act")).toEqual({ kind: "document", value: "ended" });
    expect(server.routes[1]).toEqual(["DELETE", `/api/v1/me/sessions/${"0e".repeat(32)}`]);
    expect(server.causes[1]).toBe("act");
    expect(server.recorded[1]?.body).toBe("");
  });

  test("con_44_3_the_test_case_19_a_handle_not_the_persons_is_an_error_not_retried", async () => {
    const server = new RecordingServer([jsonAnswer(TWO_SESSIONS), notFound()]);
    const calls = callsOf(server);
    const computer = (await twoSessions(calls))[0];
    if (computer === undefined) {
      throw new Error("no computer");
    }
    const ending = await calls.endSession(computer, "act");
    expect(ending).toMatchObject({ kind: "error", status: 404 });
    expect(server.recorded).toHaveLength(2);
  });

  test("con_44_3_a_write_that_states_a_wait_is_not_retried_by_itself", async () => {
    const server = new RecordingServer([
      jsonAnswer(TWO_SESSIONS),
      errorAnswer(503, errorMembers()),
    ]);
    const calls = callsOf(server);
    const computer = (await twoSessions(calls))[0];
    if (computer === undefined) {
      throw new Error("no computer");
    }
    expect(await calls.endSession(computer, "act")).toMatchObject({ kind: "error", status: 503 });
    expect(server.recorded).toHaveLength(2);
  });
});

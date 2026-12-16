import { describe, expect, test } from "vitest";

import { ServerCalls } from "../../../src/server_client/calls/index";
import { FakeTimers, errorAnswer, errorMembers } from "../fakes";
import { RecordingServer, jsonAnswer, recordingPorts } from "./documents";

/** The calls of `server`, with waits that end at once. */
function callsOf(server: RecordingServer): ServerCalls {
  return new ServerCalls(recordingPorts(server, new FakeTimers()));
}

/** The provider's sign-out address the server sends the person to (SGN-7.1). */
const PROVIDER_SIGN_OUT =
  "https://idp.example.invalid/logout?client_id=ceyx&post_logout_redirect_uri=https%3A%2F%2Fceyx.example.invalid%2F";

/** A `ceyx.sign_out` with `members` added. */
function signedOut(members: Record<string, unknown> = {}): Record<string, unknown> {
  return { contract: "ceyx.sign_out", contract_version: "1.0.0", ...members };
}

describe("sign-out", () => {
  test("sgn_7_1_the_test_case_38_sign_out_is_one_post_signout_and_nothing_after", async () => {
    const server = new RecordingServer([jsonAnswer(signedOut({ address: PROVIDER_SIGN_OUT }))]);
    expect(await callsOf(server).signOut()).toEqual({
      kind: "document",
      value: { kind: "sent", address: PROVIDER_SIGN_OUT },
    });
    expect(server.routes).toEqual([["POST", "/signout"]]);
    const sent = server.recorded[0];
    expect(sent?.redirect).toBe("manual");
    expect(sent?.body).toBe("");
    expect(sent?.headers.get("Ceyx-Request")).toBeNull();
    expect(sent?.headers.get("Ceyx-Contract-Version")).toBeNull();
  });

  test("con_45_6_con_45_9_the_test_case_36_an_answer_without_address_is_sent_without_one", async () => {
    const server = new RecordingServer([jsonAnswer(signedOut())]);
    expect(await callsOf(server).signOut()).toEqual({
      kind: "document",
      value: { kind: "sent" },
    });
  });

  test("con_45_9_an_answer_that_is_not_ceyx_sign_out_is_unreadable", async () => {
    const server = new RecordingServer([
      jsonAnswer(signedOut({ address: PROVIDER_SIGN_OUT, token: "x" })),
      jsonAnswer({ contract: "ceyx.installation", contract_version: "1.0.0" }),
      new Response(null, { status: 204 }),
      new Response(null, { status: 303, headers: { Location: PROVIDER_SIGN_OUT } }),
    ]);
    const calls = callsOf(server);
    expect(await calls.signOut()).toEqual({ kind: "unreadable", status: 200 });
    expect(await calls.signOut()).toEqual({ kind: "unreadable", status: 200 });
    expect(await calls.signOut()).toEqual({ kind: "unreadable", status: 204 });
    expect(await calls.signOut()).toEqual({ kind: "unreadable", status: 303 });
  });

  test("sgn_7_1_a_refused_sign_out_and_no_answer_are_told_apart", async () => {
    const refused = errorMembers({
      code: "CYX_HTTP_ORIGIN",
      class: "not_allowed",
      message: "This request came from another site.",
      retry_after_seconds: undefined,
    });
    const server = new RecordingServer([errorAnswer(403, refused), "network_failure"]);
    const calls = callsOf(server);
    expect(await calls.signOut()).toMatchObject({ kind: "error", status: 403 });
    expect(await calls.signOut()).toEqual({ kind: "unreachable" });
    expect(server.recorded).toHaveLength(2);
  });
});

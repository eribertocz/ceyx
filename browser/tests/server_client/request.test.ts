import { describe, expect, test } from "vitest";

import { ServerCalls } from "../../src/server_client/calls/index";
import { ServerClient, browserPorts } from "../../src/server_client/index";
import { RequestClient } from "../../src/server_client/request";
import { testServerPorts } from "../../src/server_client/test_server/index";
import {
  FakeServer,
  FakeTimers,
  bytesOf,
  documentAnswer,
  errorAnswer,
  errorMembers,
  portsOf,
} from "./fakes";

/** A client of `server`, with waits that end at once and a randomness that always gives `value`. */
function clientOf(server: FakeServer, timers = new FakeTimers(), value = 0.5): ServerClient {
  return new ServerClient(portsOf(server, timers, () => value));
}

/** An answer `unavailable` that asks to wait `seconds`, with `members` added. */
function unavailable(seconds: number, members: Record<string, unknown> = {}): Response {
  return errorAnswer(503, errorMembers({ retry_after_seconds: seconds, ...members }));
}

describe("the headers of every request", () => {
  test("con_29_1_an_act_of_the_person_sends_act_and_a_timer_sends_auto", async () => {
    const server = new FakeServer([documentAnswer("{}"), documentAnswer("{}")]);
    const client = clientOf(server);
    await client.read("/capabilities", "act");
    await client.write("POST", "/entries", bytesOf("{}"), "auto");
    expect(server.sent.map((sent) => sent.headers.get("Ceyx-Request"))).toEqual(["act", "auto"]);
    expect(server.sent.map((sent) => [sent.method, sent.url])).toEqual([
      ["GET", "/api/v1/capabilities"],
      ["POST", "/api/v1/entries"],
    ]);
  });

  test("con_29_4_every_request_carries_the_contract_major", async () => {
    const server = new FakeServer([documentAnswer("{}"), documentAnswer("{}")]);
    const client = clientOf(server);
    await client.read("/capabilities", "act");
    await client.write("PUT", "/preferences", bytesOf("{}"), "act");
    expect(server.sent.map((sent) => sent.headers.get("Ceyx-Contract-Version"))).toEqual([
      "1",
      "1",
    ]);
    expect(server.sent[1]?.headers.get("Content-Type")).toBe("application/json");
  });

  test("con_29_1_a_retry_is_sent_with_auto", async () => {
    const server = new FakeServer([unavailable(2), documentAnswer("{}")]);
    await clientOf(server).read("/capabilities", "act");
    expect(server.sent.map((sent) => sent.headers.get("Ceyx-Request"))).toEqual(["act", "auto"]);
  });
});

describe("one retry of a read", () => {
  test("prf_5_2_the_test_case_24_a_read_that_fails_twice_is_retried_once_then_fails", async () => {
    const server = new FakeServer([unavailable(2), unavailable(2), documentAnswer("{}")]);
    const outcome = await clientOf(server).read("/capabilities", "act");
    expect(server.sent).toHaveLength(2);
    expect(outcome.kind).toBe("error");
    expect(outcome.kind === "error" && outcome.error.texts?.title).toBe(
      "error.adm_overloaded.title",
    );
  });

  test("prf_5_2_the_retry_of_a_read_gives_its_answer", async () => {
    const server = new FakeServer([unavailable(2), documentAnswer('{"a":1}')]);
    const outcome = await clientOf(server).read("/capabilities", "act");
    expect(outcome.kind).toBe("answer");
    expect(outcome.kind === "answer" && (await outcome.response.text())).toBe('{"a":1}');
  });

  test("prf_5_2_the_wait_is_the_seconds_of_the_answer_plus_0_to_50_percent", async () => {
    for (const [value, expected] of [
      [0, 2000],
      [0.5, 2500],
      [0.999, 2999],
    ] as const) {
      const timers = new FakeTimers();
      const server = new FakeServer([unavailable(2), documentAnswer("{}")]);
      await clientOf(server, timers, value).read("/capabilities", "act");
      expect(timers.lengths()).toEqual([expected]);
    }
  });

  test("prf_5_2_a_write_is_never_retried_by_itself", async () => {
    const server = new FakeServer([unavailable(2), documentAnswer("{}")]);
    const timers = new FakeTimers();
    const outcome = await clientOf(server, timers).write("POST", "/entries", bytesOf("{}"), "act");
    expect(server.sent).toHaveLength(1);
    expect(timers.lengths()).toEqual([]);
    expect(outcome.kind).toBe("error");
  });

  test("prf_5_2_an_error_without_a_wait_is_not_retried", async () => {
    const notFound = errorMembers({
      code: "CYX_HTTP_ROUTE_NOT_FOUND",
      class: "not_found",
      message: "Not found.",
      retry_after_seconds: undefined,
    });
    const server = new FakeServer([errorAnswer(404, notFound), documentAnswer("{}")]);
    const outcome = await clientOf(server).read("/nothing", "act");
    expect(server.sent).toHaveLength(1);
    expect(outcome.kind === "error" && outcome.error.error.code).toBe("CYX_HTTP_ROUTE_NOT_FOUND");
  });

  test("prf_5_2_a_read_asked_again_by_the_person_has_its_own_retry", async () => {
    const server = new FakeServer([
      unavailable(1),
      unavailable(1),
      unavailable(1),
      documentAnswer("{}"),
    ]);
    const client = clientOf(server);
    expect((await client.read("/capabilities", "act")).kind).toBe("error");
    expect((await client.read("/capabilities", "act")).kind).toBe("answer");
    expect(server.sent.map((sent) => sent.headers.get("Ceyx-Request"))).toEqual([
      "act",
      "auto",
      "act",
      "auto",
    ]);
  });

  test("prf_5_2_a_read_stopped_during_its_wait_is_not_sent_again", async () => {
    const timers = new FakeTimers(() => true);
    const server = new FakeServer([unavailable(2), documentAnswer("{}")]);
    const stop = new AbortController();
    const pending = clientOf(server, timers).read("/capabilities", "act", stop.signal);
    await new Promise((resolve) => setTimeout(resolve, 0));
    stop.abort();
    expect((await pending).kind).toBe("stopped");
    expect(server.sent).toHaveLength(1);
  });

  test("prf_5_2_a_read_without_an_answer_is_unreachable_and_not_retried", async () => {
    const server = new FakeServer(["network_failure", documentAnswer("{}")]);
    expect((await clientOf(server).read("/capabilities", "act")).kind).toBe("unreachable");
    expect(server.sent).toHaveLength(1);
  });

  test("prf_5_2_an_error_answer_whose_body_cannot_be_read_is_unreadable", async () => {
    const server = new FakeServer([new Response("", { status: 431 })]);
    const outcome = await clientOf(server).read("/capabilities", "act");
    expect(outcome).toEqual({ kind: "unreadable", status: 431 });
  });

  test("prf_5_2_a_not_modified_answer_is_an_answer", async () => {
    const server = new FakeServer([new Response(null, { status: 304 })]);
    const outcome = await clientOf(server).read("/capabilities", "act");
    expect(outcome.kind === "answer" && outcome.response.status).toBe(304);
  });
});

describe("no retry stacked on another", () => {
  test("prf_5_5_an_error_the_server_already_retried_is_not_retried_by_the_browser", async () => {
    const server = new FakeServer([unavailable(2, { retried: true }), documentAnswer("{}")]);
    const timers = new FakeTimers();
    const outcome = await clientOf(server, timers).read("/capabilities", "act");
    expect(server.sent).toHaveLength(1);
    expect(timers.lengths()).toEqual([]);
    expect(outcome.kind === "error" && outcome.error.error.retried).toBe(true);
  });

  test("prf_5_5_the_random_part_of_the_wait_comes_from_the_randomness_port", async () => {
    const lengths: number[] = [];
    for (const value of [0.1, 0.2, 0.3]) {
      const timers = new FakeTimers();
      const server = new FakeServer([unavailable(4), documentAnswer("{}")]);
      await clientOf(server, timers, value).read("/capabilities", "act");
      lengths.push(...timers.lengths());
    }
    expect(lengths).toEqual([4200, 4400, 4600]);
  });
});

describe("the listener of a read tried again after the limit (NAV-16.5)", () => {
  test("nav_16_5_the_listener_hears_the_seconds_stated_before_the_wait", async () => {
    const heard: string[] = [];
    const timers = new FakeTimers();
    const ports = portsOf(
      new FakeServer([unavailable(3), documentAnswer("{}")]),
      timers,
      () => 0.5,
    );
    const wrapped = {
      ...ports,
      wait: (milliseconds: number, signal?: AbortSignal) => {
        heard.push(`wait ${String(milliseconds)}`);
        return timers.wait(milliseconds, signal);
      },
    };
    const client = new RequestClient(wrapped, "/api/v1", (seconds) => {
      heard.push(`retrying ${String(seconds)}`);
    });
    const outcome = await client.read("/folders", "act");
    expect(outcome.kind).toBe("answer");
    expect(heard).toEqual(["retrying 3", "wait 3750"]);
  });

  test("nav_16_5_a_read_with_no_wait_and_a_write_tell_nothing", async () => {
    const heard: number[] = [];
    const server = new FakeServer([documentAnswer("{}"), unavailable(3)]);
    const client = new RequestClient(
      portsOf(server, new FakeTimers(), () => 0),
      "/api/v1",
      (s) => heard.push(s),
    );
    await client.read("/folders", "act");
    await client.write("POST", "/folders", bytesOf("{}"), "act");
    expect(heard).toEqual([]);
    expect(server.sent).toHaveLength(2);
  });

  test("nav_16_5_server_calls_hand_their_listener_to_their_reads", async () => {
    const heard: number[] = [];
    const server = new FakeServer([unavailable(2), unavailable(2)]);
    const calls = new ServerCalls(
      portsOf(server, new FakeTimers(), () => 0),
      (s) => heard.push(s),
    );
    const called = await calls.library().folders({}, "act");
    expect(called.kind).toBe("error");
    expect(heard).toEqual([2]);
  });
});

describe("the clock of the ports (NAV-15.6)", () => {
  test("nav_15_6_the_browser_ports_give_the_instant_now_in_milliseconds", () => {
    const before = Date.now();
    const now = browserPorts().now();
    expect(now).toBeGreaterThanOrEqual(before);
    expect(Number.isInteger(now)).toBe(true);
  });

  test("nav_15_6_the_test_server_gives_one_fixed_instant", () => {
    const ports = testServerPorts();
    expect(ports.now()).toBe(Date.UTC(2026, 11, 18, 10));
    expect(ports.now()).toBe(ports.now());
  });
});

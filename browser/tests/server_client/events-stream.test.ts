import { describe, expect, test } from "vitest";

import {
  type EventStream,
  type StreamListener,
  type StreamMessage,
  type StreamRefusal,
  ServerClient,
} from "../../src/server_client/index";
import {
  FakeServer,
  FakeTimers,
  errorAnswer,
  errorMembers,
  portsOf,
  seeded,
  settle,
  streamAnswer,
} from "./fakes";

/** The time without a byte after which a receiver reconnects: 45 s (CON-33.3). */
const IDLE = 45_000;

/** What a listener received. */
class Received implements StreamListener {
  readonly messages: StreamMessage[] = [];
  readonly refusals: StreamRefusal[] = [];

  message(message: StreamMessage): void {
    this.messages.push(message);
  }

  refused(refusal: StreamRefusal): void {
    this.refusals.push(refusal);
  }
}

/** A stream of `server` that holds the waits `held`, with `random`. */
function streamOf(
  server: FakeServer,
  timers: FakeTimers,
  random: () => number = () => 0.5,
  received = new Received(),
): EventStream {
  return new ServerClient(portsOf(server, timers, random)).events(received);
}

/** The reconnection delays asked: every wait but the watch of an idle stream. */
function delays(timers: FakeTimers): number[] {
  return timers.lengths((length) => length === IDLE);
}

describe("the event stream read with fetch", () => {
  test("con_33_1_the_stream_is_asked_with_fetch_auto_and_the_contract_major", async () => {
    const server = new FakeServer([streamAnswer([], true)]);
    const stream = streamOf(server, new FakeTimers((length) => length === IDLE));
    stream.start();
    await settle();
    stream.close();
    const sent = server.sent[0];
    expect([sent?.method, sent?.url]).toEqual(["GET", "/api/v1/events"]);
    expect(sent?.headers.get("Ceyx-Request")).toBe("auto");
    expect(sent?.headers.get("Ceyx-Contract-Version")).toBe("1");
    expect(sent?.headers.get("Accept")).toBe("text/event-stream");
    expect(sent?.headers.has("Last-Event-ID")).toBe(false);
  });

  test("rel_6_4_the_stream_of_a_tab_never_waits_for_that_of_another", async () => {
    const server = new FakeServer([streamAnswer([], true)]);
    const stream = streamOf(server, new FakeTimers((length) => length === IDLE));
    stream.start();
    await settle();
    stream.close();
    expect(server.sent[0]?.cache).toBe("no-store");
  });

  test("con_33_2_a_reconnection_sends_the_last_id_seen", async () => {
    const received = new Received();
    const server = new FakeServer([
      streamAnswer(["id: c1\nevent: a\ndata: {}\n\n", "id: c2\nevent: b\ndata: {}\n\n"]),
      streamAnswer([], true),
    ]);
    const stream = streamOf(
      server,
      new FakeTimers((length) => length === IDLE),
      undefined,
      received,
    );
    stream.start();
    await settle();
    stream.close();
    expect(received.messages.map((message) => message.id)).toEqual(["c1", "c2"]);
    expect(server.sent.map((sent) => sent.headers.get("Last-Event-ID"))).toEqual([null, "c2"]);
    expect(stream.lastEventId).toBe("c2");
  });

  test("con_33_3_a_stream_silent_for_45_seconds_reconnects", async () => {
    const timers = new FakeTimers((length) => length === IDLE);
    const server = new FakeServer([streamAnswer(["id: c1\ndata: {}\n\n"], true)]);
    server.answerNext(streamAnswer([], true));
    const stream = streamOf(server, timers);
    stream.start();
    await settle();
    expect(server.sent).toHaveLength(1);
    timers.asked
      .filter((wait) => wait.milliseconds === IDLE)
      .at(-1)
      ?.end();
    await settle();
    stream.close();
    expect(server.sent).toHaveLength(2);
    expect(server.sent[1]?.headers.get("Last-Event-ID")).toBe("c1");
  });
});

describe("the reconnection", () => {
  test("con_33_4_the_test_case_20_1000_streams_of_a_stopping_server_spread_over_10_seconds", async () => {
    const random = seeded(20);
    const timers = new FakeTimers((length) => length === IDLE);
    const servers: FakeServer[] = [];
    const streams: EventStream[] = [];
    for (let index = 0; index < 1000; index += 1) {
      const server = new FakeServer([
        streamAnswer([`id: c${index}\ndata: {}\n\n`, ": closing\n"], true),
        streamAnswer([], true),
      ]);
      const stream = streamOf(server, timers, random);
      stream.start();
      servers.push(server);
      streams.push(stream);
    }
    await settle();
    streams.forEach((stream) => stream.close());
    const waits = delays(timers);
    expect(waits).toHaveLength(1000);
    expect(waits.every((wait) => wait >= 0 && wait <= 10_000)).toBe(true);
    for (let second = 0; second < 10; second += 1) {
      const inSecond = waits.filter((wait) => wait >= second * 1000 && wait < (second + 1) * 1000);
      expect(inSecond.length).toBeGreaterThan(50);
    }
    servers.forEach((server, index) => {
      expect(server.sent.map((sent) => sent.headers.get("Last-Event-ID"))).toEqual([
        null,
        `c${index}`,
      ]);
      expect(server.sent[1]?.headers.get("Ceyx-Request")).toBe("auto");
    });
  });

  test("con_33_4_the_delay_doubles_after_each_failure_up_to_60_seconds", async () => {
    const timers = new FakeTimers((length) => length === IDLE);
    const server = new FakeServer([
      streamAnswer([]),
      "network_failure",
      "network_failure",
      new Response("", { status: 502 }),
      "network_failure",
      "network_failure",
      streamAnswer([]),
      streamAnswer([], true),
    ]);
    const stream = streamOf(server, timers, () => 0.999);
    stream.start();
    await settle();
    await settle();
    stream.close();
    expect(server.sent).toHaveLength(8);
    expect(delays(timers)).toEqual([9990, 19_980, 39_960, 59_940, 59_940, 59_940, 9990]);
  });

  test("con_33_4_the_delay_is_random_from_0", async () => {
    const timers = new FakeTimers((length) => length === IDLE);
    const server = new FakeServer([streamAnswer([": closing\n"]), streamAnswer([], true)]);
    const stream = streamOf(server, timers, () => 0);
    stream.start();
    await settle();
    stream.close();
    expect(delays(timers)).toEqual([0]);
    expect(server.sent).toHaveLength(2);
  });

  test("con_33_4_a_refused_stream_is_reported_and_waits_at_least_its_retry_after", async () => {
    const received = new Received();
    const timers = new FakeTimers((length) => length === IDLE);
    const tooMany = errorMembers({
      code: "CYX_EVENT_TOO_MANY_STREAMS",
      class: "too_many_requests",
      message: "Too many open windows receive events.",
      retry_after_seconds: 30,
    });
    const server = new FakeServer([errorAnswer(429, tooMany), streamAnswer([], true)]);
    const stream = streamOf(server, timers, () => 0.5, received);
    stream.start();
    await settle();
    stream.close();
    expect(received.refusals.map((refusal) => refusal.kind)).toEqual(["error"]);
    const refusal = received.refusals[0];
    expect(refusal?.kind === "error" && refusal.error.texts?.title).toBe(
      "error.event_too_many_streams.title",
    );
    expect(delays(timers)).toEqual([30_000]);
  });

  test("con_33_4_a_closed_stream_does_not_reconnect", async () => {
    const timers = new FakeTimers(() => true);
    const server = new FakeServer([streamAnswer([": closing\n"]), streamAnswer([], true)]);
    const stream = streamOf(server, timers);
    stream.start();
    await settle();
    stream.close();
    await settle();
    expect(server.sent).toHaveLength(1);
  });
});

import { describe, expect, test } from "vitest";

import type { CallEvent } from "../../../src/contracts/index";
import {
  FAILED,
  HEAD,
  SERVER_ASKS,
  VERIFIED,
  eventsOf,
  frame,
  joined,
  serverFrames,
  told,
  waiting,
  whatChanged,
} from "./support";

/** The last of `events`, which the test knows to be that the call broke. */
function broken(events: readonly CallEvent[]): CallEvent & { readonly kind: "broken" } {
  const last = events.at(-1);
  if (last?.kind !== "broken") {
    throw new Error(`the call did not break: ${events.map(told).join(", ")}`);
  }
  return last;
}

/** The fault that ends the call of `asks` asks whose frames are `frames`. */
function faultOf(asks: number, frames: readonly (Uint8Array | number)[]): string {
  return broken(eventsOf(asks, frames)).fault;
}

const head = frame("head", 0, JSON.stringify(HEAD));
const tail = frame("tail", 0, JSON.stringify(VERIFIED));
const end = frame("end", 0, '{"answered":1}');

describe("the call the server writes", () => {
  test("con_32_2_con_32_3_the_frames_of_four_streams_that_alternate_are_read", async () => {
    const events = eventsOf(SERVER_ASKS, await serverFrames());
    expect(events.map(told)).toEqual([
      "head 1",
      "head 0",
      "rows 1",
      "head 4",
      "rows 0",
      "beat",
      "head 3",
      "result 2",
      "rows 3",
      "rows 1",
      "tail 4",
      "head 5",
      "rows 5",
      "tail 1",
      "rows 0",
      "tail 3",
      "tail 0",
      "end",
    ]);
    expect(events.at(-1)).toEqual({ kind: "end", answered: 5, unanswered: [5] });
    const rowsOf = (ask: number): number[] =>
      events.flatMap((event) =>
        event.kind === "rows" && event.ask === ask ? [...event.bytes] : [],
      );
    expect(rowsOf(1)).toEqual([255, 255, 255, 255, 1, 5]);
    expect(rowsOf(0)).toEqual([2, 6, 7, 8]);
  });

  test("con_10_8_con_10_11_con_10_17_each_answer_says_its_state", async () => {
    const events = eventsOf(SERVER_ASKS, await serverFrames());
    const tails = events.flatMap((event) => (event.kind === "tail" ? [event.tail] : []));
    expect(tails.map((one) => (one.verdict === "verified" ? one.state : one.error.code))).toEqual([
      "no_results",
      "ready",
      "CYX_RCT_INVALID",
      "partial",
    ]);
    const ready = tails[1];
    expect(ready?.verdict === "verified" && ready.calculated?.[0]?.values).toEqual([
      { not_computed: "no_basis" },
    ]);
    expect(ready).not.toHaveProperty("columns");
    expect(ready).not.toHaveProperty("rows");
    const result = events.find((event) => event.kind === "result");
    expect(result?.kind === "result" && result.result.rows?.[0]?.[0]).toEqual({
      kind: "text",
      value: "Málaga",
    });
  });

  test("con_32_2_the_bytes_say_the_same_wherever_they_are_cut", async () => {
    const bytes = joined(await serverFrames());
    const said = (chunks: Uint8Array[]): string => JSON.stringify(eventsOf(SERVER_ASKS, chunks));
    const whole = said([bytes]);
    for (let at = 1; at < bytes.length; at += 1) {
      const isSame = said([bytes.subarray(0, at), bytes.subarray(at)]) === whole;
      expect(isSame, `cut at ${at}`).toBe(true);
    }
    expect(said(Array.from(bytes, (byte) => Uint8Array.of(byte)))).toBe(whole);
  }, 60_000);

  test("con_32_4_test_case_16_a_call_cut_between_two_frames_keeps_only_its_whole_answers", async () => {
    const frames = await serverFrames();
    const asked = Array.from({ length: SERVER_ASKS }, (_, ask) => ask);
    for (let count = 0; count < frames.length; count += 1) {
      const events = eventsOf(SERVER_ASKS, frames.slice(0, count));
      const whole = events.flatMap((event) =>
        event.kind === "result" || event.kind === "tail" ? [event.ask] : [],
      );
      expect(broken(events)).toEqual({
        kind: "broken",
        fault: "cut",
        unanswered: asked.filter((ask) => !whole.includes(ask)),
      });
    }
  });
});

describe("the order of the frames", () => {
  test("con_32_3_the_frames_of_one_ask_keep_their_order", () => {
    const rows = frame("rows", 0, Uint8Array.of(1));
    const result = frame("result", 0, waiting("a1"));
    for (const frames of [
      [rows],
      [tail],
      [head, head],
      [head, result],
      [result, result],
      [result, rows],
      [head, tail, rows],
      [head, tail, tail],
    ]) {
      expect(faultOf(1, frames)).toBe("out_of_order");
    }
    expect(faultOf(1, [frame("result", 1, waiting("a2"))])).toBe("out_of_order");
    expect(eventsOf(1, [head, tail, end]).map(told)).toEqual(["head 0", "tail 0", "end"]);
  });

  test("con_32_2_end_says_how_many_asks_were_answered", () => {
    const answer = frame("result", 0, waiting("a1"));
    expect(faultOf(1, [end])).toBe("wrong_count");
    expect(faultOf(1, [head, end])).toBe("wrong_count");
    expect(faultOf(1, [answer, frame("end", 0, '{"answered":0}')])).toBe("wrong_count");
    for (const payload of [
      "",
      "{}",
      "1",
      '{"answered":"1"}',
      '{"answered":1.5}',
      '{"answered":-1}',
      '{"answered":121}',
      '{"answers":1}',
      '{"answered":1,"more":1}',
    ]) {
      expect(faultOf(1, [answer, frame("end", 0, payload)]), payload).toBe("unreadable");
    }
    expect(eventsOf(0, [frame("end", 0, '{"answered":0}')])).toEqual([
      { kind: "end", answered: 0, unanswered: [] },
    ]);
  });

  test("con_32_2_con_32_4_test_case_41_an_ask_without_an_answer_is_told_by_a_good_end", () => {
    const answers = [frame("result", 0, waiting("a1")), frame("result", 2, waiting("a3"))];
    const good = eventsOf(3, [...answers, frame("end", 0, '{"answered":2}')]);
    expect(good.at(-1)).toEqual({ kind: "end", answered: 2, unanswered: [1] });
    const wrong = eventsOf(3, [...answers, frame("end", 0, '{"answered":3}')]);
    expect(wrong.map(told)).toEqual(["result 0", "result 2", "broken"]);
    expect(broken(wrong)).toEqual({ kind: "broken", fault: "wrong_count", unanswered: [1] });
  });

  test("con_32_3_con_32_4_a_fifth_open_stream_breaks_the_call", () => {
    const heads = Array.from({ length: 5 }, (_, ask) => frame("head", ask, JSON.stringify(HEAD)));
    expect(faultOf(5, heads.slice(0, 4))).toBe("cut");
    expect(faultOf(5, heads)).toBe("out_of_order");
    const fifth = frame("head", 4, JSON.stringify(HEAD));
    expect(faultOf(5, [...heads.slice(0, 4), tail, fifth])).toBe("cut");
  });

  test("con_32_4_test_case_41_the_stream_of_a_cancelled_ask_does_not_count_among_the_four", () => {
    const heads = Array.from({ length: 6 }, (_, ask) => frame("head", ask, JSON.stringify(HEAD)));
    const four = heads.slice(0, 4);
    const [fifth, sixth] = heads.slice(4);
    if (fifth === undefined || sixth === undefined) {
      throw new Error("six heads");
    }
    expect(faultOf(6, [...four, fifth])).toBe("out_of_order");
    expect(faultOf(6, [...four, 0, fifth])).toBe("cut");
    expect(faultOf(6, [...four, 0, fifth, sixth])).toBe("out_of_order");
    const onItsWay = frame("rows", 0, Uint8Array.of(1));
    expect(eventsOf(6, [...four, 0, onItsWay, fifth, tail]).map(told)).toEqual([
      "head 0",
      "head 1",
      "head 2",
      "head 3",
      "rows 0",
      "head 4",
      "tail 0",
      "broken",
    ]);
    const opened = eventsOf(6, [4, ...four, fifth, 0, sixth]);
    expect(broken(opened).fault).toBe("cut");
    expect(opened.map(told)).toContain("head 5");
  });

  test("con_32_2_a_beat_is_of_the_ask_0", () => {
    expect(faultOf(2, [frame("beat", 0)])).toBe("cut");
    expect(faultOf(2, [frame("beat", 1)])).toBe("out_of_order");
  });

  test("con_32_4_nothing_is_read_after_the_end_nor_after_a_fault", () => {
    const answer = frame("result", 0, waiting("a1"));
    expect(eventsOf(1, [answer, end, answer]).map(told)).toEqual(["result 0", "end"]);
    expect(eventsOf(1, [joined([answer, end, answer])]).map(told)).toEqual(["result 0", "end"]);
    const after = eventsOf(2, [joined([frame("tail", 0), answer]), answer]);
    expect(after).toEqual([{ kind: "broken", fault: "out_of_order", unanswered: [0, 1] }]);
  });
});

describe("the payloads of the frames", () => {
  /** What the one payload `fields` of `kind` says, in its place of a call. */
  function read(kind: "head" | "tail" | "result", fields: object): string {
    const before = kind === "tail" ? [head] : [];
    const events = eventsOf(1, [...before, frame(kind, 0, JSON.stringify(fields))]);
    const last = events.at(-1);
    return last?.kind === "broken" ? last.fault : "";
  }

  test("con_10_16_a_head_has_its_seven_fields_and_no_other", () => {
    expect(read("head", HEAD)).toBe("cut");
    for (const name of Object.keys(HEAD)) {
      const lacking = Object.fromEntries(Object.entries(HEAD).filter(([key]) => key !== name));
      expect(read("head", lacking), name).toBe("unreadable");
    }
    for (const more of [
      { state: "ready" },
      { calculated: [] },
      { fallback: { type: "table", reason: "cut_by_limit" } },
      { other: 1 },
      { part: "members" },
      { sequence: -1 },
    ]) {
      expect(read("head", { ...HEAD, ...more }), JSON.stringify(more)).toBe("unreadable");
    }
  });

  test("con_10_17_a_verified_tail_has_the_fields_of_its_state", () => {
    const partial = [{ role: "comparison", error: FAILED.error }];
    for (const more of [
      {},
      { state: "no_results" },
      { state: "partial", partial },
      { data_as_of: "2026-12-01T00:00:00Z", more: { remain: false } },
      { fallback: { type: "table", reason: "too_many_rows_to_calculate" } },
      whatChanged({ status: "not_kept" }),
    ]) {
      const events = eventsOf(1, [
        head,
        frame("tail", 0, JSON.stringify({ ...VERIFIED, ...more })),
      ]);
      expect(events.map(told), JSON.stringify(more)).toEqual(["head 0", "tail 0", "broken"]);
      expect(events[1]).toMatchObject({ tail: { ...VERIFIED, ...more } });
    }
    for (const more of [
      { state: "error" },
      { state: "partial" },
      { partial },
      { error: FAILED.error },
      { verdict: "perhaps" },
      { verdict: 1 },
      { ask: "a1" },
      { waiting_for: ["region"] },
    ]) {
      expect(read("tail", { ...VERIFIED, ...more }), JSON.stringify(more)).toBe("unreadable");
    }
    for (const name of ["state", "receipts", "confidence", "notices", "timing", "verdict"]) {
      const kept = Object.entries(VERIFIED).filter(([key]) => key !== name);
      expect(read("tail", Object.fromEntries(kept)), name).toBe("unreadable");
    }
  });

  test("con_10_17_con_13_10_a_failed_tail_has_its_error_its_times_and_nothing_else", () => {
    const events = eventsOf(1, [head, frame("tail", 0, JSON.stringify(FAILED)), end]);
    expect(events[1]).toEqual({ kind: "tail", ask: 0, tail: FAILED });
    expect(events[2]).toEqual({ kind: "end", answered: 1, unanswered: [] });
    const { receipts } = VERIFIED;
    expect(read("tail", { ...FAILED, receipts })).toBe("unreadable");
    expect(read("tail", { verdict: "failed", timing: FAILED.timing })).toBe("unreadable");
    expect(read("tail", { verdict: "failed", error: FAILED.error })).toBe("unreadable");
  });

  test("con_10_12_con_10_15_the_rows_of_then_have_the_columns_of_the_head", () => {
    const changed = {
      status: "paired",
      receipts: VERIFIED.receipts,
      confidence: "verifiable",
      notices: [],
      publication: "m1",
      pairs: [{ status: "new", now: 0 }],
    };
    const of = (rows: unknown): object => ({
      ...VERIFIED,
      ...whatChanged({ ...changed, rows }),
    });
    expect(read("tail", of([["North"]]))).toBe("cut");
    expect(read("tail", of([["North", "South"]]))).toBe("unreadable");
  });

  test("con_10_7_a_result_is_a_whole_document_of_its_contract", () => {
    expect(read("result", {})).toBe("unreadable");
    expect(read("result", { ...HEAD, state: "ready", timing: VERIFIED.timing })).toBe("unreadable");
    expect(read("result", FAILED.error)).toBe("unreadable");
    expect(eventsOf(1, [frame("result", 0, "[]")]).map(told)).toEqual(["broken"]);
    expect(eventsOf(1, [frame("head", 0, "[]")]).map(told)).toEqual(["broken"]);
    expect(eventsOf(1, [head, frame("tail", 0, "[]")]).map(told)).toEqual(["head 0", "broken"]);
  });
});

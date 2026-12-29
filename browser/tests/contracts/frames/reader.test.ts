import { describe, expect, test } from "vitest";

import type { CallEvent } from "../../../src/contracts/index";
import {
  type Frame,
  MOST_JSON_BYTES,
  MOST_PAYLOAD_BYTES,
} from "../../../src/contracts/frames/frame";
import { FrameReader } from "../../../src/contracts/frames/reader";
import {
  HEAD,
  KIND,
  SERVER_ASKS,
  VERIFIED,
  eventsOf,
  frame,
  header,
  joined,
  serverFrames,
  told,
  waiting,
} from "./support";

/** The frames `chunks` hold, and the fault that stops them. */
function read(chunks: readonly Uint8Array[]): [Frame[], string | undefined] {
  const frames: Frame[] = [];
  const reader = new FrameReader();
  let fault: string | undefined;
  for (const chunk of chunks) {
    fault = reader.push(chunk, (one) => frames.push(one));
  }
  return [frames, fault];
}

/** The fault that ends the call of `events`, if one does. */
function faultOf(events: readonly CallEvent[]): string | undefined {
  const last = events.at(-1);
  return last?.kind === "broken" ? last.fault : undefined;
}

describe("the bytes of a frame", () => {
  test("con_32_2_a_header_cut_at_each_of_its_9_bytes_is_read", () => {
    const bytes = frame("rows", 0x01020304, Uint8Array.of(7, 8));
    for (let at = 0; at <= 9; at += 1) {
      const [frames, fault] = read([bytes.subarray(0, at), bytes.subarray(at)]);
      expect(fault).toBeUndefined();
      expect(frames).toEqual([{ kind: "rows", ask: 0x01020304, payload: Uint8Array.of(7, 8) }]);
    }
  });

  test("con_32_2_each_kind_is_read_and_any_other_is_a_fault", () => {
    for (const [kind, byte] of Object.entries(KIND)) {
      expect(read([header(byte, 0, 0)])[0].map((one) => one.kind)).toEqual([kind]);
    }
    for (const byte of [0, 7, 255]) {
      expect(read([header(byte, 0, 0)])).toEqual([[], "unknown_kind"]);
    }
  });

  test("con_32_2_a_payload_has_at_most_1_mib_and_one_byte_more_is_a_wrong_length", () => {
    const longest = frame("rows", 0, new Uint8Array(MOST_PAYLOAD_BYTES).fill(1));
    const [frames, fault] = read([longest]);
    expect(fault).toBeUndefined();
    expect(frames[0]?.payload.length).toBe(1_048_576);
    expect(read([header(KIND.rows, 0, MOST_PAYLOAD_BYTES + 1)])).toEqual([[], "wrong_length"]);
    expect(read([header(KIND.rows, 0, 0xffffffff)])).toEqual([[], "wrong_length"]);
    expect(read([header(KIND.beat, 0, 1)])).toEqual([[], "wrong_length"]);
  });

  test("con_32_4_nothing_is_read_after_a_fault", () => {
    const reader = new FrameReader();
    const frames: Frame[] = [];
    const take = (one: Frame): number => frames.push(one);
    expect(reader.push(joined([frame("beat", 0), header(9, 0, 0)]), take)).toBe("unknown_kind");
    expect(reader.push(frame("beat", 0), take)).toBe("unknown_kind");
    expect(frames).toHaveLength(1);
  });

  test("con_32_2_the_rows_handed_over_are_in_memory_of_their_own_written_once", () => {
    const bytes = joined([
      frame("rows", 0, Uint8Array.of(1, 2)),
      frame("rows", 0, Uint8Array.of(3)),
    ]);
    const reader = new FrameReader();
    const handed: Uint8Array[] = [];
    reader.push(bytes, ({ payload }) => {
      expect(payload.byteOffset).toBe(0);
      expect(payload.buffer.byteLength).toBe(payload.length);
      handed.push(payload);
    });
    expect(handed.map((one) => [...one])).toEqual([[1, 2], [3]]);
    const [event] = eventsOf(1, [frame("head", 0, JSON.stringify(HEAD)), bytes]).slice(1);
    expect(event?.kind === "rows" && event.bytes.buffer.byteLength).toBe(2);
  });
});

describe("a JSON payload longer than a frame", () => {
  /** An answer whose payload has `length` bytes. */
  function ofLength(length: number): Uint8Array {
    const answer = waiting("a1");
    return new TextEncoder().encode(answer + " ".repeat(length - answer.length));
  }

  /** The frames of `payload`, of `kind`, each of `size` bytes but the last. */
  function pieces(
    kind: "result" | "head" | "tail",
    payload: Uint8Array,
    size: number,
  ): Uint8Array[] {
    const frames: Uint8Array[] = [];
    for (let at = 0; at <= payload.length; at += size) {
      frames.push(frame(kind, 0, payload.subarray(at, at + size)));
    }
    return frames;
  }

  test("con_10_18_it_comes_in_frames_of_1_mib_and_a_shorter_last_one", () => {
    for (const [length, count] of [
      [MOST_PAYLOAD_BYTES - 1, 1],
      [MOST_PAYLOAD_BYTES, 2],
      [MOST_PAYLOAD_BYTES + 1, 2],
      [MOST_JSON_BYTES, 17],
    ] as const) {
      const frames = pieces("result", ofLength(length), MOST_PAYLOAD_BYTES);
      expect(frames).toHaveLength(count);
      const events = eventsOf(1, [...frames, frame("end", 0, '{"answered":1}')]);
      expect(events.map(told), `${length}`).toEqual(["result 0", "end"]);
    }
  });

  test("con_10_18_one_byte_over_16_mib_is_a_wrong_length", () => {
    const frames = pieces("result", ofLength(MOST_JSON_BYTES + 1), MOST_PAYLOAD_BYTES);
    expect(faultOf(eventsOf(1, frames))).toBe("wrong_length");
  });

  test("con_10_18_an_answer_is_complete_with_its_last_frame", () => {
    const [first, last] = pieces("result", ofLength(MOST_PAYLOAD_BYTES), MOST_PAYLOAD_BYTES);
    if (first === undefined || last === undefined) {
      throw new Error("two frames");
    }
    expect(faultOf(eventsOf(1, [first]))).toBe("cut");
    const events = eventsOf(1, [first, last, frame("end", 0, '{"answered":1}')]);
    expect(events.map(told)).toEqual(["result 0", "end"]);
  });

  test("con_10_18_nothing_goes_between_the_frames_of_one_payload", () => {
    const [first] = pieces("result", ofLength(MOST_PAYLOAD_BYTES), MOST_PAYLOAD_BYTES);
    if (first === undefined) {
      throw new Error("two frames");
    }
    for (const between of [
      frame("beat", 0),
      frame("result", 1, waiting("a2")),
      frame("end", 0, '{"answered":0}'),
      frame("rows", 0),
      frame("tail", 0),
    ]) {
      const events = eventsOf(2, [first, between]);
      expect(events).toEqual([{ kind: "broken", fault: "out_of_order", unanswered: [0, 1] }]);
    }
  });

  test("con_10_18_a_head_in_two_frames_opens_its_stream", () => {
    const text = JSON.stringify(HEAD);
    const long = new TextEncoder().encode(text + " ".repeat(MOST_PAYLOAD_BYTES - text.length));
    const frames = pieces("head", long, MOST_PAYLOAD_BYTES);
    const rows = frame("rows", 0, Uint8Array.of(1));
    expect(eventsOf(1, [...frames, rows]).map(told)).toEqual(["head 0", "rows 0", "broken"]);
  });

  test("con_10_18_a_tail_in_two_frames_ends_its_stream", () => {
    const text = JSON.stringify(VERIFIED);
    const long = new TextEncoder().encode(text + " ".repeat(MOST_PAYLOAD_BYTES + 1 - text.length));
    const tails = pieces("tail", long, MOST_PAYLOAD_BYTES);
    expect(tails).toHaveLength(2);
    const head = frame("head", 0, JSON.stringify(HEAD));
    const events = eventsOf(1, [head, ...tails, frame("end", 0, '{"answered":1}')]);
    expect(events.map(told)).toEqual(["head 0", "tail 0", "end"]);
  });
});

/** The number of cases each property runs (ENG-5.6). */
const CASES = 10_000;

/** Numbers from 0 to 1 drawn from `seed`, always the same (a linear congruential generator). */
function numbersFrom(seed: number): () => number {
  let state = seed;
  return () => {
    state = (Math.imul(state, 1_664_525) + 1_013_904_223) >>> 0;
    return state / 2 ** 32;
  };
}

test("con_32_4_a_call_cut_anywhere_says_only_what_the_server_wrote", async () => {
  const seed = Math.floor(Math.random() * 2 ** 32);
  const next = numbersFrom(seed);
  const bytes = joined(await serverFrames());
  const good = eventsOf(SERVER_ASKS, [bytes]).map((event) => JSON.stringify(event));
  for (let count = 0; count < CASES; count += 1) {
    const cut = bytes.subarray(0, Math.floor(next() * bytes.length));
    const at = Math.floor(next() * cut.length);
    const events = eventsOf(SERVER_ASKS, [cut.subarray(0, at), cut.subarray(at)]);
    const last = events.pop();
    expect(last?.kind, `seed ${seed}`).toBe("broken");
    expect(
      events.map((event) => JSON.stringify(event)),
      `seed ${seed}`,
    ).toEqual(good.slice(0, events.length));
  }
}, 60_000);

/** What `event` answers, whatever the ask its header names; nothing for one that is no answer. */
function answerOf(event: CallEvent): string[] {
  switch (event.kind) {
    case "result":
      return [JSON.stringify(event.result)];
    case "head":
      return [JSON.stringify(event.head)];
    case "tail":
      return [JSON.stringify(event.tail)];
    default:
      return [];
  }
}

test("con_32_4_a_damaged_header_gives_no_answer_the_server_did_not_write", async () => {
  const seed = Math.floor(Math.random() * 2 ** 32);
  const next = numbersFrom(seed);
  const frames = await serverFrames();
  const written = new Set(eventsOf(SERVER_ASKS, frames).flatMap(answerOf));
  expect(written.size).toBeGreaterThan(8);
  let broken = 0;
  for (let count = 0; count < CASES; count += 1) {
    const damaged = Math.floor(next() * frames.length);
    const chunks = frames.map((one, index) => {
      const copy = one.slice();
      if (index === damaged) {
        const at = Math.floor(next() * 9);
        copy[at] = (copy[at] ?? 0) ^ (1 + Math.floor(next() * 255));
      }
      return copy;
    });
    const events = eventsOf(SERVER_ASKS, chunks);
    const answers = events.flatMap(answerOf);
    expect(
      answers.filter((answer) => !written.has(answer)),
      `seed ${seed}`,
    ).toEqual([]);
    broken += events.at(-1)?.kind === "broken" ? 1 : 0;
  }
  expect(broken, `seed ${seed}`).toBeGreaterThan(CASES / 2);
}, 60_000);

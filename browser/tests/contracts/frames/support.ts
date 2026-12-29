/**
 * What the tests of the frames share: the call both sides are compared with, and frames written by
 * hand.
 */

import { type CallEvent, CallReader } from "../../../src/contracts/index";
import { textOf } from "../node";

/** The bytes of the hexadecimal `text`. */
function fromHexadecimal(text: string): Uint8Array<ArrayBuffer> {
  const pairs = text.match(/../gu) ?? [];
  return Uint8Array.from(pairs, (pair) => Number.parseInt(pair, 16));
}

/** `parts` one after another. */
export function joined(parts: readonly Uint8Array[]): Uint8Array<ArrayBuffer> {
  return Uint8Array.from(parts.flatMap((part) => [...part]));
}

/** The frames of the call the server writes (`frames::tests::same_bytes` of its Contracts). */
export async function serverFrames(): Promise<Uint8Array<ArrayBuffer>[]> {
  const lines = (await textOf("browser/tests/contracts/frames/call.txt")).trimEnd().split("\n");
  return lines.map((line) => {
    const space = line.indexOf(" ");
    const header = line.slice(0, space);
    const payload = line.slice(space + 1);
    const bytes = header.startsWith("03")
      ? fromHexadecimal(payload)
      : new TextEncoder().encode(payload);
    return joined([fromHexadecimal(header), bytes]);
  });
}

/** The number of asks of that call; the last one is cancelled. */
export const SERVER_ASKS = 6;

/** The bytes of a kind in a header. */
export const KIND = { result: 1, head: 2, rows: 3, tail: 4, beat: 5, end: 6 } as const;

/** A header of `kind` for `ask`, which says a payload of `length` bytes. */
export function header(kind: number, ask: number, length: number): Uint8Array<ArrayBuffer> {
  const view = new DataView(new ArrayBuffer(9));
  view.setUint8(0, kind);
  view.setUint32(1, ask);
  view.setUint32(5, length);
  return new Uint8Array(view.buffer);
}

/** A frame of `kind` for `ask` with `payload`, a text or bytes. */
export function frame(
  kind: keyof typeof KIND,
  ask: number,
  payload: string | Uint8Array = "",
): Uint8Array<ArrayBuffer> {
  const bytes = typeof payload === "string" ? new TextEncoder().encode(payload) : payload;
  const whole = new Uint8Array(9 + bytes.length);
  whole.set(header(KIND[kind], ask, bytes.length));
  whole.set(bytes, 9);
  return whole;
}

/** Whether `text` is in NFC. */
export function isNfc(text: string): boolean {
  return text.normalize("NFC") === text;
}

/**
 * What a call of `asks` asks says, its response given in `chunks` and then ended; an ask among the
 * chunks, by its position, is cancelled there.
 */
export function eventsOf(asks: number, chunks: readonly (Uint8Array | number)[]): CallEvent[] {
  const events: CallEvent[] = [];
  const reader = new CallReader(asks, isNfc, (event) => events.push(event));
  for (const chunk of chunks) {
    if (typeof chunk === "number") {
      reader.cancel(chunk);
    } else {
      reader.push(chunk);
    }
  }
  reader.close();
  return events;
}

/** The kind of `event` and its ask, if it is of one. */
export function told(event: CallEvent): string {
  return "ask" in event ? `${event.kind} ${event.ask}` : event.kind;
}

/** The fields of a `head`. */
export const HEAD = {
  contract: "ceyx.panel_result",
  contract_version: "1.0.0",
  ask: "a1",
  panel: "sales",
  part: "values",
  sequence: 1,
  columns: [
    {
      name: "region",
      item: { place: "x", position: 0 },
      type: "text",
      nullable: false,
      label: "Region",
    },
  ],
};

/** The fields of a `tail` that says `verified`. */
export const VERIFIED = {
  verdict: "verified",
  state: "ready",
  receipts: [{ role: "values", receipt: "a.b.c", id: "r1", from_cache: true }],
  confidence: "verifiable",
  notices: [],
  timing: { ceyx_ms: 1, waited_ms: 2 },
};

/** The fields of a `tail` that says `failed`. */
export const FAILED = {
  verdict: "failed",
  error: {
    contract: "ceyx.error",
    contract_version: "1.0.0",
    code: "CYX_RCT_INVALID",
    class: "receipt_invalid",
    source: "ceyx",
    message: "Invented.",
    request_id: "01938f2a-5b6c-7d8e-9f01-23456789abcd",
  },
  timing: { ceyx_ms: 1, waited_ms: 2 },
};

/** An answer without rows, whose `ask` is `ask`. */
export function waiting(ask: string): string {
  const { columns: _columns, ...identity } = HEAD;
  const state = { state: "waiting_for_filter", waiting_for: ["region"], timing: VERIFIED.timing };
  return JSON.stringify({ ...identity, ask, ...state });
}

/** An object whose only field is `then`, with the value `value`: read, since none is written. */
export function whatChanged(value: object): object {
  return JSON.parse(`{"then":${JSON.stringify(value)}}`);
}

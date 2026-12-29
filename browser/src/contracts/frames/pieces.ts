/**
 * The pieces of a JSON payload of 1 MiB or more, which comes in several frames of its kind and ask:
 * each of exactly 1 MiB but the last, which is shorter (CON-10.18).
 */

import { type Frame, type FrameKind, MOST_JSON_BYTES, MOST_PAYLOAD_BYTES } from "./frame";

/** The pieces of one payload. */
export class Pieces {
  /** The kind of its frames. */
  readonly kind: FrameKind;
  readonly #parts: Uint8Array<ArrayBuffer>[] = [];
  #length = 0;

  /** The pieces of a payload of `kind`, none yet. */
  constructor(kind: FrameKind) {
    this.kind = kind;
  }

  /**
   * Adds the payload of `frame`, the next piece: the whole payload when it is the last one,
   * `more` when others follow, `too_long` when the whole is over 16 MiB.
   */
  add(frame: Frame): Uint8Array<ArrayBuffer> | "more" | "too_long" {
    this.#parts.push(frame.payload);
    this.#length += frame.payload.length;
    if (this.#length > MOST_JSON_BYTES) {
      return "too_long";
    }
    return frame.payload.length === MOST_PAYLOAD_BYTES ? "more" : this.#whole(frame.payload);
  }

  /** The whole payload, whose last piece is `last`. */
  #whole(last: Uint8Array<ArrayBuffer>): Uint8Array<ArrayBuffer> {
    if (this.#parts.length === 1) {
      return last;
    }
    const whole = new Uint8Array(this.#length);
    let at = 0;
    for (const part of this.#parts) {
      whole.set(part, at);
      at += part.length;
    }
    return whole;
  }
}

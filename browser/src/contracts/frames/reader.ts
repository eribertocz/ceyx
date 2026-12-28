/**
 * The frames of the bytes of a call, cut anywhere (CON-32.2). It holds one frame at most, the one
 * whose bytes are arriving, and writes each byte of a payload once, in its place.
 */

import {
  FRAME_HEADER_BYTES,
  FRAME_KINDS,
  type Frame,
  type FrameFault,
  type FrameKind,
  MOST_PAYLOAD_BYTES,
} from "./frame";

/** The place of the ask in the header. */
const ASK_AT = 1;
/** The place of the length in the header. */
const LENGTH_AT = 5;

/** A frame whose payload is arriving. */
interface Arriving {
  readonly kind: FrameKind;
  readonly ask: number;
  readonly payload: Uint8Array<ArrayBuffer>;
}

/** The reader of the frames of one call. */
export class FrameReader {
  /** The bytes of the header that is arriving. */
  readonly #header = new DataView(new ArrayBuffer(FRAME_HEADER_BYTES));
  /** The frame whose payload is arriving, once its header is whole. */
  #arriving: Arriving | undefined;
  /** How many bytes of the header, or of the payload, arrived. */
  #filled = 0;
  /** Why it reads no more. */
  #fault: FrameFault | undefined;

  /** Whether the bytes read so far end where a frame does. */
  get isWhole(): boolean {
    return this.#fault === undefined && this.#arriving === undefined && this.#filled === 0;
  }

  /**
   * Reads `bytes`, the next ones of the call, and gives `take` each frame they complete, as soon as
   * it is whole. The fault, when they are no frames: nothing is read after it.
   */
  push(bytes: Uint8Array, take: (frame: Frame) => void): FrameFault | undefined {
    let rest = bytes;
    while (this.#fault === undefined && rest.length > 0) {
      const used =
        this.#arriving === undefined
          ? this.#readHeader(rest)
          : this.#fill(this.#arriving.payload, rest);
      rest = rest.subarray(used);
      this.#give(take);
    }
    return this.#fault;
  }

  /** Reads the bytes of `rest` the header lacks, and what it says once it is whole. */
  #readHeader(rest: Uint8Array): number {
    const used = this.#fill(new Uint8Array(this.#header.buffer), rest);
    if (this.#filled < FRAME_HEADER_BYTES) {
      return used;
    }
    const kind = FRAME_KINDS[this.#header.getUint8(0) - 1];
    const length = this.#header.getUint32(LENGTH_AT);
    if (kind === undefined) {
      this.#fault = "unknown_kind";
    } else if (length > MOST_PAYLOAD_BYTES || (kind === "beat" && length > 0)) {
      this.#fault = "wrong_length";
    } else {
      const ask = this.#header.getUint32(ASK_AT);
      this.#arriving = { kind, ask, payload: new Uint8Array(length) };
      this.#filled = 0;
    }
    return used;
  }

  /** Writes into `target` the bytes of `rest` it lacks: how many. */
  #fill(target: Uint8Array, rest: Uint8Array): number {
    const taken = rest.subarray(0, target.length - this.#filled);
    target.set(taken, this.#filled);
    this.#filled += taken.length;
    return taken.length;
  }

  /** Gives `take` the frame that is arriving, when its payload is whole. */
  #give(take: (frame: Frame) => void): void {
    const frame = this.#arriving;
    if (frame !== undefined && this.#filled === frame.payload.length) {
      this.#arriving = undefined;
      this.#filled = 0;
      take(frame);
    }
  }
}

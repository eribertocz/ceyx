/**
 * One frame of a panel call: 9 bytes of header, 1 of its kind, 4 of the position of its ask and 4 of
 * the length of its payload, the numbers unsigned and big-endian; then the payload (CON-32.2).
 */

/** The bytes of the header of a frame. */
export const FRAME_HEADER_BYTES = 9;

/** The most bytes of the payload of a frame: 1 MiB. */
export const MOST_PAYLOAD_BYTES = 1_048_576;

/** The most bytes of a whole JSON payload, in however many frames it comes: 16 MiB (CON-10.18). */
export const MOST_JSON_BYTES = 16 * MOST_PAYLOAD_BYTES;

/** The kinds of a frame, in the order of their byte, from 1. */
export const FRAME_KINDS = ["result", "head", "rows", "tail", "beat", "end"] as const;

/** The kind of a frame. */
export type FrameKind = (typeof FRAME_KINDS)[number];

/** A frame, whole. */
export interface Frame {
  /** Its kind. */
  readonly kind: FrameKind;
  /** The position in `asks` of the ask it is of, from 0; 0 for a kind that is of none. */
  readonly ask: number;
  /** Its payload, in memory of its own, so that it can be given to a worker without a copy. */
  readonly payload: Uint8Array<ArrayBuffer>;
}

/** What makes the bytes of a call no frames (CON-32.4). */
export type FrameFault = "unknown_kind" | "wrong_length";

/**
 * The answers of a panel call, from its frames (CON-32.3, CON-32.4). The frames of different asks may
 * alternate; those of one ask keep their order. When something is not as the contract says, or the
 * response ends before its `end`, every ask without its whole answer is invalid, and the answers
 * already whole stay valid.
 */

import type { PanelResultDocument } from "../../../generated/contracts/panel_result";
import {
  type StreamHead,
  type StreamTail,
  readAnswered,
  readHead,
  readTail,
  readWhole,
} from "./answer";
import type { Frame, FrameFault } from "./frame";
import { Pieces } from "./pieces";
import { FrameReader } from "./reader";

/**
 * Why a call broke: its bytes, the response cut, a frame out of its order, one not readable, or an
 * `end` that gives another number than the asks answered.
 */
export type CallFault = FrameFault | "cut" | "out_of_order" | "unreadable" | "wrong_count";

/** What a call says, in the order it says it. */
export type CallEvent =
  | { readonly kind: "result"; readonly ask: number; readonly result: PanelResultDocument }
  | { readonly kind: "head"; readonly ask: number; readonly head: StreamHead }
  | { readonly kind: "rows"; readonly ask: number; readonly bytes: Uint8Array<ArrayBuffer> }
  | { readonly kind: "tail"; readonly ask: number; readonly tail: StreamTail }
  | { readonly kind: "beat" }
  | {
      readonly kind: "end";
      readonly answered: number;
      /** The asks without an answer, in increasing order: the ones cancelled, or to ask again. */
      readonly unanswered: readonly number[];
    }
  | {
      readonly kind: "broken";
      readonly fault: CallFault;
      /** The asks without their whole answer, in increasing order: none of them is drawn. */
      readonly unanswered: readonly number[];
    };

/** How far an ask is: its stream open, with its columns, or answered. */
type Progress =
  | { readonly kind: "open"; readonly columns: StreamHead["columns"] }
  | { readonly kind: "answered" };

/** The most asks whose stream is open at once (CON-32.3). */
const MOST_OPEN_STREAMS = 4;

/** The reader of one call. */
export class CallReader {
  readonly #frames = new FrameReader();
  /** The number of asks of the call. */
  readonly #asks: number;
  /** Whether a text is in NFC (CON-1.12). */
  readonly #isNfc: (text: string) => boolean;
  /** Takes what the call says. */
  readonly #take: (event: CallEvent) => void;
  /** The asks that have a frame. */
  readonly #progress = new Map<number, Progress>();
  /** The asks the browser cancelled. */
  readonly #cancelled = new Set<number>();
  /** The JSON payload whose frames are arriving, the only one held. */
  #arriving: { readonly ask: number; readonly pieces: Pieces } | undefined;
  /** Whether the call ended, or broke: nothing is read after it. */
  #isOver = false;

  /** The reader of a call of `asks` asks, which gives `take` what it says. */
  constructor(asks: number, isNfc: (text: string) => boolean, take: (event: CallEvent) => void) {
    this.#asks = asks;
    this.#isNfc = isNfc;
    this.#take = take;
  }

  /** Reads `bytes`, the next ones of the response, cut anywhere. */
  push(bytes: Uint8Array): void {
    if (this.#isOver) {
      return;
    }
    const fault = this.#frames.push(bytes, (frame) => {
      if (!this.#isOver) {
        this.#read(frame);
      }
    });
    if (fault !== undefined) {
      this.#break(fault);
    }
  }

  /**
   * Says that the ask `ask` was cancelled: whoever sends its cancellation calls this first. The
   * server may give its place to another stream, so its own, open or opened later, no longer counts
   * among the 4 (CON-32.4). Its frames that were on their way are still read.
   */
  cancel(ask: number): void {
    this.#cancelled.add(ask);
  }

  /** The response ended: the call broke when its `end` did not arrive. */
  close(): void {
    this.#break("cut");
  }

  /** Reads one frame. */
  #read(frame: Frame): void {
    if (!this.#isInOrder(frame)) {
      this.#break("out_of_order");
    } else if (frame.kind === "beat") {
      this.#take({ kind: "beat" });
    } else if (frame.kind === "end") {
      this.#end(frame);
    } else {
      this.#answer(frame);
    }
  }

  /**
   * Whether `frame` may come now: nothing goes between the frames of one JSON payload
   * (CON-10.18), and at most 4 asks that were not cancelled have an open stream (CON-32.3).
   */
  #isInOrder({ ask, kind }: Frame): boolean {
    if (this.#arriving !== undefined) {
      return ask === this.#arriving.ask && kind === this.#arriving.pieces.kind;
    }
    if (kind === "beat" || kind === "end") {
      return kind === "end" || ask === 0;
    }
    const progress = this.#progress.get(ask);
    if (kind === "rows" || kind === "tail") {
      return progress?.kind === "open";
    }
    const isFree =
      kind === "result" || this.#cancelled.has(ask) || this.#openStreams() < MOST_OPEN_STREAMS;
    return ask < this.#asks && progress === undefined && isFree;
  }

  /** How many asks have an open stream, the cancelled ones not counted. */
  #openStreams(): number {
    const asks = [...this.#progress];
    return asks.filter(([ask, { kind }]) => kind === "open" && !this.#cancelled.has(ask)).length;
  }

  /** Reads `frame`, which its ask awaits. */
  #answer(frame: Frame): void {
    const { ask, kind } = frame;
    if (kind === "rows") {
      this.#take({ kind, ask, bytes: frame.payload });
      return;
    }
    const pieces = this.#arriving?.pieces ?? new Pieces(kind);
    const payload = pieces.add(frame);
    this.#arriving = payload === "more" ? { ask, pieces } : undefined;
    if (payload === "too_long") {
      this.#break("wrong_length");
    } else if (payload !== "more") {
      this.#say(ask, this.#eventOf({ ask, kind, payload }));
    }
  }

  /** Says `event`, all that a payload of `ask` holds, or breaks when it is `undefined`. */
  #say(ask: number, event: CallEvent | undefined): void {
    if (event === undefined) {
      this.#break("unreadable");
      return;
    }
    const isHead = event.kind === "head";
    this.#progress.set(
      ask,
      isHead ? { kind: "open", columns: event.head.columns } : { kind: "answered" },
    );
    this.#take(event);
  }

  /**
   * What `frame`, whose payload is whole, says of its ask; `undefined` when its payload does not have
   * the form of the contract.
   */
  #eventOf({ ask, kind, payload }: Frame): CallEvent | undefined {
    if (kind === "result") {
      const result = readWhole(payload, this.#isNfc);
      return result === undefined ? undefined : { kind, ask, result };
    }
    if (kind === "head") {
      const head = readHead(payload, this.#isNfc);
      return head === undefined ? undefined : { kind, ask, head };
    }
    const progress = this.#progress.get(ask);
    const columns = progress?.kind === "open" ? progress.columns : [];
    const tail = readTail(payload, columns, this.#isNfc);
    return tail === undefined ? undefined : { kind: "tail", ask, tail };
  }

  /** Reads the last frame: it says how many asks were answered. */
  #end(frame: Frame): void {
    const answered = readAnswered(frame.payload);
    const unanswered = this.#unanswered();
    if (answered === undefined) {
      this.#break("unreadable");
    } else if (answered !== this.#asks - unanswered.length) {
      this.#break("wrong_count");
    } else {
      this.#isOver = true;
      this.#take({ kind: "end", answered, unanswered });
    }
  }

  /** Ends the reading by `fault`, unless the call is over. */
  #break(fault: CallFault): void {
    if (!this.#isOver) {
      this.#isOver = true;
      this.#take({ kind: "broken", fault, unanswered: this.#unanswered() });
    }
  }

  /** The asks without their whole answer. */
  #unanswered(): number[] {
    const asks = Array.from({ length: this.#asks }, (_, ask) => ask);
    return asks.filter((ask) => this.#progress.get(ask)?.kind !== "answered");
  }
}

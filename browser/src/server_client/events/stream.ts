/**
 * The event stream of the browser application (CON-33): read with `fetch` streaming, never with
 * `EventSource`, so that `Ceyx-Request: auto` is sent (CON-33.1); the last `id` seen is sent
 * again in `Last-Event-ID` (CON-33.2); a stream silent for 45 seconds is reconnected (CON-33.3);
 * every reconnection waits a random delay of 0 to 10 seconds, doubled after each failed
 * reconnection up to 60 seconds, and at least the wait a refusal states (CON-33.4, PRF-5.5).
 */
import type { ShownError } from "../error";
import { LAST_EVENT_ID_HEADER, requestHeaders } from "../headers";
import type { Ports } from "../ports";
import { outcomeOf } from "../request";
import { EventStreamParser, type StreamMessage } from "./parse";
import { ReconnectionDelay } from "./delay";

/** The time without a byte after which a receiver reconnects, in milliseconds (CON-33.3). */
export const IDLE_MILLISECONDS = 45_000;

/** The media type of an event stream (CON-33.1). */
const EVENT_STREAM_MEDIA_TYPE = "text/event-stream";

/** The status of an opened stream. */
const OK = 200;

/** Milliseconds in a second. */
const MILLISECONDS_PER_SECOND = 1000;

/** Why the stream was not opened: an error answer, read or not, or no answer at all. */
export type StreamRefusal =
  | { readonly kind: "error"; readonly status: number; readonly error: ShownError }
  | { readonly kind: "unreadable"; readonly status: number }
  | { readonly kind: "unreachable" };

/** What a stream gives its receiver. */
export interface StreamListener {
  /** A message of the stream, in order. */
  message(message: StreamMessage): void;
  /** An attempt to open the stream that failed; the stream tries again by itself. */
  refused(refusal: StreamRefusal): void;
}

/** How one connection ended: it was open and ended, or it never opened. */
type Ending =
  { readonly kind: "ended" } | { readonly kind: "failed"; readonly waitAtLeast: number };

/** The event stream at one address, which reconnects by itself until it is closed. */
export class EventStream {
  readonly #ports: Ports;
  readonly #url: string;
  readonly #listener: StreamListener;
  readonly #closing = new AbortController();
  #lastEventId = "";
  #started = false;

  /** The stream of `url`, through `ports`, whose messages go to `listener`. */
  constructor(ports: Ports, url: string, listener: StreamListener) {
    this.#ports = ports;
    this.#url = url;
    this.#listener = listener;
  }

  /** The last `id` the stream gave, sent again when it reconnects (CON-33.2). */
  get lastEventId(): string {
    return this.#lastEventId;
  }

  /** Opens the stream, once; it then reconnects by itself until [`close`]. */
  start(): void {
    if (this.#started) {
      return;
    }
    this.#started = true;
    void this.#run();
  }

  /** Closes the stream; it does not reconnect. */
  close(): void {
    this.#closing.abort();
  }

  /** Connects, then reconnects after each ending, until the stream is closed. */
  async #run(): Promise<void> {
    const delay = new ReconnectionDelay(this.#ports.random);
    let ending = await this.#connect();
    while (!this.#closing.signal.aborted) {
      const wait = Math.max(delay.next(), ending.kind === "failed" ? ending.waitAtLeast : 0);
      await this.#ports.wait(wait, this.#closing.signal);
      if (this.#closing.signal.aborted) {
        return;
      }
      ending = await this.#connect();
      if (ending.kind === "failed") {
        delay.failed();
      } else {
        delay.opened();
      }
    }
  }

  /** One connection: opens the stream and reads it until it ends. */
  async #connect(): Promise<Ending> {
    const connection = new AbortController();
    const stop = (): void => connection.abort();
    this.#closing.signal.addEventListener("abort", stop, { once: true });
    try {
      const opened = await this.#open(connection.signal);
      if (opened.kind === "refused") {
        this.#report(opened.refusal);
        return { kind: "failed", waitAtLeast: waitOf(opened.refusal) };
      }
      await this.#read(opened.body, connection);
      return { kind: "ended" };
    } finally {
      connection.abort();
      this.#closing.signal.removeEventListener("abort", stop);
    }
  }

  /** Asks for the stream: its body, or why it was refused. */
  async #open(signal: AbortSignal): Promise<Opened> {
    const more: Record<string, string> = { Accept: EVENT_STREAM_MEDIA_TYPE };
    if (this.#lastEventId !== "") {
      more[LAST_EVENT_ID_HEADER] = this.#lastEventId;
    }
    let response: Response;
    try {
      response = await this.#ports.fetch(this.#url, {
        method: "GET",
        // Else Firefox makes the stream of a second tab wait for the end of the first, which has
        // none (REL-6.4: every stream says the mode of its server).
        cache: "no-store",
        headers: requestHeaders("auto", more),
        signal,
      });
    } catch {
      return { kind: "refused", refusal: { kind: "unreachable" } };
    }
    const outcome = await outcomeOf(response);
    if (outcome.kind === "error" || outcome.kind === "unreadable") {
      return { kind: "refused", refusal: outcome };
    }
    const streamed = response.headers.get("Content-Type")?.startsWith(EVENT_STREAM_MEDIA_TYPE);
    if (response.status !== OK || streamed !== true || response.body === null) {
      await response.body?.cancel();
      return { kind: "refused", refusal: { kind: "unreadable", status: response.status } };
    }
    return { kind: "open", body: response.body };
  }

  /** Reads `body` until it ends, breaks, stays silent for too long or says `: closing`. */
  async #read(body: ReadableStream<Uint8Array>, connection: AbortController): Promise<void> {
    const reader = body.getReader();
    const decoder = new TextDecoder();
    const parser = new EventStreamParser(this.#lastEventId);
    try {
      for (;;) {
        const chunk = await this.#nextChunk(reader, connection.signal);
        if (chunk === undefined) {
          return;
        }
        for (const item of parser.push(decoder.decode(chunk, { stream: true }))) {
          if (item.kind === "closing") {
            return;
          }
          this.#lastEventId = parser.lastEventId;
          this.#deliver(item.message);
        }
        this.#lastEventId = parser.lastEventId;
      }
    } catch {
      return;
    } finally {
      await reader.cancel().catch(() => undefined);
    }
  }

  /** The next chunk of `reader`; none when it ends or nothing came for 45 seconds. */
  async #nextChunk(
    reader: ReadableStreamDefaultReader<Uint8Array>,
    signal: AbortSignal,
  ): Promise<Uint8Array | undefined> {
    const idle = new AbortController();
    const silent = this.#ports
      .wait(IDLE_MILLISECONDS, AbortSignal.any([idle.signal, signal]))
      .then(() => undefined);
    const read = reader.read().then((result) => (result.done ? undefined : result.value));
    try {
      return await Promise.race([read, silent]);
    } finally {
      idle.abort();
    }
  }

  /** Gives `message` to the receiver; a receiver that fails does not stop the stream. */
  #deliver(message: StreamMessage): void {
    try {
      this.#listener.message(message);
    } catch {
      // PRI-18: a receiver that fails stays local; the stream goes on.
    }
  }

  /** Gives `refusal` to the receiver; a receiver that fails does not stop the stream. */
  #report(refusal: StreamRefusal): void {
    try {
      this.#listener.refused(refusal);
    } catch {
      // PRI-18: a receiver that fails stays local; the stream goes on.
    }
  }
}

/** The outcome of asking for the stream. */
type Opened =
  | { readonly kind: "open"; readonly body: ReadableStream<Uint8Array> }
  | { readonly kind: "refused"; readonly refusal: StreamRefusal };

/** The wait `refusal` states, in milliseconds: never shortened (CON-13.11). */
function waitOf(refusal: StreamRefusal): number {
  const seconds = refusal.kind === "error" ? refusal.error.error.retry_after_seconds : undefined;
  return (seconds ?? 0) * MILLISECONDS_PER_SECOND;
}

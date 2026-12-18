/**
 * The session part of the Shell in 0.2.0: it reads the event stream (CON-33) and holds the
 * session warning (SGN-4.4, SGN-4.7). `session_ending` opens the warning, or replaces the one
 * open; its time left follows the time from its arrival and, not answered, stays at 0 until
 * `session_ended`, which closes it (NAV-1.6). "Continue" before an idle end sends
 * `GET /api/v1/capabilities` as an act (SGN-4.8) and closes; before the longest life it goes, in
 * the same tab, to Sign-in with the place of the page (SGN-3). Nothing else is sent: a warning
 * not answered changes nothing (SGN-10.1).
 */
import type { TextWithArguments } from "../../base_components";
import {
  ServerClient,
  type EventStream,
  type Ports,
  type StreamMessage,
} from "../../server_client";
import { ServerCalls } from "../../server_client/calls/index";
import { eventOf } from "./event";
import {
  secondsLeftAt,
  signInAddress,
  timeLeftText,
  untilNextSecond,
  type Warning,
} from "./warning";

/** What the session part takes from the Shell. */
export interface SessionOptions {
  /** The ports of the server client. */
  readonly ports: Ports;
  /** The monotonic clock of the page, in milliseconds. */
  readonly now: () => number;
  /** The path and query of the page now. */
  readonly place: () => string;
  /** Goes to `address`, replacing the page. */
  readonly leave: (address: string) => void;
}

/** The session part: the event stream it reads and the warning it shows. */
export class Session {
  /** The warning open, if any. */
  warning: Warning | undefined = $state(undefined);

  /** The whole seconds left of the warning open. */
  secondsLeft = $state(0);

  readonly #options: SessionOptions;
  readonly #stream: EventStream;
  #ticking = new AbortController();

  /** The session part of `options`; its stream opens on [`start`]. */
  constructor(options: SessionOptions) {
    this.#options = options;
    this.#stream = new ServerClient(options.ports).events({
      message: (message) => {
        void this.heard(message);
      },
      refused: () => undefined,
    });
  }

  /** The text of the time left of the warning open, if any (NAV-1.6). */
  get timeLeft(): TextWithArguments | undefined {
    return this.warning === undefined ? undefined : timeLeftText(this.secondsLeft);
  }

  /** Opens the event stream. */
  start(): void {
    this.#stream.start();
  }

  /** Closes the event stream and stops following the time. */
  stop(): void {
    this.#stream.close();
    this.#ticking.abort();
  }

  /**
   * Hears `message` of the stream: `session_ending`, the one event with a detail, opens the
   * warning; `session_ended` closes it.
   */
  async heard(message: StreamMessage): Promise<void> {
    const event = await eventOf(message);
    const detail = event?.detail;
    if (detail !== undefined) {
      this.#open({
        end: detail.end,
        secondsLeft: detail.seconds_left,
        arrivedAt: this.#options.now(),
      });
    } else if (event?.event === "session_ended") {
      this.#close();
    }
  }

  /** "Continue" (SGN-4.7); nothing when no warning is open. */
  continue(): void {
    const warning = this.warning;
    if (warning === undefined) {
      return;
    }
    if (warning.end === "idle") {
      void new ServerCalls(this.#options.ports).capabilities().ask("act");
      this.#close();
    } else {
      this.#options.leave(signInAddress(this.#options.place()));
    }
  }

  /** Shows `warning`, in the place of the one open. */
  #open(warning: Warning): void {
    this.#ticking.abort();
    this.#ticking = new AbortController();
    this.warning = warning;
    this.secondsLeft = secondsLeftAt(warning, warning.arrivedAt);
    void this.#follow(warning, this.#ticking.signal);
  }

  /** Closes the warning open. */
  #close(): void {
    this.#ticking.abort();
    this.warning = undefined;
  }

  /** Follows the time left of `warning`, second by second, until it is 0 or `signal` aborts. */
  async #follow(warning: Warning, signal: AbortSignal): Promise<void> {
    for (;;) {
      const wait = untilNextSecond(warning, this.#options.now());
      if (wait === undefined) {
        return;
      }
      await this.#options.ports.wait(wait, signal);
      if (signal.aborted) {
        return;
      }
      this.secondsLeft = secondsLeftAt(warning, this.#options.now());
    }
  }
}

/**
 * What the trace of Chromium says of a press and of a movement (PRF-8.5, UXQ-5.3): when the
 * first frame after a press was shown, the longest task of the main thread meanwhile, and how
 * many of the frames of a movement came in time.
 */

/** An event of the trace, as far as it is read here. */
export interface TraceEvent {
  /** Its name. */
  readonly name: string;
  /** Its phase: `X` whole, `b` a start, `I` an instant, `M` about the trace itself. */
  readonly ph: string;
  /** Its process. */
  readonly pid: number;
  /** Its thread. */
  readonly tid: number;
  /** Its instant, in microseconds. */
  readonly ts: number;
  /** How long it took, in microseconds, when it is whole. */
  readonly dur?: number;
  /** What it says. */
  readonly args?: {
    readonly name?: string;
    readonly data?: {
      readonly type?: string;
      readonly duration?: number;
      readonly interactionId?: number;
      readonly commitFinishTime?: number;
    };
  };
}

/** The categories of the trace that hold what is read here. */
export const CATEGORIES = [
  "devtools.timeline",
  "disabled-by-default-devtools.timeline",
  "disabled-by-default-devtools.timeline.frame",
  "toplevel",
];

/** The time between two frames of a screen of 60 Hz, in milliseconds. */
const FRAME = 1_000 / 60;

/** The part of the frames that must come in time (PRF-1.1). */
const IN_TIME = 0.95;

/** The longest a frame may take, in milliseconds (PRF-1.1). */
const LONGEST_FRAME = 50;

/** What a press cost. */
export interface Press {
  /** From the press to the frame that first showed its answer, in milliseconds. */
  readonly answered: number;
  /** Whether that frame was drawn anew: a press that draws nothing gives no visible answer. */
  readonly isVisible: boolean;
  /** The longest task of the main thread from the press on, in milliseconds. */
  readonly longestTask: number;
}

/** The events of the trace `bytes`. */
export function eventsOf(bytes: Uint8Array): readonly TraceEvent[] {
  const trace = JSON.parse(new TextDecoder().decode(bytes)) as {
    readonly traceEvents: readonly TraceEvent[];
  };
  return trace.traceEvents;
}

/** Whether `event` is of the thread `other` is of. */
function isBeside(event: TraceEvent, other: TraceEvent): boolean {
  return event.pid === other.pid && event.tid === other.tid;
}

/**
 * The one press of the trace `events`, or none when it holds none. The events of one press
 * (`pointerdown`, `pointerup`, `click`) have one `interactionId`; its time is that of the slowest,
 * from the input of the person to the next frame, as Event Timing defines it.
 */
export function pressOf(events: readonly TraceEvent[]): Press | undefined {
  const timings = events.filter(
    (event) =>
      event.name === "EventTiming" &&
      event.ph === "b" &&
      (event.args?.data?.interactionId ?? 0) > 0,
  );
  const first = timings[0];
  if (first === undefined) {
    return undefined;
  }
  const start = Math.min(...timings.map((event) => event.ts));
  const tasks = events
    .filter(
      (event) =>
        event.name === "RunTask" && isBeside(event, first) && event.ts + (event.dur ?? 0) >= start,
    )
    .map((event) => (event.dur ?? 0) / 1_000);
  return {
    answered: Math.max(...timings.map((event) => event.args?.data?.duration ?? 0)),
    isVisible: timings.some((event) => event.args?.data?.commitFinishTime !== undefined),
    longestTask: Math.max(0, ...tasks),
  };
}

/** The frames of a movement. */
export interface Frames {
  /** How many there were. */
  readonly count: number;
  /** The part of them that came in time: one refresh of the screen after the one before. */
  readonly inTime: number;
  /** The longest time between two, in milliseconds. */
  readonly longest: number;
}

/**
 * The frames drawn in the trace `events`. The instant of a frame wavers by a part of a
 * millisecond around the refresh of the screen, so a frame is in time when it came at the next
 * refresh, and late when it missed one.
 */
export function framesOf(events: readonly TraceEvent[]): Frames {
  const drawn = events
    .filter((event) => event.name === "DrawFrame")
    .map((event) => event.ts / 1_000)
    .sort((one, other) => one - other);
  const times = drawn.slice(1).map((instant, index) => instant - (drawn[index] ?? instant));
  const inTime = times.filter((time) => Math.round(time / FRAME) <= 1).length;
  return {
    count: times.length,
    inTime: times.length === 0 ? 0 : inTime / times.length,
    longest: Math.max(0, ...times),
  };
}

/** Whether `frames`, over `lasted` milliseconds, are 60 a second as PRF-1.1 defines it. */
export function isSmooth(frames: Frames, lasted: number): boolean {
  const expected = lasted / FRAME;
  return (
    frames.count >= expected * IN_TIME &&
    frames.inTime >= IN_TIME &&
    frames.longest <= LONGEST_FRAME
  );
}

/** The value of `values` that 95 in a hundred of them do not pass; none for no value. */
export function percentile95(values: readonly number[]): number | undefined {
  const sorted = [...values].sort((one, other) => one - other);
  return sorted[Math.ceil(sorted.length * 0.95) - 1];
}

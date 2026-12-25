/**
 * What the trace of Chromium says of a press and of a movement (PRF-8.5, UXQ-5.3): when the
 * first frame after a press was shown, the longest task of the main thread meanwhile, and how
 * many of the frames of a movement came in time.
 */

/** An event of the trace, as far as it is read here. */
export interface TraceEvent {
  /** Its name. */
  readonly name: string;
  /** Its phase: `X` whole, `b` a start, `n` a change, `e` an end, `I` an instant, `M` the trace. */
  readonly ph: string;
  /** Its process. */
  readonly pid: number;
  /** Its thread. */
  readonly tid: number;
  /** Its instant, in microseconds. */
  readonly ts: number;
  /** How long it took, in microseconds, when it is whole. */
  readonly dur?: number;
  /** What tells apart what happens at once, such as two animations. */
  readonly id2?: { readonly local?: string };
  /** What it says. */
  readonly args?: {
    readonly name?: string;
    readonly data?: {
      readonly nodeName?: string;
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
  "blink.animations",
  "toplevel",
];

/** The time between two frames of a screen of 60 Hz, in milliseconds. */
const FRAME = 1_000 / 60;

/** What a press cost. */
export interface Press {
  /** From the press to the frame that first showed its answer, in milliseconds. */
  readonly answered: number;
  /** Whether that frame was drawn anew: a press that draws nothing gives no visible answer. */
  readonly isVisible: boolean;
  /** The longest task of the main thread from the press on, in milliseconds. */
  readonly longestTask: number;
  /** How long the browser collected all its garbage meanwhile, in milliseconds; 0 when it did not. */
  readonly collected: number;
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
  const collections = events
    .filter((event) => event.name === "MajorGC" && isBeside(event, first) && event.ts >= start)
    .map((event) => (event.dur ?? 0) / 1_000);
  return {
    answered: Math.max(...timings.map((event) => event.args?.data?.duration ?? 0)),
    isVisible: timings.some((event) => event.args?.data?.commitFinishTime !== undefined),
    longestTask: Math.max(0, ...tasks),
    collected: collections.reduce((sum, time) => sum + time, 0),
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

/**
 * How many in a hundred of the frames of `frames`, over `lasted` milliseconds, did not come in
 * time (PRF-1.1). A frame that was never drawn is late too: they are counted against those that
 * a screen of 60 Hz shows in that time.
 */
export function lateFrames(frames: Frames, lasted: number): number {
  const due = Math.max(frames.count, Math.floor(lasted / FRAME));
  return due === 0 ? 0 : (1 - (frames.count * frames.inTime) / due) * 100;
}

/**
 * The time `time` between two frames, in milliseconds, as the refreshes of the screen it took: the
 * instant of a frame wavers by a part of a millisecond around them (`framesOf`).
 */
export function inRefreshes(time: number): number {
  return (Math.round(time / FRAME) * 1_000) / 60;
}

/** What was drawn of a movement. */
export interface Moved {
  /** Its frames. */
  readonly frames: Frames;
  /** How long it lasted, in milliseconds. */
  readonly lasted: number;
}

/**
 * What the trace `events` drew of the movement of the elements that `moves` names, as Chromium
 * writes them (`DIV class='ceyx-layer'`): from the instant the first of them ran until the last one
 * ended, so that what came before it, which is of the press, is not in it. None when nothing moved.
 */
export function movedOf(events: readonly TraceEvent[], moves: RegExp): Moved | undefined {
  const animations = events.filter((event) => event.name === "Animation");
  const spans = animations
    .filter((event) => event.ph === "b" && moves.test(event.args?.data?.nodeName ?? ""))
    .flatMap((begun) => {
      const own = animations.filter(
        (event) =>
          event.pid === begun.pid && event.id2?.local === begun.id2?.local && event.ts >= begun.ts,
      );
      const end = own.find((event) => event.ph === "e")?.ts;
      const ran = own.find((event) => event.ph === "n" && event.ts <= (end ?? 0))?.ts;
      return end === undefined ? [] : [{ start: ran ?? begun.ts, end }];
    });
  if (spans.length === 0) {
    return undefined;
  }
  const start = Math.min(...spans.map((span) => span.start));
  const end = Math.max(...spans.map((span) => span.end));
  return {
    frames: framesBetween(events, start / 1_000, end / 1_000),
    lasted: (end - start) / 1_000,
  };
}

/**
 * The frames of a movement that ran from `start` to `end`, in milliseconds. It has few, so a part of
 * one at its two ends would weigh as a frame that is late: what is counted is the refreshes of the
 * screen that passed without a frame, before the first and after the last one too.
 */
function framesBetween(events: readonly TraceEvent[], start: number, end: number): Frames {
  const drawn = events
    .filter((event) => event.name === "DrawFrame")
    .map((event) => event.ts / 1_000)
    .filter((instant) => instant > start && instant < end)
    .sort((one, other) => one - other);
  const instants = [start, ...drawn, end];
  const times = instants.slice(1).map((instant, index) => instant - (instants[index] ?? instant));
  const missed = times.reduce((sum, time) => sum + Math.max(0, Math.round(time / FRAME) - 1), 0);
  const count = Math.max(1, Math.round((end - start) / FRAME), missed);
  return { count, inTime: 1 - missed / count, longest: Math.max(0, ...times) };
}

/** The movements `all` as one: every frame of each, and the longest of them all. */
export function together(all: readonly Moved[]): Moved {
  const count = all.reduce((sum, { frames }) => sum + frames.count, 0);
  const inTime = all.reduce((sum, { frames }) => sum + frames.count * frames.inTime, 0);
  return {
    frames: {
      count,
      inTime: count === 0 ? 0 : inTime / count,
      longest: Math.max(0, ...all.map(({ frames }) => frames.longest)),
    },
    lasted: all.reduce((sum, { lasted }) => sum + lasted, 0),
  };
}

/** The value of `values` that 95 in a hundred of them do not pass; none for no value. */
export function percentile95(values: readonly number[]): number | undefined {
  const sorted = [...values].sort((one, other) => one - other);
  return sorted[Math.ceil(sorted.length * 0.95) - 1];
}

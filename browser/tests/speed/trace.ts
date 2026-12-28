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
      readonly functionName?: string;
      readonly duration?: number;
      readonly interactionId?: number;
      readonly commitFinishTime?: number;
      readonly timeStamp?: number;
      readonly processingStart?: number;
      readonly processingEnd?: number;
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

/** The category that tells when the wheel turns: only a scroll needs it. */
export const WHEEL_CATEGORY = "input";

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
  /** What the longest task did, for the report: its longest parts, from when each ran. */
  readonly within: string;
  /** What was done until the answer, for the report: its events, then its tasks and their parts. */
  readonly until: string;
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

/** The most parts of a task that are told. */
const TOLD_PARTS = 12;

/** The most parts of each task that are told, among all those before an answer. */
const TOLD_PARTS_EACH = 4;

/**
 * What the task `longest` did, by the events of its thread, `main`: the longest parts of it, at most
 * `most`, in the order they ran, each with its start from the press at `start` and how long it took.
 * A part in the script is told by its function, and an event of the page by its type.
 */
function partsOf(
  main: readonly TraceEvent[],
  start: number,
  longest: TraceEvent,
  most = TOLD_PARTS,
): string {
  const end = longest.ts + (longest.dur ?? 0);
  const told = ({ name, args, ts, dur = 0 }: TraceEvent): string => {
    const what = args?.data?.functionName ?? args?.data?.type ?? "";
    const at = ((ts - start) / 1_000).toFixed(0);
    return `${what === "" ? name : `${name} ${what}`} at ${at} for ${(dur / 1_000).toFixed(0)}`;
  };
  return main
    .filter((event) => event !== longest && !event.name.includes("RunTask"))
    .filter(({ ts, dur = 0 }) => dur >= 1_000 && ts >= longest.ts && ts + dur <= end)
    .sort((one, other) => (other.dur ?? 0) - (one.dur ?? 0))
    .slice(0, most)
    .sort((one, other) => one.ts - other.ts)
    .map(told)
    .join(", ");
}

/**
 * What was done from the press at `start` until its answer: each of its events, `timings`, with when
 * its handlers ran and when what they drew was shown, then each task of the thread, `main`, with its
 * parts, and how long the thread had nothing to do. An answer may be late with no long task: by many
 * short ones, or by a wait between them.
 */
function untilAnswer(
  main: readonly TraceEvent[],
  start: number,
  timings: readonly TraceEvent[],
): string {
  const shownAt = ({ ts, args }: TraceEvent): number => ts + (args?.data?.duration ?? 0) * 1_000;
  const end = Math.max(...timings.map(shownAt));
  const at = (instant: number): string => ((instant - start) / 1_000).toFixed(0);
  const events = timings.map((event) => {
    const { type = "", timeStamp = 0, processingStart, processingEnd } = event.args?.data ?? {};
    // These instants have another origin than the trace: the time of the event is in both.
    const within = (instant = timeStamp): string =>
      at(event.ts + (instant - timeStamp) * 1_000);
    const handled = `handled from ${within(processingStart)} to ${within(processingEnd)}`;
    return `${type} at ${at(event.ts)} ${handled}, shown at ${at(shownAt(event))}`;
  });
  const tasks = main
    .filter(({ name, ts, dur = 0 }) => name === "RunTask" && ts + dur > start && ts < end)
    .sort((one, other) => one.ts - other.ts);
  const busy = tasks.reduce(
    (sum, { ts, dur = 0 }) => sum + Math.min(ts + dur, end) - Math.max(ts, start),
    0,
  );
  const told = tasks
    .filter(({ dur = 0 }) => dur >= 1_000)
    .map((task) => {
      const parts = partsOf(main, start, task, TOLD_PARTS_EACH);
      const took = ((task.dur ?? 0) / 1_000).toFixed(0);
      return `task at ${at(task.ts)} for ${took}${parts === "" ? "" : ` (${parts})`}`;
    });
  const idle = `nothing to do for ${((end - start - busy) / 1_000).toFixed(0)}`;
  return [...events, ...told, idle].join("; ");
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
  const main = events.filter((event) => isBeside(event, first));
  const [longest] = main
    .filter((event) => event.name === "RunTask" && event.ts + (event.dur ?? 0) >= start)
    .sort((one, other) => (other.dur ?? 0) - (one.dur ?? 0));
  const collections = main
    .filter((event) => event.name === "MajorGC" && event.ts >= start)
    .map((event) => (event.dur ?? 0) / 1_000);
  return {
    answered: Math.max(...timings.map((event) => event.args?.data?.duration ?? 0)),
    isVisible: timings.some((event) => event.args?.data?.commitFinishTime !== undefined),
    longestTask: (longest?.dur ?? 0) / 1_000,
    collected: collections.reduce((sum, time) => sum + time, 0),
    within: longest === undefined ? "" : partsOf(main, start, longest),
    until: untilAnswer(main, start, timings),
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
  return framesAt(instantsOf(events));
}

/** The instants of the frames of the trace `events`, in their order, in milliseconds. */
function instantsOf(events: readonly TraceEvent[]): number[] {
  return events
    .filter((event) => event.name === "DrawFrame")
    .map((event) => event.ts / 1_000)
    .sort((one, other) => one - other);
}

/** The time between each two of `instants` that follow each other. */
function timesBetween(instants: readonly number[]): number[] {
  return instants.slice(1).map((instant, index) => instant - (instants[index] ?? instant));
}

/** The frames drawn at `instants`. */
function framesAt(instants: readonly number[]): Frames {
  const times = timesBetween(instants);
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

/** What Chromium writes when it hands a turn of the wheel to the page. */
const WHEEL = "RenderWidgetHostImpl::ForwardWheelEvent";

/**
 * The frames of the scroll in the trace `events`, from the instant the first turn of the wheel
 * reached the page: no frame is due before it, and all the wait for the first one is of the scroll,
 * whatever held it back. None when no wheel turned.
 */
export function scrollOf(events: readonly TraceEvent[]): Frames | undefined {
  const turned = Math.min(...events.filter(({ name }) => name === WHEEL).map(({ ts }) => ts));
  if (turned === Infinity) {
    return undefined;
  }
  const drawn = instantsOf(events).filter((instant) => instant > turned / 1_000);
  return framesAt([turned / 1_000, ...drawn]);
}

/** What the main thread did while no frame was drawn. */
export interface Stall {
  /** The longest task that ran in it, whole, in milliseconds. */
  readonly longestTask: number;
  /** How long the browser collected all its garbage in it, in milliseconds. */
  readonly collected: number;
}

/** What was drawn of a movement. */
export interface Moved {
  /** Its frames. */
  readonly frames: Frames;
  /** How long it lasted, in milliseconds. */
  readonly lasted: number;
  /** How long the browser collected all its garbage in the middle of it, in milliseconds. */
  readonly collected: number;
  /** What ran in the longest time between two of its frames. */
  readonly stall: Stall;
}

/**
 * What the trace `events` drew of the movement of the elements that `moves` names, as Chromium
 * writes them (`DIV class='ceyx-layer'`): from the instant the first of them ran until the last one
 * ended, so that what came before it, which is of the press, is not in it. None when nothing moved.
 */
export function movedOf(events: readonly TraceEvent[], moves: RegExp): Moved | undefined {
  const animations = events.filter((event) => event.name === "Animation");
  const moving = animations.filter(
    (event) => event.ph === "b" && moves.test(event.args?.data?.nodeName ?? ""),
  );
  const spans = moving.flatMap((begun) => {
    const own = animations.filter(
      (event) =>
        event.pid === begun.pid && event.id2?.local === begun.id2?.local && event.ts >= begun.ts,
    );
    const end = own.find((event) => event.ph === "e")?.ts;
    const ran = own.find((event) => event.ph === "n" && event.ts <= (end ?? 0))?.ts;
    return end === undefined ? [] : [{ start: ran ?? begun.ts, end }];
  });
  const [first] = moving;
  if (first === undefined || spans.length === 0) {
    return undefined;
  }
  const start = Math.min(...spans.map((span) => span.start)) / 1_000;
  const end = Math.max(...spans.map((span) => span.end)) / 1_000;
  const inside = instantsOf(events).filter((instant) => instant > start && instant < end);
  const instants = [start, ...inside, end];
  const main = events.filter((event) => isBeside(event, first));
  return {
    frames: framesOfMovement(instants),
    lasted: end - start,
    collected: stallOf(main, { from: start, to: end }).collected,
    stall: stallOf(main, longestGap(instants)),
  };
}

/** A part of the trace, in milliseconds. */
interface Gap {
  readonly from: number;
  readonly to: number;
}

/** The longest time between two of `instants`. */
function longestGap(instants: readonly number[]): Gap {
  const times = timesBetween(instants);
  const at = times.indexOf(Math.max(...times));
  return { from: instants[at] ?? 0, to: instants[at + 1] ?? 0 };
}

/** The work of a collection of all the garbage: its marking, and the sweeping it left for later. */
const COLLECTION = /^(MajorGC|V8\.GC_(MC_|MARK_COMPACTOR|HEAP_ENSURE_SWEEPING).*)$/;

/** What the main thread, whose events are `main`, did in `gap`. */
function stallOf(main: readonly TraceEvent[], { from, to }: Gap): Stall {
  const within = main
    .map(({ name, ts, dur = 0 }) => ({ name, start: ts / 1_000, end: (ts + dur) / 1_000 }))
    .filter(({ start, end }) => end > from && start < to)
    .sort((one, other) => one.start - other.start);
  const tasks = within.filter(({ name }) => name === "RunTask");
  let collected = 0;
  // The parts of a collection are inside each other: each moment counts once.
  let counted = from;
  for (const { start, end } of within.filter(({ name }) => COLLECTION.test(name))) {
    collected += Math.max(0, Math.min(end, to) - Math.max(start, counted));
    counted = Math.max(counted, end);
  }
  return { longestTask: Math.max(0, ...tasks.map(({ start, end }) => end - start)), collected };
}

/**
 * The frames of a movement drawn at `instants`, its start and its end among them. It has few, so a
 * part of one at its two ends would weigh as a frame that is late: what is counted is the refreshes
 * of the screen that passed without a frame, before the first and after the last one too.
 */
function framesOfMovement(instants: readonly number[]): Frames {
  const times = timesBetween(instants);
  const lasted = (instants.at(-1) ?? 0) - (instants[0] ?? 0);
  const missed = times.reduce((sum, time) => sum + Math.max(0, Math.round(time / FRAME) - 1), 0);
  const count = Math.max(1, Math.round(lasted / FRAME), missed);
  return { count, inTime: 1 - missed / count, longest: Math.max(0, ...times) };
}

/** The movements `all` as one: every frame of each, and the longest of them all. */
export function together(all: readonly Moved[]): Moved {
  const count = all.reduce((sum, { frames }) => sum + frames.count, 0);
  const inTime = all.reduce((sum, { frames }) => sum + frames.count * frames.inTime, 0);
  const [worst] = [...all].sort((one, other) => other.frames.longest - one.frames.longest);
  return {
    frames: {
      count,
      inTime: count === 0 ? 0 : inTime / count,
      longest: worst?.frames.longest ?? 0,
    },
    lasted: all.reduce((sum, { lasted }) => sum + lasted, 0),
    collected: Math.max(0, ...all.map(({ collected }) => collected)),
    stall: worst?.stall ?? { longestTask: 0, collected: 0 },
  };
}

/** The value of `values` that 95 in a hundred of them do not pass; none for no value. */
export function percentile95(values: readonly number[]): number | undefined {
  const sorted = [...values].sort((one, other) => one - other);
  return sorted[Math.ceil(sorted.length * 0.95) - 1];
}

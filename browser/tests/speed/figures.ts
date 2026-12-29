/// <reference lib="esnext.disposable" />
/**
 * The figures of the browser and their bounds, one line each: what `records/defects.json` may
 * name is what is made here, and nothing else.
 */
import { LISTS, MOVEMENTS, SCREENS } from "./screens";
import type { Figure } from "./verdict";

/** A figure of a kind of measurement: its bound and its unit. */
interface Bound {
  /** The most it may be. */
  readonly bound: number;
  /** Its unit. */
  readonly unit: string;
}

/** The frames of what moves (PRF-1.1): a frame is late when it misses its refresh. */
const FRAMES = {
  late_frames: { bound: 5, unit: "% of the frames" },
  longest_frame: { bound: 50, unit: "ms" },
} as const;

/** The figures of each kind of measurement. */
const KINDS = {
  /** The presses of a screen (PRF-8.5, PRF-3.26, UXQ-1.3). */
  press: {
    /** The first visible answer, by the middle one of the presses of the worst control. */
    answered: { bound: 100, unit: "ms" },
    longest_task: { bound: 50, unit: "ms" },
    unanswered: { bound: 0, unit: "presses" },
  },
  /** The scrolling of a long list (UXQ-5.3, UXQ-6.2). */
  scroll: { ...FRAMES, rows: { bound: 200, unit: "rows" } },
  /** A movement (UXQ-5.3). */
  movement: FRAMES,
  /** The use of a screen, over and over (UXQ-6.2). */
  growth: {
    memory: { bound: 110, unit: "% of the 5th walk" },
    detached: { bound: 0, unit: "elements" },
  },
} as const satisfies Record<string, Record<string, Bound>>;

/** A kind of measurement. */
export type Kind = keyof typeof KINDS;

/** The figures of the measurement `kind` of `what`, whose values are `values`. */
export function figuresOf<Of extends Kind>(
  kind: Of,
  what: string,
  values: Readonly<Record<keyof (typeof KINDS)[Of], number>>,
): Figure[] {
  const bounds: Readonly<Record<string, Bound>> = KINDS[kind];
  return Object.entries<number>(values).map(([figure, value]) => ({
    name: `browser.${kind}.${what}.${figure}`,
    value,
    bound: bounds[figure]?.bound ?? 0,
    unit: bounds[figure]?.unit ?? "",
  }));
}

/** The name of every figure that is measured. */
export function measuredNames(): string[] {
  const walked = SCREENS.filter((screen) => screen.reach === undefined);
  const measured: Readonly<Record<Kind, readonly { readonly name: string }[]>> = {
    press: SCREENS,
    scroll: LISTS,
    movement: MOVEMENTS,
    growth: walked,
  };
  return (Object.keys(KINDS) as Kind[]).flatMap((kind) =>
    measured[kind].flatMap(({ name }) =>
      Object.keys(KINDS[kind]).map((figure) => `browser.${kind}.${name}.${figure}`),
    ),
  );
}

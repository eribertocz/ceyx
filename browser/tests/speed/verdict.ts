/// <reference types="node" />
/**
 * The verdict of a measurement (PRF-8.6): what is over its bound fails its test, unless
 * `records/defects.json` names, by the exact name of the measurement, the open defect that holds
 * it. It is then printed with its defect, every night, until it is repaired, and fails all the
 * same once it is more than 15 % worse than when it was found, on a machine as fast. The bound
 * stays what it is, however slow the machine (PRF-8.3).
 */
import { readFileSync } from "node:fs";

/** One number measured; less is better. */
export interface Figure {
  /** Its exact name, as `browser.press.Home.answered`. */
  readonly name: string;
  /** What it was. */
  readonly value: number;
  /** The most it may be. */
  readonly bound: number;
  /** Its unit, as it is printed. */
  readonly unit: string;
}

/** An open defect. */
export interface Defect {
  /** Its issue. */
  readonly issue: number;
  /** The first value measured on the runner. */
  readonly value: number;
  /**
   * The time of the fixed work with it, in milliseconds; none for what does not depend on the
   * speed of the machine.
   */
  readonly fixed_work: number | null;
}

/** The open defects, by the name of the measurement. */
export type Defects = Readonly<Record<string, Defect>>;

/** How much worse than its first value an open defect may be (PRF-8.3). */
const TOLERANCE = 0.15;

/** How much slower than with a defect the machine may be; above it nothing is judged. */
const SLOWEST = 1.5;

/** The defects of this repository. */
export function openDefects(): Defects {
  const file = new URL("../../../records/defects.json", import.meta.url);
  return JSON.parse(readFileSync(file, "utf8")) as Defects;
}

/** What a measurement says, and whether it passes. */
export interface Verdict {
  /** The line of the report. */
  readonly line: string;
  /** Whether it is under its bound, or held by an open defect that did not grow. */
  readonly passes: boolean;
}

/**
 * How many times slower than when `defect` was found the machine is by the time `fixedWork` of the
 * fixed work: never less than 1.
 */
function slower(defect: Defect, fixedWork: number | undefined): number {
  if (defect.fixed_work === null) {
    return 1;
  }
  // A time without that of the fixed work can be compared with nothing.
  return fixedWork === undefined ? Infinity : Math.max(1, fixedWork / defect.fixed_work);
}

/** The verdict of `figure`, measured where the fixed work took `fixedWork` milliseconds. */
export function verdictOf(figure: Figure, defects: Defects, fixedWork?: number): Verdict {
  const { name, value, bound, unit } = figure;
  const written = (number: number): string => `${number.toFixed(1)} ${unit}`;
  const line = `${name}: ${written(value)}, at most ${written(bound)}`;
  const defect = defects[name];
  if (value <= bound) {
    const repaired = defect === undefined ? "" : "; repaired: take it out of records/defects.json";
    return { line: `ok ${line}${repaired}`, passes: true };
  }
  if (defect === undefined) {
    return { line: `FAIL ${line}`, passes: false };
  }
  const found = `defect #${String(defect.issue)}, found at ${written(defect.value)}`;
  const factor = slower(defect, fixedWork);
  if (factor > SLOWEST) {
    const works = `${fixedWork?.toFixed(1) ?? "no"} ms, and ${String(defect.fixed_work)} ms then`;
    return { line: `FAIL ${line}; ${found}; not measured: fixed work ${works}`, passes: false };
  }
  const passes = value <= defect.value * (1 + TOLERANCE) * factor;
  return { line: `${passes ? "defect" : "FAIL"} ${line}; ${found}`, passes };
}

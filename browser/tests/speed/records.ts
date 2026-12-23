/// <reference types="node" />
/**
 * What the browser keeps a record of (PRF-8.1, UXQ-6.2): the whole memory of a window after a
 * screen was used 50 times, the code the engine compiled in it. It is compared at night, as a
 * time is: how much code is compiled changes from one run to another (PRF-8.3).
 */
import { readFileSync } from "node:fs";

import type { Verdict } from "./verdict";

/** The records, their value by name. */
export type Records = Readonly<Record<string, number>>;

/** How much worse than its record a value may be (PRF-8.3). */
const TOLERANCE = 0.15;

/** The records of this repository. */
export function publishedRecords(): Records {
  const file = new URL("../../../records/records.json", import.meta.url);
  const { records } = JSON.parse(readFileSync(file, "utf8")) as {
    readonly records: readonly { readonly name: string; readonly value: number }[];
  };
  return Object.fromEntries(records.map(({ name, value }) => [name, value]));
}

/** The name of the record of the memory of `screen`, as `memory.home_a_search`. */
export function memoryRecord(screen: string): string {
  return `memory.${screen.toLowerCase().replaceAll(/[^a-z]+/g, "_")}`;
}

/** The line `scripts/ci/check_records.py` reads the measurement `name` of `bytes` from. */
export function measuredLine(name: string, bytes: number): string {
  return `${name} ${bytes.toFixed(3)} bytes runs ${bytes.toFixed(3)}`;
}

/** The verdict of the measurement `name`, of `bytes`, beside `records`. */
export function recordVerdict(name: string, bytes: number, records: Records): Verdict {
  const best = records[name];
  if (best === undefined) {
    return { line: `FAIL ${name}: ${bytes.toFixed(0)} bytes, no record`, passes: false };
  }
  const passes = bytes <= best * (1 + TOLERANCE);
  const line = `${name}: ${bytes.toFixed(0)} bytes, record ${best.toFixed(0)} bytes`;
  return { line: `${passes ? "ok" : "FAIL"} ${line}`, passes };
}

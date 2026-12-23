/// <reference types="node" />
/**
 * The verdict of a measurement (PRF-8.6): what is over its bound fails its test, unless
 * `records/defects.json` names the open defect that holds it, by the name of the measurement. It
 * is then printed with its defect, every night, until it is repaired; the bound stays what it is.
 */
import { readFileSync } from "node:fs";

/** The open defects, by the name of the measurement. */
export type Defects = Readonly<Record<string, number>>;

/** The defects of this repository. */
export function openDefects(): Defects {
  const file = new URL("../../../records/defects.json", import.meta.url);
  return JSON.parse(readFileSync(file, "utf8")) as Defects;
}

/** What a measurement says, and whether it passes. */
export interface Verdict {
  /** The line of the report. */
  readonly line: string;
  /** What is over its bound and no defect holds; nothing when the measurement passes. */
  readonly failures: readonly string[];
}

/** The verdict of the measurement `name`, which measured `measured` with `problems`. */
export function verdictOf(
  name: string,
  measured: string,
  problems: readonly string[],
  defects: Defects,
): Verdict {
  if (problems.length === 0) {
    return { line: `ok ${name}: ${measured}`, failures: [] };
  }
  const line = `${name}: ${measured}; must be: ${problems.join("; ")}`;
  const defect = defects[name];
  return defect === undefined
    ? { line: `FAIL ${line}`, failures: problems }
    : { line: `defect #${String(defect)} ${line}`, failures: [] };
}

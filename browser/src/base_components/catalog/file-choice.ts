/**
 * Whether a file can be chosen in a File chooser (DSG-10.3): of a kind it accepts, and not larger
 * than its largest size. A file refused is not chosen, and the error says why.
 */

/** What a File chooser accepts: the endings of the names of its kinds, and its largest size. */
export interface FileRule {
  /** The endings of the names of the kinds accepted, with their dot (`.zip`). */
  readonly endings: readonly string[];
  /** The largest size, in bytes. */
  readonly largestBytes: number;
}

/** What is known of a file to choose. */
export interface FileFacts {
  /** Its name. */
  readonly name: string;
  /** Its size, in bytes. */
  readonly size: number;
}

/** A file chosen, or why it is refused. */
export type FileChoice =
  { readonly ok: true } | { readonly ok: false; readonly problem: "wrong_kind" | "too_large" };

/** Whether `name` ends with one of `endings`, whatever the case of its letters. */
function hasEnding(name: string, endings: readonly string[]): boolean {
  const lower = name.toLowerCase();
  return endings.some((ending) => lower.endsWith(ending.toLowerCase()));
}

/** Whether `file` can be chosen under `rule`: its kind is checked before its size. */
export function fileChoice(file: FileFacts, rule: FileRule): FileChoice {
  if (!hasEnding(file.name, rule.endings)) {
    return { ok: false, problem: "wrong_kind" };
  }
  if (file.size > rule.largestBytes) {
    return { ok: false, problem: "too_large" };
  }
  return { ok: true };
}

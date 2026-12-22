/**
 * See before doing (NAV-19.7, CON-17.4, ADM-1.3): the answer of an act tried,
 * `ceyx.access_preview`, as three lists, each with its heading and only when it has rows:
 * `preview.gain` (only `after`), `preview.lose` (only `before`) and `preview.change` (both). A row
 * is the group, the name of the folder or entry and its levels. With `changes_omitted`, the line
 * `preview.omitted`; with no change, `preview.none`.
 */
import type { Text } from "../../base_components";
import type { AccessPreviewDocument, GrantLevel } from "../../server_client/calls/index";
import type { TextKey } from "../../texts";
import { countOf } from "./dates";
import { LEVEL_TEXTS } from "./grants";

/** A change of the preview. */
type Change = AccessPreviewDocument["changes"][number];

/** A row of a list of the preview. */
export interface PreviewRow {
  /** The group. */
  readonly group: string;
  /** The name of the folder or the entry. */
  readonly name: string;
  /** Its levels, as text. */
  readonly levels: Text;
}

/** A list of the preview, with its heading. */
export interface PreviewList {
  /** What tells it from the others. */
  readonly kind: "gain" | "lose" | "change";
  /** Its heading, with its count. */
  readonly heading: Text;
  /** Its rows. */
  readonly rows: readonly PreviewRow[];
}

/** What the dialog shows of a preview. */
export interface ShownPreview {
  /** The lists that have rows, in the order gain, lose, change. */
  readonly lists: readonly PreviewList[];
  /** The line of the changes not listed, if any. */
  readonly omitted: Text | undefined;
  /** Whether nothing changes: the line `preview.none`. */
  readonly none: boolean;
}

/** The headings of the lists. */
const HEADINGS: Readonly<Record<PreviewList["kind"], TextKey>> = {
  gain: "preview.gain",
  lose: "preview.lose",
  change: "preview.change",
};

/** The kind of `change`. */
function kindOf(change: Change): PreviewList["kind"] {
  if (change.before === undefined) {
    return "gain";
  }
  return change.after === undefined ? "lose" : "change";
}

/** The levels of `change`, as text, with `levelName` the words of a level in the language. */
function levelsOf(change: Change, levelName: (level: GrantLevel) => string): Text {
  const { before, after } = change;
  if (before !== undefined && after !== undefined) {
    return {
      key: "preview.levels",
      arguments: { before: levelName(before), after: levelName(after) },
    };
  }
  return LEVEL_TEXTS[before ?? after ?? "view"];
}

/** What a preview is shown with. */
export interface PreviewWords {
  /** The name of the folder or entry `id`. */
  readonly nameOf: (id: string) => string;
  /** The words of `level` in the language of the interface. */
  readonly levelName: (level: GrantLevel) => string;
  /** The person's formats, in which counts are written. */
  readonly formats: string;
}

/** What the dialog shows of `preview`, with `words`. */
export function shownPreview(preview: AccessPreviewDocument, words: PreviewWords): ShownPreview {
  const { nameOf, levelName, formats } = words;
  const lists = (["gain", "lose", "change"] as const).flatMap((kind): PreviewList[] => {
    const changes = preview.changes.filter((change) => kindOf(change) === kind);
    if (changes.length === 0) {
      return [];
    }
    const rows = changes.map((change) => ({
      group: change.group,
      name: nameOf((change.folder ?? change.entry)?.text ?? ""),
      levels: levelsOf(change, levelName),
    }));
    const count = countOf(changes.length, formats);
    return [{ kind, heading: { key: HEADINGS[kind], arguments: { count } }, rows }];
  });
  const omitted = preview.changes_omitted;
  return {
    lists,
    omitted:
      omitted === undefined
        ? undefined
        : { key: "preview.omitted", arguments: { count: countOf(omitted, formats) } },
    none: lists.length === 0 && omitted === undefined,
  };
}

/** Says the headings of `shown`, with their counts, or `preview.none` (NAV-19.7). */
export function sayPreview(shown: ShownPreview, say: (text: Text) => void): void {
  for (const list of shown.lists) {
    say(list.heading);
  }
  if (shown.none) {
    say("preview.none");
  }
}

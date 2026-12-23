// The one list of what the screens do (UXQ-1.7): each act with its icon and its text, as the walks
// read them. The list of each screen is committed in `acts.json`, and a walk that reads another
// fails; `MEANINGS` says what each icon means and the texts that say it, and `list.walk` checks
// that no act has two icons or two texts and that no icon has two meanings.
import { catalogOf, textKeys } from "../../../src/texts";
import acts from "./acts.json" with { type: "json" };
import type { ReadControl } from "./measures";

/** The screens that have a walk, as `check_walks.py` reads them from the application. */
export type WalkedScreen = keyof typeof acts;

/** An act as a person reads it. */
export interface Act {
  /** The name of its icon, or `none` for a text without one, such as a Link of a sentence. */
  readonly icon: string;
  /** Its text in English, with the names of its arguments. */
  readonly text: string;
}

/** The acts of each screen. */
export const ACTS: Readonly<Record<WalkedScreen, readonly Act[]>> = acts;

/** A text of the catalog and what recognizes it once written. */
interface Pattern {
  readonly text: string;
  readonly written: RegExp;
}

/** The texts of the catalog, the most literal first. */
const PATTERNS: readonly Pattern[] = [
  ...new Set(textKeys().map((key) => catalogOf("en").texts[key])),
]
  .filter((text) => !text.includes(", plural,"))
  .map((text) => ({ text, literal: text.replaceAll(/\{\w+\}/gu, "") }))
  .filter(({ literal }) => /\w{3}/u.test(literal))
  .sort((one, other) => other.literal.length - one.literal.length)
  .map(({ text }) => ({ text, written: new RegExp(`^${patternOf(text)}$`, "u") }));

/** The pattern of the message `text`, whose arguments are any words. */
function patternOf(text: string): string {
  return text
    .split(/\{\w+\}/u)
    .map((part) => part.replaceAll(/[.*+?^${}()|[\]\\]/gu, "\\$&"))
    .join(".+");
}

/** The act of `control`; none when its text is content, such as the name of a folder. */
export function actsOf({ icon = "none", text }: ReadControl): Act[] {
  const pattern = PATTERNS.find(({ written }) => written.test(text));
  return pattern === undefined ? [] : [{ icon, text: pattern.text }];
}

/** What an icon means, once for the whole application, and the texts of the acts that say it. */
export interface Meaning {
  readonly means: string;
  readonly texts: readonly string[];
}

/** The meaning of each icon a control shows (DSG-10.7). */
export const MEANINGS: Readonly<Record<string, Meaning>> = {
  activity: { means: "what a person did", texts: ["See activity", "Your activity"] },
  "badge-check": { means: "the reviewed mark", texts: ["Remove the reviewed mark"] },
  copy: { means: "copies", texts: ["Copy {name}"] },
  download: { means: "downloads", texts: ["Download"] },
  ellipsis: { means: "more acts", texts: ["Actions for {name}", "More"] },
  "file-up": { means: "imports a file", texts: ["Import"] },
  folder: { means: "a folder", texts: ["Open its folder"] },
  "folder-input": { means: "moves into a folder", texts: ["Move"] },
  "folder-output": { means: "a folder goes to another person", texts: ["Reassign"] },
  "folder-plus": { means: "a new folder", texts: ["New folder"] },
  globe: { means: "languages and formats", texts: ["Language and formats"] },
  house: { means: "Home", texts: ["Home"] },
  keyboard: { means: "the keyboard", texts: ["Keyboard shortcuts"] },
  "layout-dashboard": { means: "dashboards", texts: ["Dashboards"] },
  "log-in": { means: "signs in", texts: ["Sign in", "Sign in with {name}"] },
  "log-out": { means: "signs out", texts: ["Sign out"] },
  monitor: { means: "the sessions of a person", texts: ["See sessions", "Your sessions"] },
  "panel-left-close": { means: "makes the bar narrow", texts: ["Collapse the bar"] },
  "panel-left-open": { means: "makes the bar wide", texts: ["Expand the bar"] },
  pencil: { means: "changes a name", texts: ["Rename"] },
  pin: { means: "pinned to the bar", texts: ["Pin to the side bar", "Unpin"] },
  "refresh-cw": { means: "asks again", texts: ["Refresh", "Retry"] },
  search: { means: "searches", texts: ["Search"] },
  "settings-2": { means: "preferences", texts: ["Preferences"] },
  shield: { means: "Administration", texts: ["Administration"] },
  "shield-check": { means: "checks that nothing was altered", texts: ["Verify the log"] },
  star: { means: "favorites", texts: ["Add to favorites", "Favorites", "Remove from favorites"] },
  sun: { means: "how the screens look", texts: ["Appearance"] },
  tag: { means: "tags", texts: ["Tags"] },
  trash: { means: "the trash bin", texts: ["Move to the trash bin", "Trash bin"] },
  "undo-2": { means: "brings back", texts: ["Recover"] },
  "user-x": { means: "forgets a person", texts: ["Forget this person"] },
  users: { means: "who has access", texts: ["Who can view, edit and manage"] },
  x: { means: "closes, or takes one thing off a list", texts: ["Close", "Remove the tag {name}"] },
};

/** The meaning `act` has by its icon; none when its text is not one of that icon. */
export function meaningOf({ icon, text }: Act): Meaning | undefined {
  const meaning = MEANINGS[icon];
  return meaning?.texts.includes(text) === true ? meaning : undefined;
}

/** Each text that has two icons in `lists`, with the two places that differ (UXQ-1.7). */
export function twoIcons(lists: Readonly<Record<string, readonly Act[]>>): string[] {
  const first = new Map<string, { readonly icon: string; readonly place: string }>();
  const found: string[] = [];
  for (const [place, acts] of Object.entries(lists)) {
    for (const { icon, text } of acts.filter((act) => act.icon !== "none")) {
      const known = first.get(text);
      if (known === undefined) {
        first.set(text, { icon, place });
      } else if (known.icon !== icon) {
        found.push(`"${text}" has ${known.icon} in ${known.place} and ${icon} in ${place}`);
      }
    }
  }
  return found;
}

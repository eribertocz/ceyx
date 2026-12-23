/**
 * What the one polite live region of a screen holds (NAV-6.9): the last thing it said, each said
 * once (NAV-6.2, ERR-5.6), the notices shown in it, which stay until they are dismissed, and the
 * one of the last act, whose place the next one takes (NAV-21.6). The
 * content is a value: every change gives a new one, or the same one when nothing changes.
 */
import type { Text } from "../../base_components";

/** Words the region says: a text of the catalog, or the words of a heading already on screen. */
export type Words =
  | { readonly kind: "text"; readonly text: Text }
  | { readonly kind: "heading"; readonly heading: string };

/** One saying of the region; a new sequence is a new saying, even of the same words. */
export interface Spoken {
  /** The count of sayings of the region, this one included. */
  readonly sequence: number;
  /** What is said. */
  readonly words: Words;
}

/** The kind of a notice: what happened was good, needs attention, or failed (DSG-10.3). */
export type NoticeTone = "positive" | "warning" | "negative";

/**
 * The one action a notice may carry (NAV-19.8, NAV-20.3): a Button that does an act, such as
 * "Undo", or a Link to a place, such as "Show it".
 */
export type NoticeAction =
  | { readonly kind: "button"; readonly text: Text; readonly onPress: () => void }
  | { readonly kind: "link"; readonly text: Text; readonly href: string };

/** A notice shown in the region; one per identity. */
export interface ShownNotice {
  /** What the notice is about; a new notice about it replaces the one shown. */
  readonly identity: string;
  /** Its kind. */
  readonly tone: NoticeTone;
  /** What happened. */
  readonly message: Text;
  /** Its one action, if any. */
  readonly action?: NoticeAction;
}

/** What the live region of a screen holds. */
export interface RegionContent {
  /** The last thing said, if any. */
  readonly spoken: Spoken | undefined;
  /** The notices shown, in the order they were first shown. */
  readonly notices: readonly ShownNotice[];
  /** What the last act did, until it leaves (NAV-21.6). */
  readonly act: ShownNotice | undefined;
  /** The identities of the errors already said (ERR-5.6). */
  readonly announcedErrors: readonly string[];
}

/** The region of a screen that has said nothing and shows no notice. */
export const EMPTY_REGION: RegionContent = {
  spoken: undefined,
  notices: [],
  act: undefined,
  announcedErrors: [],
};

/** `content` once it has said `words`. */
export function say(content: RegionContent, words: Words): RegionContent {
  const sequence = (content.spoken?.sequence ?? 0) + 1;
  return { ...content, spoken: { sequence, words } };
}

/**
 * `content` once it has said `title`, the title of the error `identity`; unchanged when that
 * error was already said, so that an error is said once (ERR-5.6).
 */
export function sayError(content: RegionContent, identity: string, title: Text): RegionContent {
  if (content.announcedErrors.includes(identity)) {
    return content;
  }
  const said = say(content, { kind: "text", text: title });
  return { ...said, announcedErrors: [...content.announcedErrors, identity] };
}

/**
 * `content` showing `notice`, in the place of the one about the same thing; unchanged when that
 * very notice is already shown, so that it is said once.
 */
export function showNotice(content: RegionContent, notice: ShownNotice): RegionContent {
  const shown = content.notices.find((each) => each.identity === notice.identity);
  if (
    shown?.tone === notice.tone &&
    shown.message === notice.message &&
    shown.action === notice.action
  ) {
    return content;
  }
  const notices =
    shown === undefined
      ? [...content.notices, notice]
      : content.notices.map((each) => (each === shown ? notice : each));
  return { ...content, notices };
}

/** `content` showing `act`, what an act just did, in the place of the one before it (NAV-21.6). */
export function showAct(content: RegionContent, act: ShownNotice): RegionContent {
  return { ...content, act };
}

/** `content` without the notice `identity`, dismissed or left. */
export function dismissNotice(content: RegionContent, identity: string): RegionContent {
  return {
    ...content,
    notices: content.notices.filter((each) => each.identity !== identity),
    act: content.act?.identity === identity ? undefined : content.act,
  };
}

/**
 * The three sections of the Preferences screen and its index (NAV-14.6): each section is a card
 * with an `h2`, which the index links to; the section in view is the last whose heading has
 * reached the top part of the window, or the first when none has, and the last section once the
 * window is scrolled to the end of the screen.
 */
import type { IconName } from "../../icons";
import type { TextKey } from "../../texts";

/** A section of the screen. */
export interface Section {
  /** The identifier of its `h2`, which its link names. */
  readonly id: string;
  /** The key of the text of its `h2` and its link. */
  readonly text: TextKey;
  /** The icon of its link. */
  readonly icon: IconName;
}

/** The three sections, in their order (NAV-14.2). */
export const SECTIONS = {
  language: { id: "preferences-language", text: "preferences.section.language", icon: "globe" },
  appearance: { id: "preferences-appearance", text: "preferences.section.appearance", icon: "sun" },
  sessions: { id: "preferences-sessions", text: "preferences.sessions", icon: "monitor" },
} as const satisfies Readonly<Record<string, Section>>;

/** The sections, in their order. */
export const SECTION_ORDER: readonly Section[] = [
  SECTIONS.language,
  SECTIONS.appearance,
  SECTIONS.sessions,
];

/** Where the heading of a section is, as the window shows it. */
export interface HeadingPlace {
  /** The identifier of the heading. */
  readonly id: string;
  /** The distance from the top of the window to the top of the heading, in CSS px. */
  readonly top: number;
}

/** The part of the height of the window whose top a heading reaches to be in view. */
const READING_LINE = 0.4;

/**
 * The identifier of the section in view, among `places` in their order, in a window `height`
 * CSS px high: the last when the window is scrolled to the end (`atEnd`), else the last whose
 * heading is above the reading line, else `fallback`.
 */
export function sectionInView(
  places: readonly HeadingPlace[],
  height: number,
  atEnd: boolean,
  fallback: string,
): string {
  const line = height * READING_LINE;
  const reached = atEnd ? places : places.filter((place) => place.top <= line);
  return reached.at(-1)?.id ?? fallback;
}

/** How far from its end, in CSS px, a window counts as scrolled to it: a page height is rounded. */
const END_TOLERANCE = 1;

/**
 * Whether a window `inner` CSS px high, scrolled down by `scrolled`, is at the end of a page that
 * says it is `page` CSS px high. A page that does not scroll is never at its end.
 *
 * `page` is a rounded number and `scrolled` may keep its fraction, so the end counts as reached
 * from 1 px before it.
 */
export function scrolledToEnd(scrolled: number, page: number, inner: number): boolean {
  return scrolled >= Math.max(page - inner - END_TOLERANCE, 1);
}

/**
 * The choices of the Preferences screen (NAV-14.2, CON-19.6): the options of its controls, each a
 * key of the text catalog; the names of the `formats` locales (DSG-4.12); the example of a
 * format; the moments of a session in the person's formats (NAV-14.5); and the initials of the
 * person's name. Moments are shown in the time zone of the device.
 */
import type { SegmentedOptions } from "../../base_components";
import type { IconName } from "../../icons";
import type { Preferences } from "../../server_client/calls/index";
import type { Language, TextKey } from "../../texts";

/** An option of a control of the screen. */
export interface Choice<Value extends string> {
  /** The value it chooses. */
  readonly value: Value;
  /** The key of its text. */
  readonly text: TextKey;
}

/** The theme, as the screen offers it (CON-19.6). */
export type ThemeChoice = NonNullable<Preferences["theme"]>;

/** High contrast, as the screen offers it. */
export type HighContrastChoice = NonNullable<Preferences["high_contrast"]>;

/** Reduced motion, as the screen offers it. */
export type ReducedMotionChoice = NonNullable<Preferences["reduced_motion"]>;

/** The density, as the screen offers it: `dashboard` is no density of the person's own. */
export type DensityChoice = NonNullable<Preferences["density"]> | "dashboard";

/** The two languages, each named in its own language (NAV-1.6, DSG-9.2). */
export const LANGUAGE_CHOICES: SegmentedOptions<Choice<Language>> = [
  { value: "en", text: "language.en" },
  { value: "es", text: "language.es" },
];

/** A theme of the screen: its choice and the icon drawn before its name. */
export interface ThemeOption extends Choice<ThemeChoice> {
  /** The icon before its name, as the reference images show it. */
  readonly icon: IconName;
}

/** The three themes, as three previews (NAV-14.2). */
export const THEME_CHOICES: readonly ThemeOption[] = [
  { value: "light", text: "preferences.theme.light", icon: "sun" },
  { value: "dark", text: "preferences.theme.dark", icon: "moon" },
  { value: "system", text: "preferences.as_system", icon: "monitor" },
];

/** High contrast: as the system, on, off. */
export const HIGH_CONTRAST_CHOICES: SegmentedOptions<Choice<HighContrastChoice>> = [
  { value: "system", text: "preferences.as_system" },
  { value: "on", text: "preferences.on" },
  { value: "off", text: "preferences.off" },
];

/** Reduced motion: as the system, on; never off (CON-19.6). */
export const REDUCED_MOTION_CHOICES: SegmentedOptions<Choice<ReducedMotionChoice>> = [
  { value: "system", text: "preferences.as_system" },
  { value: "on", text: "preferences.on" },
];

/** The density: as the dashboard, comfortable, compact. */
export const DENSITY_CHOICES: SegmentedOptions<Choice<DensityChoice>> = [
  { value: "dashboard", text: "preferences.density.dashboard" },
  { value: "comfortable", text: "preferences.density.comfortable" },
  { value: "compact", text: "preferences.density.compact" },
];

/** The density choice of `preferences`. */
export function densityChoiceOf(preferences: Preferences): DensityChoice {
  return preferences.density ?? "dashboard";
}

/** `preferences` with the density `choice`: `dashboard` removes the person's density. */
export function withDensity(preferences: Preferences, choice: DensityChoice): Preferences {
  const { density: _previous, ...others } = preferences;
  return choice === "dashboard" ? others : { ...others, density: choice };
}

/** The key of the name of each locale the catalog names, by the locale in lower case. */
const LOCALE_TEXTS: ReadonlyMap<string, TextKey> = new Map([
  ["es-es", "locale.es_es"],
  ["es-mx", "locale.es_mx"],
  ["es-ar", "locale.es_ar"],
  ["es-bo", "locale.es_bo"],
  ["es-cl", "locale.es_cl"],
  ["es-co", "locale.es_co"],
  ["es-pe", "locale.es_pe"],
  ["es-us", "locale.es_us"],
  ["en-us", "locale.en_us"],
  ["en-gb", "locale.en_gb"],
]);

/** The key of the name of the locale `locale` (`locale.es_es`), when the catalog names it. */
export function localeTextKey(locale: string): TextKey | undefined {
  return LOCALE_TEXTS.get(locale.toLowerCase());
}

/** The `formats` locales of `offered`, in its order, that the catalog names, as choices. */
export function formatsChoices(offered: readonly string[]): readonly Choice<string>[] {
  return offered.flatMap((locale) => {
    const text = localeTextKey(locale);
    return text === undefined ? [] : [{ value: locale, text }];
  });
}

/** The number of the example of a format. */
const EXAMPLE_NUMBER = 1_234_567.89;

/** The date of the example of a format. */
const EXAMPLE_DATE = new Date(Date.UTC(2026, 11, 18));

/** What joins the number and the date of the example. */
const EXAMPLE_JOINER = " · ";

/** The example of the format of `locale`: a number and a date in it (NAV-14.2). */
export function formatsExample(locale: string): string {
  const number = new Intl.NumberFormat(locale, {
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  }).format(EXAMPLE_NUMBER);
  const date = new Intl.DateTimeFormat(locale, {
    year: "numeric",
    month: "2-digit",
    day: "2-digit",
    timeZone: "UTC",
  }).format(EXAMPLE_DATE);
  return `${number}${EXAMPLE_JOINER}${date}`;
}

/** The moment `instant` in the formats of `locale`, to the minute, in hours of 24 (NAV-14.5). */
export function momentText(instant: string, locale: string): string {
  return new Intl.DateTimeFormat(locale, {
    year: "numeric",
    month: "2-digit",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
    hourCycle: "h23",
  }).format(new Date(instant));
}

/** The first letter of each word, a letter after no other mark. */
const WORD_STARTS = /(?<!\S)\S/gu;

/** The initials of `name`: the first letter of its first and of its last word, in capitals. */
export function initialsOf(name: string): string {
  const letters = name.match(WORD_STARTS) ?? [];
  return [letters[0], letters.length > 1 ? letters.at(-1) : undefined].join("").toLocaleUpperCase();
}

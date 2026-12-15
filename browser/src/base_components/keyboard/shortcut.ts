/**
 * A keyboard shortcut as NAV-10.5 writes it (`Ctrl+Shift+Z`, `Alt+Page Down`, `F`), read for
 * one system: on macOS Ctrl is Cmd and Alt is Option. Its modifiers are kept in one order, so
 * that one combination has one text.
 */

/** The systems a shortcut is checked on (NAV-10.3). */
export const SYSTEMS = ["windows", "macos", "linux"] as const;

/** A system of NAV-10.3. */
export type System = (typeof SYSTEMS)[number];

/** The modifiers of a combination, in the order its text writes them. */
export const MODIFIERS = ["Ctrl", "Control", "Alt", "Option", "Shift", "Cmd", "Super"] as const;

/** A modifier key. */
export type Modifier = (typeof MODIFIERS)[number];

/** The keys that are no character, by the names NAV-10.5 uses. */
export const NAMED_KEYS: readonly string[] = [
  "Enter",
  "Space",
  "Escape",
  "Tab",
  "Backspace",
  "Delete",
  "Insert",
  "Home",
  "End",
  "Page Up",
  "Page Down",
  "Up",
  "Down",
  "Left",
  "Right",
  "Menu",
  ...Array.from({ length: 12 }, (_, index) => `F${index + 1}`),
];

/** A combination: its modifiers, in the order of `MODIFIERS`, and its key. */
export interface Combination {
  /** The modifiers held. */
  readonly modifiers: readonly Modifier[];
  /** The key pressed: a letter, a digit, the period or a named key. */
  readonly key: string;
}

/** The modifiers of NAV-10.5 as macOS names them. */
const ON_MACOS: Readonly<Partial<Record<Modifier, Modifier>>> = { Ctrl: "Cmd", Alt: "Option" };

/** Whether `text` names a modifier. */
function isModifier(text: string): text is Modifier {
  return (MODIFIERS as readonly string[]).includes(text);
}

/** Whether `key` is a letter, a digit, the period or a named key (NAV-10.3). */
export function isAllowedKey(key: string): boolean {
  return /^[A-Z0-9.]$/.test(key) || NAMED_KEYS.includes(key);
}

/** How the modifiers of a text are named on the system it is read for. */
type Naming = Readonly<Partial<Record<Modifier, Modifier>>>;

/** The combination `text` gives with the modifiers renamed by `naming`. */
function parsed(text: string, naming: Naming): Combination | undefined {
  const parts = text.split("+");
  const key = parts.pop() ?? "";
  const modifiers: Modifier[] = [];
  for (const part of parts) {
    if (!isModifier(part)) {
      return undefined;
    }
    modifiers.push(naming[part] ?? part);
  }
  modifiers.sort((first, second) => MODIFIERS.indexOf(first) - MODIFIERS.indexOf(second));
  return { modifiers, key };
}

/**
 * The combination a shortcut of NAV-10.5 gives on `system`, or none when a part before its key
 * is not a modifier (Insert or Caps Lock held as one, for example).
 */
export function combinationOf(text: string, system: System): Combination | undefined {
  return parsed(text, system === "macos" ? ON_MACOS : {});
}

/** The combination `text` names with the modifiers of its own system, as written. */
export function combinationAsWritten(text: string): Combination | undefined {
  return parsed(text, {});
}

/** The text of `combination`: its modifiers in order, then its key, joined by `+`. */
export function combinationText(combination: Combination): string {
  return [...combination.modifiers, combination.key].join("+");
}

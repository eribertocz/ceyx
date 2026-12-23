/**
 * The reserved combinations (NAV-10.3): no shortcut uses a character that needs AltGr or Shift
 * on the ISO Spanish or the US layout (only letters, digits, the period and named keys), nor a
 * combination that the browsers of CIN-5 (Chromium, Firefox, WebKit) keep for themselves or use
 * for their own history and tabs, that the screen readers (NVDA, JAWS and Narrator on Windows,
 * VoiceOver on macOS, Orca on Linux) use, Insert and Caps Lock as modifiers included, or that
 * the system takes before the page, on Windows, macOS and Linux.
 */
import {
  combinationAsWritten,
  combinationOf,
  combinationText,
  isAllowedKey,
  type Combination,
  type System,
} from "./shortcut";

/** The digits 1 to 9, which choose a tab in every browser. */
const DIGITS = ["1", "2", "3", "4", "5", "6", "7", "8", "9"];

/** What the browsers keep on Windows and Linux: tabs, windows, history, address, tools. */
const BROWSERS_WINDOWS_AND_LINUX: readonly string[] = [
  ...["T", "N", "W", "L", "H", "J", "Q", "0", "F4", "F5", "Tab", "Page Up", "Page Down"].map(
    (key) => `Ctrl+${key}`,
  ),
  ...DIGITS.map((digit) => `Ctrl+${digit}`),
  ...["T", "N", "W", "P", "Q", "B", "O", "I", "J", "C", "K", "E", "Delete", "Tab"].map(
    (key) => `Ctrl+Shift+${key}`,
  ),
  ...["Page Up", "Page Down"].map((key) => `Ctrl+Shift+${key}`),
  ...["Left", "Right", "Home", "D", "E", "F", "F4", "Space"].map((key) => `Alt+${key}`),
  "F1",
  "F3",
  "F5",
  "F6",
  "F7",
  "F10",
  "F11",
  "F12",
  "Shift+F5",
  "Shift+F6",
  "Shift+Escape",
];

/** What Windows and its screen readers take before the page. */
const WINDOWS: readonly string[] = [
  ...BROWSERS_WINDOWS_AND_LINUX,
  "Alt+Tab",
  "Alt+Escape",
  "Ctrl+Escape",
  "Ctrl+Alt+Delete",
  "Ctrl+Shift+Escape",
  "Ctrl+Alt+N",
  "Ctrl+Super+Enter",
];

/** What Linux, its desktops and Orca take before the page. */
const LINUX: readonly string[] = [
  ...BROWSERS_WINDOWS_AND_LINUX,
  "Alt+Tab",
  "Ctrl+Alt+T",
  "Ctrl+Alt+Delete",
  "Super+Alt+S",
  ...["Left", "Right", "Up", "Down"].map((key) => `Ctrl+Alt+${key}`),
  ...Array.from({ length: 12 }, (_, index) => `Ctrl+Alt+F${index + 1}`),
];

/** What macOS, its browsers and VoiceOver take before the page. */
const MACOS: readonly string[] = [
  ...["T", "N", "W", "L", "Q", "H", "M", "Y", "R", "0", "Left", "Right", "Space", "Tab"].map(
    (key) => `Cmd+${key}`,
  ),
  ...DIGITS.map((digit) => `Cmd+${digit}`),
  ...["T", "N", "W", "B", "R", "J", "Delete", "3", "4", "5"].map((key) => `Shift+Cmd+${key}`),
  ...["Left", "Right", "I", "J", "C", "B", "H", "Escape"].map((key) => `Option+Cmd+${key}`),
  "Cmd+F5",
  "Control+Tab",
  "Shift+Control+Tab",
  ...["Left", "Right", "Up", "Down"].map((key) => `Control+${key}`),
  "F11",
  "F12",
];

/** The systems whose screen readers hold a modifier of their own: Control and Option together. */
const SCREEN_READER_MODIFIERS: Readonly<Record<System, readonly (readonly string[])[]>> = {
  windows: [],
  macos: [["Control", "Option"]],
  linux: [],
};

/** The reserved list of each system, as the texts of its combinations. */
const RESERVED: Readonly<Record<System, ReadonlySet<string>>> = {
  windows: listOf(WINDOWS),
  macos: listOf(MACOS),
  linux: listOf(LINUX),
};

/** The texts of the combinations of `entries`, each in the order of its modifiers. */
function listOf(entries: readonly string[]): ReadonlySet<string> {
  const texts = new Set<string>();
  for (const entry of entries) {
    const combination = combinationAsWritten(entry);
    if (combination !== undefined) {
      texts.add(combinationText(combination));
    }
  }
  return texts;
}

/** The reserved combinations of `system`, as texts in the order of their modifiers. */
export function reservedCombinations(system: System): readonly string[] {
  return [...RESERVED[system]];
}

/** Whether `combination` holds every modifier of a screen reader of `system`. */
function holdsScreenReaderModifier(combination: Combination, system: System): boolean {
  return SCREEN_READER_MODIFIERS[system].some((held) =>
    held.every((modifier) => (combination.modifiers as readonly string[]).includes(modifier)),
  );
}

/**
 * Whether the shortcut `text`, as NAV-10.5 writes it, is reserved on `system`: a key that is not
 * a letter, a digit, the period or a named key; a part before its key that is not a modifier
 * (Insert or Caps Lock held as one); or a combination of the reserved list.
 */
export function isReserved(text: string, system: System): boolean {
  const combination = combinationOf(text, system);
  if (combination === undefined || !isAllowedKey(combination.key)) {
    return true;
  }
  return (
    holdsScreenReaderModifier(combination, system) ||
    RESERVED[system].has(combinationText(combination))
  );
}

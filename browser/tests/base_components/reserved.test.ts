// The reserved combinations (NAV-10.3, navigation test case 21): no default shortcut of NAV-10.5
// is on the reserved list, on Windows, macOS or Linux.
import { describe, expect, test } from "vitest";

import {
  SYSTEMS,
  combinationOf,
  combinationText,
  isReserved,
  reservedCombinations,
} from "../../src/base_components";

/** The default shortcuts of NAV-10.5, as its table writes them. */
const DEFAULTS = [
  "Ctrl+K",
  "Ctrl+B",
  "Ctrl+.",
  "Alt+Page Down",
  "Alt+Page Up",
  "Page Down",
  "Page Up",
  "F",
  "Escape",
  "Enter",
  "Space",
  "Shift+F10",
  "Menu",
  "Alt+Down",
  "Alt+Up",
  "Ctrl+Z",
  "Ctrl+Shift+Z",
];

describe("reserved combinations (NAV-10.3)", () => {
  test("nav_10_3_no_default_shortcut_is_on_the_reserved_list_of_any_system", () => {
    const reserved = SYSTEMS.flatMap((system) =>
      DEFAULTS.filter((shortcut) => isReserved(shortcut, system)).map(
        (shortcut) => `${system} ${shortcut}`,
      ),
    );
    expect(reserved).toEqual([]);
  });

  test("nav_10_3_a_character_that_needs_altgr_or_shift_is_reserved", () => {
    for (const system of SYSTEMS) {
      for (const shortcut of ["Ctrl+/", "Ctrl+@", "Ctrl+[", "Ctrl+#", "Alt+?", "Ctrl+ñ"]) {
        expect(isReserved(shortcut, system), `${system} ${shortcut}`).toBe(true);
      }
    }
  });

  test("nav_10_3_insert_and_caps_lock_as_modifiers_are_reserved", () => {
    for (const system of SYSTEMS) {
      expect(isReserved("Insert+F", system)).toBe(true);
      expect(isReserved("Caps Lock+K", system)).toBe(true);
    }
    expect(isReserved("Ctrl+Alt+K", "macos")).toBe(false);
    expect(isReserved("Control+Option+K", "macos")).toBe(true);
  });

  test("nav_10_3_the_tabs_windows_and_history_of_the_browsers_are_reserved", () => {
    for (const shortcut of [
      "Ctrl+T",
      "Ctrl+W",
      "Ctrl+Tab",
      "Ctrl+Page Down",
      "Alt+Left",
      "Ctrl+1",
    ]) {
      expect(isReserved(shortcut, "windows"), shortcut).toBe(true);
      expect(isReserved(shortcut, "linux"), shortcut).toBe(true);
    }
    for (const shortcut of ["Ctrl+T", "Ctrl+W", "Ctrl+Left", "Ctrl+1", "Ctrl+Shift+T"]) {
      expect(isReserved(shortcut, "macos"), shortcut).toBe(true);
    }
  });

  test("nav_10_3_on_macos_ctrl_is_cmd_and_alt_is_option", () => {
    expect(combinationOf("Ctrl+Shift+Z", "macos")).toEqual({
      modifiers: ["Shift", "Cmd"],
      key: "Z",
    });
    expect(combinationOf("Alt+Page Down", "macos")).toEqual({
      modifiers: ["Option"],
      key: "Page Down",
    });
    expect(combinationOf("Shift+Ctrl+Z", "windows")).toEqual(
      combinationOf("Ctrl+Shift+Z", "windows"),
    );
  });

  test("nav_10_3_each_reserved_list_is_written_once_in_the_order_of_its_modifiers", () => {
    for (const system of SYSTEMS) {
      const list = reservedCombinations(system);
      expect(new Set(list).size).toBe(list.length);
      for (const text of list) {
        const combination = combinationOf(text, "windows");
        expect(combination === undefined ? "" : combinationText(combination)).toBe(text);
      }
    }
  });
});

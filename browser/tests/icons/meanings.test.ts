// The icons of 0.3.0 (DSG-10.7), by their name in Lucide (DSG-8.1).
import { describe, expect, test } from "vitest";

import { ICON_NAMES } from "../../src/icons";

/** The icons of the table of DSG-10.7, as it names them. */
const ICONS_OF_0_3_0 = [
  "folder",
  "folder-open",
  "folder-lock",
  "folder-plus",
  "layout-dashboard",
  "file-up",
  "search",
  "star",
  "pin",
  "trash-2",
  "undo-2",
  "pencil",
  "tag",
  "folder-input",
  "users",
  "badge-check",
  "ellipsis",
  "chevron-right",
  "chevron-down",
  "shield",
  "library",
  "activity",
  "heart-pulse",
  "refresh-cw",
  "x",
] as const;

/** The names Lucide 1.88 keeps only as another name of an icon, with the name of its file. */
const LUCIDE_OTHER_NAMES: Readonly<Record<string, string>> = { "trash-2": "trash" };

/** The part of the module of the icons and their other names of Lucide this test reads. */
type LucideIcons = Readonly<Record<string, unknown>>;

/** The name of the export of Lucide of the icon `name`: `trash-2` is `Trash2`. */
function exportName(name: string): string {
  return name
    .split("-")
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join("");
}

describe("the icons of 0.3.0 (DSG-10.7)", () => {
  test("dsg_10_7_every_icon_of_the_table_is_an_icon_of_the_application", () => {
    const names: readonly string[] = ICON_NAMES;
    for (const name of ICONS_OF_0_3_0) {
      expect([name, names.includes(LUCIDE_OTHER_NAMES[name] ?? name)]).toEqual([name, true]);
    }
  });

  test("dsg_10_7_trash_2_is_the_same_drawing_as_trash_in_lucide", async () => {
    const specifier = "lucide/dist/esm/iconsAndAliases.mjs";
    const lucide: LucideIcons = await import(/* @vite-ignore */ specifier);
    for (const [name, file] of Object.entries(LUCIDE_OTHER_NAMES)) {
      expect(lucide[exportName(name)]).toBeDefined();
      expect(lucide[exportName(name)]).toBe(lucide[exportName(file)]);
    }
  });
});

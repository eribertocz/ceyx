/// <reference lib="esnext.disposable" />
/**
 * Every screen, long list and movement that exists, one line each (UXQ-1.3, UXQ-5.3, UXQ-6.2).
 * A new screen, a new list and a new movement enter by a line of these tables; what is pressed
 * on a screen is found on it (`controls.ts`), so a new control needs none.
 */
import type { Page } from "@playwright/test";

import { LONG_FOLDER } from "./data";
import { settled } from "./phone";

/** A screen, or a state of one that a press opens. */
export interface Screen {
  /** Its name in the report. */
  readonly name: string;
  /** Its address. */
  readonly address: string;
  /** What a person does to reach the state, once the screen is drawn. */
  readonly reach?: (page: Page) => Promise<void>;
}

/** Presses the button named `name`. */
function press(name: string | RegExp): (page: Page) => Promise<void> {
  return (page) => page.getByRole("button", { name }).first().tap();
}

/** The button that opens the menu of the first item of a list, whose folders come first. */
const ITEM = /^Actions for Item/;

/** The button that opens the menu of the first folder of a list. */
const FOLDER_ROW = /^Actions for Folder/;

/** Opens the menu of the row whose button is `row`, then presses `name` in it. */
function act(name: string, row = ITEM): (page: Page) => Promise<void> {
  return async (page) => {
    await press(row)(page);
    await settled(page);
    await page.getByRole("menuitem", { name, exact: true }).tap();
    await page.getByRole(name.startsWith("Forget") ? "alertdialog" : "dialog").waitFor();
  };
}

/** The address of the folder of the long list. */
const FOLDER = `/folders/${LONG_FOLDER}`;

/** The screens and their states. */
export const SCREENS: readonly Screen[] = [
  { name: "Home", address: "/" },
  { name: "Home, a search", address: "/?search=bace" },
  { name: "The menu of the person", address: "/", reach: press("Your menu") },
  { name: "The menu More", address: "/", reach: press("More") },
  { name: "Folders", address: "/folders" },
  { name: "A folder", address: FOLDER },
  { name: "The menu of an item", address: FOLDER, reach: press(ITEM) },
  { name: "New folder", address: FOLDER, reach: press("New folder") },
  { name: "Import", address: FOLDER, reach: press("Import") },
  { name: "Rename", address: FOLDER, reach: act("Rename") },
  { name: "Tags", address: FOLDER, reach: act("Tags") },
  { name: "Move", address: FOLDER, reach: act("Move") },
  { name: "Move to the trash bin", address: FOLDER, reach: act("Move to the trash bin") },
  {
    name: "Who can view",
    address: "/folders",
    reach: act("Who can view, edit and manage", FOLDER_ROW),
  },
  { name: "The Trash bin", address: "/trash" },
  { name: "Your activity", address: "/activity" },
  { name: "Preferences", address: "/preferences" },
  { name: "Administration, Folders", address: "/admin/folders" },
  { name: "Administration, Library", address: "/admin/library" },
  { name: "Administration, People", address: "/admin/people" },
  { name: "Administration, Activity", address: "/admin/activity" },
  { name: "Administration, Health", address: "/admin/health" },
  { name: "Not found", address: "/nowhere" },
];

/** A long list. */
export interface LongList {
  /** Its name in the report. */
  readonly name: string;
  /** The address of its screen. */
  readonly address: string;
  /** Where its list is among those of the screen. */
  readonly place: number;
}

/** The lists of 10 000 items. */
export const LISTS: readonly LongList[] = [
  { name: "Folders", address: FOLDER, place: 0 },
  { name: "People", address: "/admin/people", place: 0 },
  { name: "Personal folders", address: "/admin/people", place: 1 },
  { name: "Activity", address: "/admin/activity", place: 0 },
  { name: "Your activity", address: "/activity", place: 0 },
];

/** A movement of UXQ-5.1. */
export interface Movement {
  /** Its name in the report. */
  readonly name: string;
  /** The address of the screen it is on. */
  readonly address: string;
  /** What must be done before, unmeasured. */
  readonly before?: (page: Page) => Promise<void>;
  /** What starts it. */
  readonly start: (page: Page) => Promise<void>;
  /** How long it moves, in milliseconds. */
  readonly lasts: number;
}

/**
 * The movements of UXQ-5.1 that the application has. In 0.3.0 it has none: what opens, closes or
 * changes does so at once. Each enters by its line with the change that brings it, as:
 *
 *     { name: "A menu opens", address: "/", start: press("Your menu"), lasts: 200 },
 */
export const MOVEMENTS: readonly Movement[] = [];

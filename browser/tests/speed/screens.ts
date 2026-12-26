/// <reference lib="esnext.disposable" />
/**
 * Every screen, long list and movement that exists, one line each (UXQ-1.3, UXQ-5.3, UXQ-6.2).
 * A new screen, a new list and a new movement enter by a line of these tables; what is pressed
 * on a screen is found on it (`controls.ts`), so a new control needs none.
 */
import type { Locator, Page } from "@playwright/test";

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

/** Another person names the first item of the open list otherwise: the application is not told. */
async function anotherRenames(page: Page): Promise<void> {
  const row = page.locator("[data-key^='entry ']").first();
  const [, id = ""] = ((await row.getAttribute("data-key")) ?? "").split(" ");
  // The server speaks HTTP/2 alone, which the requests of Playwright do not.
  await page.evaluate(async (address) => {
    const body = JSON.stringify({ request: "rename", name: "Another name" });
    await fetch(address, { method: "POST", body: new TextEncoder().encode(body) });
  }, `/api/v1/entries/${id}/acts`);
}

/** The row `index` of the choices of Sign-in. */
function choice(page: Page, index: number): Locator {
  return page.getByRole("main").getByRole("button").nth(index);
}

/** The pointer goes to the row `index` of the choices of Sign-in. */
function pointAt(index: number): (page: Page) => Promise<void> {
  return (page) => choice(page, index).hover();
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
  /** The elements that move, as the trace names them. */
  readonly moves: RegExp;
  /** The width of the window, in CSS px, of what a phone does not have. */
  readonly width?: number;
  /** Whether nobody is signed in, where there are several identity providers (REL-6.1). */
  readonly isSignedOut?: boolean;
  /** What must be done before, unmeasured. */
  readonly before?: (page: Page) => Promise<void>;
  /** What starts it. */
  readonly start: (page: Page) => Promise<void>;
}

/** The width of a small computer, whose dialogs rise and whose administration has tabs. */
const COMPUTER = 1024;

/** The width of a window whose left bar is expanded. */
const WIDE = 1440;

/** Presses Escape. */
function escape(page: Page): Promise<void> {
  return page.keyboard.press("Escape");
}

/** Presses Rename in the open menu of an item. */
function rename(page: Page): Promise<void> {
  return page.getByRole("menuitem", { name: "Rename", exact: true }).tap();
}

/** Goes to the area `name` of the administration by its tab. */
function area(name: string): (page: Page) => Promise<void> {
  return (page) =>
    page
      .getByRole("navigation", { name: "Areas of administration" })
      .getByRole("link", { name })
      .tap();
}

/**
 * The movements of UXQ-5.1, on the list of 10 000 items where they have one. A new movement is a
 * new line; the end-to-end tests film the same ones (`end-to-end/movement/movements.ts`).
 */
export const MOVEMENTS: readonly Movement[] = [
  {
    name: "A card returns from a press",
    address: "/",
    moves: /ceyx-card/,
    before: async (page) => {
      await page.getByRole("main").getByRole("link", { name: /^Item/ }).first().hover();
      await page.mouse.down();
    },
    start: async (page) => {
      // The finger leaves the card before it is lifted: nothing is opened.
      await page.mouse.move(0, 0);
      await page.mouse.up();
    },
  },
  { name: "A menu opens", address: FOLDER, moves: /ceyx-menu/, start: press(ITEM) },
  {
    name: "A menu closes",
    address: FOLDER,
    moves: /ceyx-menu/,
    before: press(ITEM),
    start: escape,
  },
  {
    name: "A list of options opens",
    address: "/activity",
    moves: /ceyx-grows list/,
    start: (page) => page.getByRole("combobox").first().tap(),
  },
  {
    name: "A tooltip opens",
    address: FOLDER,
    moves: /tooltip/,
    start: (page) => page.getByRole("button", { name: ITEM }).first().focus(),
  },
  {
    name: "A dialog comes from below",
    address: FOLDER,
    moves: /ceyx-dialog/,
    before: press(ITEM),
    start: rename,
  },
  {
    name: "A dialog closes",
    address: FOLDER,
    moves: /ceyx-dialog/,
    before: act("Rename"),
    start: escape,
  },
  {
    name: "A dialog rises",
    address: FOLDER,
    moves: /ceyx-dialog/,
    width: COMPUTER,
    before: press(ITEM),
    start: rename,
  },
  {
    name: "Another screen",
    address: FOLDER,
    moves: /^DIV$/,
    start: (page) => page.getByRole("link", { name: "Home" }).first().tap(),
  },
  {
    name: "The mark of the tabs slides",
    address: "/admin/library",
    moves: /class='mark'/,
    width: COMPUTER,
    start: area("Activity"),
  },
  {
    name: "The mark of the segments slides",
    address: FOLDER,
    moves: /class='chosen/,
    start: (page) => page.getByRole("radiogroup").getByText("Cards", { exact: true }).tap(),
  },
  {
    name: "An item leaves a list",
    address: "/trash",
    moves: /class='row item'/,
    start: press("Recover"),
  },
  {
    name: "The left bar contracts",
    address: "/",
    moves: /^MAIN /,
    width: WIDE,
    start: press("Collapse the bar"),
  },
  {
    name: "An offer rises",
    address: FOLDER,
    moves: /class='offer/,
    start: anotherRenames,
  },
  {
    name: "The choices of Sign-in arrive",
    address: "/",
    moves: /class='item/,
    width: COMPUTER,
    isSignedOut: true,
    start: async (page) => {
      await page.reload();
    },
  },
  {
    name: "The surface of a choice slides",
    address: "/",
    moves: /class='mark/,
    width: COMPUTER,
    isSignedOut: true,
    before: pointAt(0),
    start: pointAt(2),
  },
  {
    name: "The light of the choices follows",
    address: "/",
    moves: /ceyx-light/,
    width: COMPUTER,
    isSignedOut: true,
    before: pointAt(0),
    start: pointAt(5),
  },
  {
    name: "The choices left fade",
    address: "/",
    moves: /class='(?:ceyx-initials|name)/,
    width: COMPUTER,
    isSignedOut: true,
    before: pointAt(1),
    start: async (page) => {
      // A click of Playwright would wait for the page the choice leads to.
      await page.mouse.down();
      await page.mouse.up();
    },
  },
  {
    name: "What was awaited arrives",
    address: "/admin/library",
    moves: /ceyx-arrives/,
    width: COMPUTER,
    start: area("People"),
  },
];

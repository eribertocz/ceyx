// The movements of the grammar (UXQ-5.1), each as a person starts it on the scenes of the
// application, for its film (UXQ-5.4) and for what it changes under reduced motion (DSG-7.3).
import type { Locator, Page } from "@playwright/test";

import type { Scene } from "../administration/scenes";
import { contentsDrawn, expect, openScene } from "../administration/screens";
import { quiet, settled, type TextOf } from "../base_components/gallery";
import { openSignIn } from "../shell/signin/signin";
import { holdFromTheStart } from "./film";

/** A movement of the grammar. */
export interface Movement {
  /** Its name, that of its images. */
  readonly name: string;
  /** The scene it is on, or the Sign-in screen with several identity providers. */
  readonly scene: Scene | "sign-in";
  /** What moves, or what holds it: a film starts once a movement of it did. */
  readonly moves: string;
  /** The width of the window, in CSS px; that of a small computer when absent. */
  readonly width?: number;
  /** Whether reduced motion takes it away whole: it is of a place or a size, or it closes. */
  readonly isStillWhenReduced?: boolean;
  /** What comes before it: the page made ready. */
  readonly ready?: (page: Page, t: TextOf) => Promise<void>;
  /** What starts it. */
  readonly start: (page: Page, t: TextOf) => Promise<void>;
}

/** How long the page is still before a film, in milliseconds: a slow runner draws late. */
const STILL = 500;

/** The width of the window of a film. */
const WIDTH = 1024;

/** The menu button of the item `name` on `page`. */
function menuOf(page: Page, t: TextOf, name: string): Locator {
  return page.getByRole("button", { name: t("item.menu", { name }) });
}

/** Opens the menu of Budget review on `page`. */
async function openMenu(page: Page, t: TextOf): Promise<void> {
  await menuOf(page, t, "Budget review").click();
  await expect(page.getByRole("menu")).toBeFocused();
}

/** Opens the dialog Rename of Budget review on `page`. */
async function rename(page: Page, t: TextOf): Promise<void> {
  await openMenu(page, t);
  await page.getByRole("menuitem", { name: t("item.rename"), exact: true }).click();
  await expect(page.getByRole("dialog").getByRole("textbox")).toBeFocused();
}

/** Opens the Sign-in screen with 8 identity providers on `page` (REL-6.1). */
async function openChoices(page: Page): Promise<void> {
  await openSignIn(page, { name: "Sales", issuers: "8" });
}

/** The row `index` of the choices of the Sign-in screen on `page`. */
function choice(page: Page, index: number): Locator {
  return page.getByRole("main").getByRole("button").nth(index);
}

/** Every movement of UXQ-5.1. */
export const MOVEMENTS: readonly Movement[] = [
  {
    name: "press",
    scene: "home",
    moves: ".ceyx-card",
    isStillWhenReduced: true,
    ready: async (page) => {
      await page.getByRole("main").getByRole("link", { name: "Margin by store" }).hover();
      await page.mouse.down();
    },
    start: async (page) => {
      await page.mouse.move(0, 0);
      await page.mouse.up();
    },
  },
  {
    name: "menu-opens",
    scene: "folders",
    moves: "[role='menu']",
    start: async (page, t) => menuOf(page, t, "Budget review").click(),
  },
  {
    name: "menu-closes",
    scene: "folders",
    moves: "[role='menu']",
    isStillWhenReduced: true,
    ready: openMenu,
    start: async (page) => page.keyboard.press("Escape"),
  },
  {
    name: "tooltip-opens",
    scene: "folders",
    moves: "[role='tooltip']",
    start: async (page, t) => menuOf(page, t, "Budget review").focus(),
  },
  {
    name: "dialog-opens",
    scene: "folders",
    moves: ".ceyx-dialog",
    ready: openMenu,
    start: async (page, t) =>
      page.getByRole("menuitem", { name: t("item.rename"), exact: true }).click(),
  },
  {
    name: "dialog-closes",
    scene: "folders",
    moves: ".ceyx-dialog",
    ready: rename,
    start: async (page) => page.keyboard.press("Escape"),
  },
  {
    name: "sheet-opens",
    scene: "folders",
    moves: ".ceyx-dialog",
    width: 390,
    ready: openMenu,
    start: async (page, t) =>
      page.getByRole("menuitem", { name: t("item.rename"), exact: true }).click(),
  },
  {
    name: "screen",
    scene: "home",
    moves: "main > div",
    ready: async (page, t) => {
      // Its chunk is prepared, so that only the movement is left (UXQ-6.3).
      await page
        .getByRole("navigation", { name: t("frame.bar.label") })
        .getByRole("link", { name: t("home.favorites") })
        .hover();
    },
    start: async (page, t) =>
      page
        .getByRole("navigation", { name: t("frame.bar.label") })
        .getByRole("link", { name: t("screen.folders") })
        .click(),
  },
  {
    name: "tabs",
    scene: "admin-library",
    moves: ".ceyx-tabs .mark",
    start: async (page, t) =>
      page
        .getByRole("navigation", { name: t("admin.areas") })
        .getByRole("link", { name: t("admin.area.activity") })
        .click(),
  },
  {
    name: "segments",
    scene: "activity",
    moves: ".ceyx-segmented",
    width: 1440,
    isStillWhenReduced: true,
    start: async (page, t) =>
      page
        .getByRole("radiogroup", { name: t("activity.outcome") })
        .getByText(t("activity.outcome.refused"))
        .click(),
  },
  {
    name: "list",
    scene: "trash",
    moves: "[data-key]",
    start: async (page, t) =>
      page
        .getByRole("table", { name: t("trash.entries") })
        .getByRole("button", { name: t("item.recover") })
        .first()
        .click(),
  },
  {
    name: "bar-contracts",
    scene: "home",
    moves: ".frame",
    isStillWhenReduced: true,
    start: async (page, t) => page.getByRole("button", { name: t("frame.bar.collapse") }).click(),
  },
  {
    name: "choices-arrive",
    scene: "sign-in",
    moves: ".ceyx-choices",
    isStillWhenReduced: true,
    start: async (page) => {
      await holdFromTheStart(page);
      await openChoices(page);
    },
  },
  {
    name: "choices-point",
    scene: "sign-in",
    moves: ".ceyx-choices .mark",
    isStillWhenReduced: true,
    ready: async (page) => choice(page, 0).hover(),
    start: async (page) => choice(page, 2).hover(),
  },
  {
    name: "choices-light",
    scene: "sign-in",
    moves: ".ceyx-light",
    isStillWhenReduced: true,
    ready: async (page) => choice(page, 0).hover(),
    start: async (page) => choice(page, 5).hover(),
  },
  {
    name: "choices-wait",
    scene: "sign-in",
    moves: ".ceyx-choices",
    isStillWhenReduced: true,
    ready: async (page) => choice(page, 1).hover(),
    start: async (page) => choice(page, 1).click(),
  },
  {
    name: "arrives",
    scene: "admin-health",
    moves: "main section",
    ready: async (page, t) => {
      await page
        .getByRole("navigation", { name: t("admin.areas") })
        .getByRole("link", { name: t("admin.area.library") })
        .click();
      await expect(page.getByText("Weekly report", { exact: true })).toBeVisible();
    },
    start: async (page, t) =>
      page
        .getByRole("navigation", { name: t("admin.areas") })
        .getByRole("link", { name: t("admin.area.people") })
        .click(),
  },
];

/** Opens the scene of `movement` on `page`, still, with everything before it done. */
export async function openMovement(page: Page, t: TextOf, movement: Movement): Promise<void> {
  if (movement.scene === "sign-in") {
    await openChoices(page);
  } else {
    await openScene(page, movement.scene, movement.width ?? WIDTH);
  }
  await page.setViewportSize({ width: movement.width ?? WIDTH, height: 640 });
  await expect(page.getByRole("main").getByRole("heading", { level: 1 })).toBeVisible();
  if (movement.scene !== "sign-in") {
    await page.waitForLoadState("networkidle");
    await contentsDrawn(page);
  }
  await quiet(page, STILL);
  await settled(page);
  await movement.ready?.(page, t);
  await quiet(page, STILL);
  await settled(page);
}

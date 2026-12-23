// The movements of the grammar (UXQ-5.1), each as a person starts it on the scenes of the
// application, for its film (UXQ-5.4) and for what it changes under reduced motion (DSG-7.3).
import type { Locator, Page } from "@playwright/test";

import type { Scene } from "../administration/scenes";
import { expect, openScene } from "../administration/screens";
import { settled, type TextOf } from "../base_components/gallery";

/** A movement of the grammar. */
export interface Movement {
  /** Its name, that of its images. */
  readonly name: string;
  /** The scene it is on. */
  readonly scene: Scene;
  /** The width of the window, in CSS px; that of a small computer when absent. */
  readonly width?: number;
  /** Whether reduced motion takes it away whole: it is of a place or a size, or it closes. */
  readonly isStillWhenReduced?: boolean;
  /** What comes before it: the page made ready. */
  readonly ready?: (page: Page, t: TextOf) => Promise<void>;
  /** What starts it. */
  readonly start: (page: Page, t: TextOf) => Promise<void>;
}

/** The width of the window of a film. */
const WIDTH = 1024;

/** The menu button of the item `name` on `page`. */
function menuOf(page: Page, t: TextOf, name: string): Locator {
  return page.getByRole("button", { name: t("item.menu", { name }) });
}

/** Opens the dialog Rename of Budget review on `page`. */
async function rename(page: Page, t: TextOf): Promise<void> {
  await menuOf(page, t, "Budget review").click();
  await page.getByRole("menuitem", { name: t("item.rename"), exact: true }).click();
}

/** Every movement of UXQ-5.1. */
export const MOVEMENTS: readonly Movement[] = [
  {
    name: "press",
    scene: "home",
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
    start: async (page, t) => menuOf(page, t, "Budget review").click(),
  },
  {
    name: "menu-closes",
    scene: "folders",
    isStillWhenReduced: true,
    ready: async (page, t) => menuOf(page, t, "Budget review").click(),
    start: async (page) => page.keyboard.press("Escape"),
  },
  {
    name: "tooltip-opens",
    scene: "folders",
    start: async (page, t) => menuOf(page, t, "Budget review").focus(),
  },
  {
    name: "dialog-opens",
    scene: "folders",
    ready: async (page, t) => menuOf(page, t, "Budget review").click(),
    start: async (page, t) =>
      page.getByRole("menuitem", { name: t("item.rename"), exact: true }).click(),
  },
  {
    name: "dialog-closes",
    scene: "folders",
    ready: rename,
    start: async (page) => page.keyboard.press("Escape"),
  },
  {
    name: "sheet-opens",
    scene: "folders",
    width: 390,
    ready: async (page, t) => menuOf(page, t, "Budget review").click(),
    start: async (page, t) =>
      page.getByRole("menuitem", { name: t("item.rename"), exact: true }).click(),
  },
  {
    name: "screen",
    scene: "home",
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
    start: async (page, t) =>
      page
        .getByRole("navigation", { name: t("admin.areas") })
        .getByRole("link", { name: t("admin.area.activity") })
        .click(),
  },
  {
    name: "segments",
    scene: "activity",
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
    isStillWhenReduced: true,
    start: async (page, t) => page.getByRole("button", { name: t("frame.bar.collapse") }).click(),
  },
  {
    name: "arrives",
    scene: "admin-health",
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
  await openScene(page, movement.scene, movement.width ?? WIDTH);
  await page.setViewportSize({ width: movement.width ?? WIDTH, height: 640 });
  await expect(page.getByRole("main").getByRole("heading", { level: 1 })).toBeVisible();
  await page.waitForLoadState("networkidle");
  await movement.ready?.(page, t);
  await settled(page);
}

// What the tests of the screens of 0.3.0 in a real browser share: opening a scene of the test page
// (`scenes.ts`), drawn by `harness.ts`, which the page loads from the source folder through the
// address Vite gives a file outside the root of the page (`/@fs/<path>`), `width` CSS px wide.
import type { Page } from "@playwright/test";
import { fileURLToPath } from "node:url";

import { expect } from "../base_components/gallery";
import type { Scene } from "./scenes";

export { expect, test } from "../base_components/gallery";

/** The address of `harness.ts` on the server of the test page. */
const HARNESS = `/@fs${fileURLToPath(new URL("harness.ts", import.meta.url))}`;

/** The module `harness.ts`, as the page loads it. */
interface HarnessModule {
  /** Draws the scene `name`. */
  readonly mountScene: (name: string) => Promise<void>;
}

/** The two widths of the reference images (FLU-6.4): a phone and a computer. */
export const WIDTHS = [390, 1440] as const;

/** Opens the scene `scene`, `width` CSS px wide, once its `main` is drawn. */
export async function openScene(page: Page, scene: Scene, width: number): Promise<void> {
  await page.setViewportSize({ width, height: 900 });
  await page.goto("/");
  await page.evaluate(
    async ([address, name]) => {
      const harness = (await import(/* @vite-ignore */ address)) as HarnessModule;
      await harness.mountScene(name);
    },
    [HARNESS, scene] as const,
  );
  await expect(page.getByRole("main")).toBeVisible();
}

/** Waits until what the scene of `page` reads is drawn: rows, cards or figures, and none waiting. */
export async function contentsDrawn(page: Page): Promise<void> {
  const contents = "[role='row'][aria-rowindex], article, .ceyx-figure";
  await expect(page.getByRole("main").locator(contents).first()).toBeVisible();
  await expect(page.locator("[aria-busy='true']")).toHaveCount(0);
}

/**
 * Makes the window as high as the page, so that the whole screen is in its image: as high as it is
 * with its own fonts, whose names may take more lines than those of the fonts before them.
 */
export async function fitHeight(page: Page, width: number): Promise<void> {
  const height = await page.evaluate(async () => {
    await document.fonts.ready;
    return document.documentElement.scrollHeight;
  });
  await page.setViewportSize({ width, height: Math.max(height, 900) });
}

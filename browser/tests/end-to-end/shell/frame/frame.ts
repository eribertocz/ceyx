// What the tests of the frame share: opening the fixture of the frame of the test page with its
// installation values, and a PNG logo of a given size, answered by the test itself.
import type { Page } from "@playwright/test";

import { expect } from "../../base_components/gallery";

export { expect, test } from "../../base_components/gallery";

/** The installation values and the protocol the fixture of the frame is opened with. */
export interface FrameValues {
  /** The company name. */
  readonly name?: string;
  /** The address of the logo for light themes. */
  readonly logo?: string;
  /** The help address. */
  readonly help?: string;
  /** Development mode. */
  readonly development?: boolean;
  /** Whether the screen has shortcuts. */
  readonly shortcuts?: boolean;
  /** The protocol of the navigation of the document. */
  readonly protocol?: string;
}

/** Open the frame with `values`, once it is drawn. */
export async function openFrame(page: Page, values: FrameValues = {}): Promise<void> {
  const parameters = new URLSearchParams({ fixture: "frame" });
  for (const key of ["name", "logo", "help", "protocol"] as const) {
    const value = values[key];
    if (value !== undefined) {
      parameters.set(key, value);
    }
  }
  if (values.development === true) {
    parameters.set("development", "1");
  }
  if (values.shortcuts === true) {
    parameters.set("shortcuts", "1");
  }
  await page.goto(`/?${parameters.toString()}`);
  await expect(page.getByRole("main")).toBeVisible();
}

/** Answer `address` on `page` with a PNG logo `width` × `height` pixels, drawn by the page. */
export async function answerLogo(
  page: Page,
  address: string,
  width: number,
  height: number,
): Promise<void> {
  await page.goto("/");
  const encoded = await page.evaluate(
    ([pixelsWide, pixelsHigh]) => {
      const canvas = document.createElement("canvas");
      canvas.width = pixelsWide;
      canvas.height = pixelsHigh;
      const context = canvas.getContext("2d");
      context?.fillRect(0, 0, pixelsWide, pixelsHigh);
      return canvas.toDataURL("image/png").split(",")[1] ?? "";
    },
    [width, height] as const,
  );
  await page.route(`**${address}`, (route) =>
    route.fulfill({ status: 200, contentType: "image/png", body: Buffer.from(encoded, "base64") }),
  );
}

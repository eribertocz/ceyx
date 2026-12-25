// What the tests of the Sign-in screen share: opening the fixture of the Sign-in screen of the
// test page with its installation values and its notice, and a PNG logo of a given size.
import type { Page } from "@playwright/test";

import { expect } from "../../base_components/gallery";

export { expect, test } from "../../base_components/gallery";
export { answerLogo } from "../frame/frame";

/** The installation values and the notice the Sign-in screen is opened with. */
export interface SignInValues {
  /** The installation's name. */
  readonly name?: string;
  /** The address of the logo for light themes. */
  readonly logo?: string;
  /** The code of the fragment of a failed sign-in (CON-43.4). */
  readonly code?: string;
  /** Its request identifier. */
  readonly request?: string;
  /** Its seconds to wait. */
  readonly retry?: string;
  /** How many identity providers the installation has (REL-6.1); one when absent. */
  readonly issuers?: string;
}

/** Open the Sign-in screen with `values`, once it is drawn. */
export async function openSignIn(page: Page, values: SignInValues = {}): Promise<void> {
  const parameters = new URLSearchParams({ fixture: "signin" });
  for (const key of ["name", "logo", "code", "request", "retry", "issuers"] as const) {
    const value = values[key];
    if (value !== undefined) {
      parameters.set(key, value);
    }
  }
  await page.goto(`/?${parameters.toString()}`);
  await expect(page.getByRole("main")).toBeVisible();
}

/** The form of the Sign-in screen. */
export function formOf(page: Page) {
  return page.locator('[data-part="form"]');
}

// What the tests of the reload offer share (ADM-11.2): the answers of the server, given by the
// test itself, each with the `Ceyx-Version` of a newer server (the installation, an event stream
// that stays shut, the capabilities), and the start of the Shell on the test page through
// `harness.ts`, loaded through the address Vite gives a file outside the root of the page.
import type { Page } from "@playwright/test";
import { fileURLToPath } from "node:url";

import { expect } from "../../base_components/gallery";

export { expect, test } from "../../base_components/gallery";

/** The address of `harness.ts` on the server of the test page. */
const HARNESS = `/@fs${fileURLToPath(new URL("harness.ts", import.meta.url))}`;

/** The address the page is opened at, which "Reload" opens again. */
export const PLACE = "/?view=1";

/** The version the server of the tests answers with: one no application is built as. */
const SERVER_VERSION = "99.0.0";

/** The module `harness.ts`, as the page loads it. */
interface HarnessModule {
  /** Starts the Shell. */
  readonly startHarness: () => Promise<void>;
}

/** The JSON answer `document`, from a server of another version. */
function json(document: unknown) {
  return {
    status: 200,
    contentType: "application/json",
    headers: { "Ceyx-Version": SERVER_VERSION },
    body: JSON.stringify(document),
  };
}

/** Answers the requests of the Shell on `page`, in `language`, from a server of another version. */
async function answerServer(page: Page, language: "en" | "es"): Promise<void> {
  await page.route("**/installation", (route) =>
    route.fulfill(
      json({
        contract: "ceyx.installation",
        contract_version: "1.0.0",
        development: false,
        language,
        locale: language === "es" ? "es-ES" : "en-US",
      }),
    ),
  );
  await page.route("**/api/v1/events", (route) => route.abort());
  await page.route("**/api/v1/capabilities", (route) =>
    route.fulfill(json({ contract: "ceyx.capabilities", contract_version: "1.0.0" })),
  );
}

/** Loads every face of the typeface the page declares, so that the offer is drawn once. */
async function loadTypefaces(page: Page): Promise<void> {
  await page.evaluate(async () => {
    await Promise.all([...document.fonts].map((face) => face.load()));
  });
}

/** Opens the Shell at `PLACE` in `language`, once the reload offer is shown. */
export async function openOffer(page: Page, language: "en" | "es"): Promise<void> {
  await answerServer(page, language);
  await page.goto(PLACE);
  await loadTypefaces(page);
  await page.evaluate(async (address) => {
    const harness = (await import(/* @vite-ignore */ address)) as HarnessModule;
    await harness.startHarness();
  }, HARNESS);
  await expect(page.locator("[data-component='reload']")).toBeVisible();
}

/** The language of the project whose locale is `locale`. */
export function languageOf(locale: string | undefined): "en" | "es" {
  return locale?.startsWith("es") === true ? "es" : "en";
}

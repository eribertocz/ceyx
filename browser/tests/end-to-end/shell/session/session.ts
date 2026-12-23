// What the tests of the session warning share: the answers of the server, given by the test
// itself (the installation, one `session_ending` on the event stream, the capabilities and the
// Sign-in page), and the start of the Shell on the test page through `harness.ts`, loaded through
// the address Vite gives a file outside the root of the page (`/@fs/<path>`).
import type { Page } from "@playwright/test";
import { fileURLToPath } from "node:url";

import { expect } from "../../base_components/gallery";

export { expect, test } from "../../base_components/gallery";

/** The address of `harness.ts` on the server of the test page. */
const HARNESS = `/@fs${fileURLToPath(new URL("harness.ts", import.meta.url))}`;

/** The address the page is opened at: a path and a query, the place "Continue" keeps. */
export const PLACE = "/?view=1";

/** The module `harness.ts`, as the page loads it. */
interface HarnessModule {
  /** Starts the Shell. */
  readonly startHarness: () => Promise<void>;
}

/** The end a warning announces. */
export type SessionEnd = "idle" | "longest";

/** What the server of a test received. */
export interface Received {
  /** The values of `Ceyx-Request` of the requests for the capabilities, in order. */
  readonly capabilities: string[];
  /** The number of requests for the event stream. */
  events: number;
}

/** The JSON answer `document`. */
function json(document: unknown) {
  return { status: 200, contentType: "application/json", body: JSON.stringify(document) };
}

/** The message of a `session_ending` of `secondsLeft` before `end`. */
function endingMessage(secondsLeft: number, end: SessionEnd): string {
  const data = JSON.stringify({
    contract: "ceyx.event",
    contract_version: "1.0.0",
    id: "f1:0000000000000042",
    event: "session_ending",
    at: "2026-12-14T09:55:00Z",
    detail: { seconds_left: secondsLeft, end },
  });
  return `id: f1:0000000000000042\nevent: session_ending\ndata: ${data}\n\n`;
}

/**
 * Answers the requests of the Shell on `page`, in `language`: the event stream gives one
 * `session_ending` of `secondsLeft` before `end`, then refuses to open again.
 */
async function answerServer(
  page: Page,
  language: "en" | "es",
  secondsLeft: number,
  end: SessionEnd,
): Promise<Received> {
  const received: Received = { capabilities: [], events: 0 };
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
  await page.route("**/api/v1/events", (route) => {
    received.events += 1;
    return received.events === 1
      ? route.fulfill({
          status: 200,
          contentType: "text/event-stream",
          body: endingMessage(secondsLeft, end),
        })
      : route.abort();
  });
  await page.route("**/api/v1/capabilities", (route) => {
    received.capabilities.push(route.request().headers()["ceyx-request"] ?? "");
    return route.fulfill(json({ contract: "ceyx.capabilities", contract_version: "1.0.0" }));
  });
  await page.route(
    (url) => url.pathname === "/signin",
    (route) =>
      route.fulfill({
        status: 200,
        contentType: "text/html",
        body: "<!doctype html><title>Sign in</title>",
      }),
  );
  return received;
}

/**
 * Loads every face of the typeface the page declares, so that the warning is drawn once, in its
 * own typeface: drawn first in the fallback typeface and again when the faces arrive, the
 * anti-aliased pixels of its rounded corners, on a position of a fraction of a pixel, differ from
 * run to run with the moment they arrive.
 */
async function loadTypefaces(page: Page): Promise<void> {
  await page.evaluate(async () => {
    await Promise.all([...document.fonts].map((face) => face.load()));
  });
}

/**
 * Opens the Shell at `PLACE` in `language`, with one `session_ending` of `secondsLeft` before
 * `end`, once the warning is shown; gives what the server received.
 */
export async function openWarning(
  page: Page,
  language: "en" | "es",
  secondsLeft: number,
  end: SessionEnd,
  opening: () => Promise<void> = () => Promise.resolve(),
): Promise<Received> {
  const received = await answerServer(page, language, secondsLeft, end);
  await page.goto(PLACE);
  await loadTypefaces(page);
  await page.evaluate(async (address) => {
    const harness = (await import(/* @vite-ignore */ address)) as HarnessModule;
    await harness.startHarness();
  }, HARNESS);
  await opening();
  await expect(page.getByRole("alertdialog")).toBeVisible();
  return received;
}

/** The language of the project whose locale is `locale`. */
export function languageOf(locale: string | undefined): "en" | "es" {
  return locale?.startsWith("es") === true ? "es" : "en";
}

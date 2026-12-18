// What the tests of the Preferences screen in a real browser share (ENG-5.7): the application
// opened at `/preferences`, with the server answered by the test itself from invented data
// (TST-1.5), so that no request leaves the machine; and the texts of the language of the project.
import type { Page, Route } from "@playwright/test";
import { fileURLToPath } from "node:url";

import { expect } from "../../base_components/gallery";

export { expect, test } from "../../base_components/gallery";

/** The address of the application page, served by the test page's server from its own folder. */
const APPLICATION = `/@fs${fileURLToPath(new URL("./application.html", import.meta.url))}`;

/** The invented installation values. */
const INSTALLATION = {
  contract: "ceyx.installation",
  contract_version: "1.0.0",
  development: false,
  language: "en",
  locale: "en-US",
};

/** The invented person, with `preferences`. */
export function personWith(preferences: Record<string, unknown>) {
  return {
    contract: "ceyx.person",
    contract_version: "1.0.0",
    id: { issuer: "https://identity.example.invalid", subject: "person-1" },
    last_sign_in: "2026-12-01",
    name: "Mariana Rojas",
    email: "mariana.rojas@andina.example",
    preferences,
  };
}

/** The handle of an invented session, of one repeated hexadecimal `digit`. */
export function handleOf(digit: string): string {
  return digit.repeat(64);
}

/** The invented sessions: this computer, a phone and a tablet. */
const SESSIONS = {
  contract: "ceyx.sessions",
  contract_version: "1.0.0",
  sessions: [
    {
      handle: handleOf("a"),
      kind: "person",
      device: "computer",
      started: "2026-12-18T08:12:00Z",
      last_used: "2026-12-18T08:30:00Z",
      current: true,
    },
    {
      handle: handleOf("b"),
      kind: "person",
      device: "phone",
      started: "2026-12-17T19:40:00Z",
      last_used: "2026-12-18T07:55:00Z",
      current: false,
    },
    {
      handle: handleOf("c"),
      kind: "person",
      device: "tablet",
      started: "2026-12-15T10:03:00Z",
      last_used: "2026-12-16T16:21:00Z",
      current: false,
    },
  ],
};

/** The invented capabilities of 0.2.0, with the default `formats` locales. */
const CAPABILITIES = {
  contract: "ceyx.capabilities",
  contract_version: "1.0.0",
  ceyx_version: "0.2.0",
  keep_until: "2026-12-01T10:00:00Z",
  contracts: [
    { contract: "ceyx.capabilities", major: 1 },
    { contract: "ceyx.person", major: 1 },
    { contract: "ceyx.sessions", major: 1 },
  ],
  accipiter: { version: "0.8.0", contract_versions: {}, functions: [] },
  role: "author",
  may: ["own_activity"],
  panel_types: [],
  size_classes: [],
  operators: [],
  design_defaults: { sets: [] },
  palettes: [],
  themes: ["light", "dark", "high-contrast-light", "high-contrast-dark"],
  typefaces: [],
  unicode_version: "16.0.0",
  export_formats: [],
  link_hosts: [],
  limits: { contracts: {}, use: {}, accipiter: {} },
  languages: {
    interface: ["es", "en"],
    locales: ["es-ES", "es-MX", "en-US", "en-GB"],
    language: "en",
    locale: "en-US",
  },
  commands: [],
};

/** How the server of a test answers a change of the record. */
export type Changes = "accepted" | "refused";

/** What the server of a test was sent. */
export interface Sent {
  /** The bodies of `PATCH /me`, in order. */
  readonly changes: unknown[];
  /** The handles of the sessions ended, in order. */
  readonly ended: string[];
}

/** Fulfils `route` with the JSON `body` and `status`. */
function fulfil(route: Route, body: unknown, status = 200): Promise<void> {
  return route.fulfill({ status, contentType: "application/json", body: JSON.stringify(body) });
}

/** The error answer of a refused preference (CON-19.6). */
const REFUSED = {
  contract: "ceyx.error",
  contract_version: "1.0.0",
  code: "CYX_PERSON_PREFERENCE_INVALID",
  class: "invalid_document",
  source: "ceyx",
  message: "This preference value is not accepted.",
  request_id: "0193f1a2-7c4e-7a1b-9c2d-3e4f5a6b7c8d",
};

/**
 * Opens the Preferences screen for a person with `preferences`, in the language of the browser
 * unless they name one, the server accepting or refusing the changes as `changes` says, once its
 * texts are drawn in their typeface.
 */
export async function openPreferences(
  page: Page,
  preferences: Record<string, unknown> = {},
  changes: Changes = "accepted",
): Promise<Sent> {
  const sent: Sent = { changes: [], ended: [] };
  await page.goto("about:blank");
  const language = (await page.evaluate(() => navigator.language)).startsWith("es") ? "es" : "en";
  let held: Record<string, unknown> = {
    language,
    formats: language === "es" ? "es-ES" : "en-US",
    ...preferences,
  };
  await page.route("**/installation", (route) => fulfil(route, INSTALLATION));
  await page.route("**/api/v1/capabilities", (route) => fulfil(route, CAPABILITIES));
  await page.route("**/api/v1/me/sessions**", (route) => {
    const request = route.request();
    if (request.method() === "DELETE") {
      sent.ended.push(request.url().split("/").at(-1) ?? "");
      return route.fulfill({ status: 204 });
    }
    return fulfil(route, SESSIONS);
  });
  await page.route("**/api/v1/me", (route) => {
    const request = route.request();
    if (request.method() !== "PATCH") {
      return fulfil(route, personWith(held));
    }
    const body: unknown = request.postDataJSON();
    sent.changes.push(body);
    if (changes === "refused") {
      return fulfil(route, REFUSED, 400);
    }
    const changed =
      typeof body === "object" && body !== null && "preferences" in body ? body.preferences : {};
    held = typeof changed === "object" && changed !== null ? { ...changed } : {};
    return fulfil(route, personWith(held));
  });
  await page.goto(APPLICATION);
  await expect(page.getByRole("main").getByRole("heading", { level: 1 })).toBeVisible();
  await page.evaluate(async () => {
    await document.fonts.ready;
  });
  return sent;
}

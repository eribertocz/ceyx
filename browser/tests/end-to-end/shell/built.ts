// The application as it is released, answered in the place of the server over the invented library,
// with the policy the server sends with its document (UXQ-5.6, ADM-8.9).
import { existsSync, readFileSync } from "node:fs";
import { extname, join } from "node:path";

import type { Page, Route } from "@playwright/test";

import { CAPABILITIES, INSTALLATION, SESSIONS } from "../../../src/server_client/test_server/data";
import { PERSON } from "../../administration/library";
import { applicationPolicy } from "../../policy";
import { libraryOf } from "../administration/scenes";
import { applicationFolder } from "../server";

/** The media types of the files of the application. */
const MEDIA_TYPES: Readonly<Record<string, string>> = {
  ".css": "text/css",
  ".js": "text/javascript",
  ".png": "image/png",
  ".svg": "image/svg+xml",
  ".webmanifest": "application/manifest+json",
  ".woff2": "font/woff2",
};

/** The documents answered outside the library, by address. */
const DOCUMENTS: Readonly<Record<string, unknown>> = {
  "/api/v1/me": {
    contract: "ceyx.person",
    contract_version: "1.0.0",
    id: PERSON,
    name: "Mariana Rojas",
    last_sign_in: "2026-12-01",
    preferences: {},
  },
  "/api/v1/me/sessions": SESSIONS,
  "/api/v1/capabilities": {
    ...CAPABILITIES,
    may: ["view", "favorites", "delete", "folders", "own_activity"],
    administration: ["folders", "library", "people", "activity", "health"],
  },
};

const library = libraryOf("home");

/** What of the server a test sets. */
export interface Served {
  /** What the installation is besides that of the tests: its name, its logos, its brand. */
  readonly installation?: Readonly<Record<string, unknown>>;
  /** How long `GET /installation` takes to answer, in milliseconds. */
  readonly opensIn?: number;
  /** Whether nobody is signed in. */
  readonly isSignedOut?: boolean;
}

/** The answer of `GET /me` to a person who is not signed in. */
const NOT_SIGNED_IN = {
  contract: "ceyx.error",
  contract_version: "1.0.0",
  code: "CYX_SIGN_REQUIRED",
  class: "not_signed_in",
  source: "ceyx",
  message: "Sign in to continue.",
  request_id: "01938f2a-5b6c-7d8e-9f01-23456789abcd",
};

/** Resolves after `milliseconds`. */
function after(milliseconds: number): Promise<void> {
  return new Promise((resolve) => {
    setTimeout(resolve, milliseconds);
  });
}

/** Answers every request of `page` as a server does, with what `served` sets. */
export async function serveApplication(page: Page, served: Served = {}): Promise<void> {
  await page.route("**/*", async (route) => {
    const { pathname } = new URL(route.request().url());
    if (pathname === "/installation") {
      await after(served.opensIn ?? 0);
      await route.fulfill({ json: { ...INSTALLATION, ...served.installation } });
    } else if (pathname === "/api/v1/me" && served.isSignedOut === true) {
      await route.fulfill({ status: 401, json: NOT_SIGNED_IN });
    } else {
      await answer(route);
    }
  });
}

/** Answers `route` as the server does: a file, a document of the API, or the application. */
async function answer(route: Route): Promise<void> {
  const request = route.request();
  const { pathname, search } = new URL(request.url());
  const file = join(applicationFolder, pathname);
  if (extname(pathname) !== "" && existsSync(file)) {
    await route.fulfill({
      body: readFileSync(file),
      contentType: MEDIA_TYPES[extname(pathname)] ?? "text/plain",
    });
  } else if (pathname === "/api/v1/events") {
    // The stream says nothing: it stays open for as long as the page is.
  } else if (DOCUMENTS[pathname] !== undefined) {
    await route.fulfill({ json: DOCUMENTS[pathname] });
  } else if (pathname.startsWith("/api/")) {
    const body = request.postDataBuffer();
    const response = await library.fetch(`${pathname}${search}`, {
      method: request.method(),
      ...(body === null ? {} : { body: new Uint8Array(body) }),
    });
    await route.fulfill({
      status: response.status,
      contentType: "application/json",
      body: await response.text(),
    });
  } else {
    await route.fulfill({
      body: readFileSync(join(applicationFolder, "index.html")),
      contentType: "text/html",
      headers: { "Content-Security-Policy": applicationPolicy() },
    });
  }
}

// The application as it is released, under the policy the server sends with its document (UXQ-5.6,
// ADM-8.9; excellence.md test case 22): every screen opens, every icon and the logo are drawn, and the
// browser refuses nothing. The test answers in the place of the server, over the invented library.
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { extname, join } from "node:path";

import { expect, test, type Page, type Route } from "@playwright/test";

import { CAPABILITIES, INSTALLATION, SESSIONS } from "../../../src/server_client/test_server/data";
import { PERSON } from "../../administration/library";
import { applicationPolicy } from "../../policy";
import { libraryOf } from "../administration/scenes";
import { applicationFolder } from "../server";

/** The screens, each by its address. */
const SCREENS = [
  "/",
  "/?search=sales",
  "/folders",
  "/folders/f_north",
  "/trash",
  "/preferences",
  "/activity",
  "/admin/folders",
  "/admin/library",
  "/admin/people",
  "/admin/activity",
  "/admin/health",
  "/nowhere",
] as const;

/** The media types of the files of the application. */
const MEDIA_TYPES: Readonly<Record<string, string>> = {
  ".css": "text/css",
  ".js": "text/javascript",
  ".svg": "image/svg+xml",
  ".woff2": "font/woff2",
};

/** The documents answered outside the library, by address. */
const DOCUMENTS: Readonly<Record<string, unknown>> = {
  "/installation": INSTALLATION,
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

/** What the browser refused in `page`, and what it asked for and was not given, as they come. */
function refusalsOf(page: Page): string[] {
  const refused: string[] = [];
  page.on("console", (message) => {
    if (/content security policy|trusted/iu.test(message.text())) {
      refused.push(message.text());
    }
  });
  page.on("pageerror", (error) => refused.push(error.message));
  page.on("response", (response) => {
    if (!response.ok() && !response.url().includes("/api/")) {
      refused.push(response.url());
    }
  });
  return refused;
}

/** The pictures of `page` that are not drawn: an icon without its file, or an image without its own. */
function missingPictures(page: Page): Promise<string[]> {
  return page.evaluate(async () => {
    const icons = [...document.querySelectorAll<HTMLElement>("[data-icon]")]
      .map((icon) => /url\("(?<file>[^"]+)"\)/u.exec(getComputedStyle(icon).maskImage)?.groups)
      .flatMap((groups) => (groups === undefined ? [] : [groups["file"] ?? ""]));
    const images = [...document.images].map((image) => image.src);
    const drawn = await Promise.all(
      [...new Set([...icons, ...images])].map(async (file) => {
        const picture = new Image();
        picture.src = file;
        return picture.decode().then(
          () => [],
          () => [file],
        );
      }),
    );
    return icons.length === 0 ? ["no icon"] : drawn.flat();
  });
}

for (const address of SCREENS) {
  test(`uxq_5_6_the_test_case_22_nothing_is_refused_and_every_icon_is_drawn: ${address}`, async ({
    page,
  }) => {
    const refused = refusalsOf(page);
    await page.route("**/*", answer);
    await page.goto(address);
    await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
    await expect(page.locator("[aria-busy='true']")).toHaveCount(0);
    expect(await missingPictures(page)).toEqual([]);
    expect(refused).toEqual([]);
  });
}

test("uxq_5_6_the_test_case_22_no_picture_is_written_into_a_script_or_a_style_sheet", () => {
  const folder = join(applicationFolder, "assets");
  const holding = readdirSync(folder)
    .filter((name) => /\.(?:js|css)$/u.test(name))
    .filter((name) => /data:(?:image|font)/u.test(readFileSync(join(folder, name), "utf8")));
  expect(holding).toEqual([]);
});

// The application as it is released, under the policy the server sends with its document (UXQ-5.6,
// ADM-8.9; excellence.md test case 22): every screen opens, every icon and the logo are drawn, and the
// browser refuses nothing. The test answers in the place of the server, over the invented library.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";

import { expect, test, type Page } from "@playwright/test";

import { applicationFolder } from "../server";
import { serveApplication } from "./built";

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
    const marks = [...document.querySelectorAll<HTMLElement>(".ceyx-mark")]
      .map((mark) => getComputedStyle(mark))
      .map((style) => (style.maskImage === "none" ? style.backgroundImage : style.maskImage))
      .map((drawing) => /url\("(?<file>[^"]+)"\)/u.exec(drawing)?.groups?.["file"] ?? "");
    const images = [...document.images].map((image) => image.src);
    const drawn = await Promise.all(
      [...new Set([...icons, ...marks, ...images])].map(async (file) => {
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
    await serveApplication(page);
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

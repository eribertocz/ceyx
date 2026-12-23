// The projects of the walks (UXQ-1.1). On a pull request a walk is done in Chromium, in English and
// at a phone and a computer, by one project whose name the check `interaction` selects. Every night
// (`full-matrix`, which sets `CEYX_WALKS` to `every`) the walks are done in the three browsers, in
// both languages and in the pseudo-language, at the nine widths of UXQ-1.5.
import { devices, type PlaywrightTestOptions, type Project } from "@playwright/test";

import { browsers, type Browser } from "../matrix";
import type { WalkLanguage, WalkOptions } from "./walker";

/** What each browser is given. */
const DEVICES: Readonly<Record<Browser, (typeof devices)[string]>> = {
  chromium: devices["Desktop Chrome"],
  firefox: devices["Desktop Firefox"],
  webkit: devices["Desktop Safari"],
};

/** The nine widths of UXQ-1.5, in CSS px. */
const EVERY_WIDTH = [320, 390, 600, 834, 1024, 1440, 1920, 2560, 3840];

/** The widths of a pull request: a phone and a computer. */
const TWO_WIDTHS = [390, 1440];

/**
 * The most a walk takes, in milliseconds: what it does, and each width it is measured at. It is
 * where a walk that hangs is stopped, and never how long one waits.
 */
const WALK_TIME = 30_000;
const WIDTH_TIME = 30_000;

/** The languages of the walks. */
const LANGUAGES: readonly WalkLanguage[] = ["en", "es", "pseudo"];

/** The walks in `browser` and `language`, at `widths`. */
function walksIn(
  browser: Browser,
  language: WalkLanguage,
  widths: readonly number[],
): Project<PlaywrightTestOptions & WalkOptions> {
  return {
    name: `interaction-${browser}-walks-${language}`,
    testDir: "./walks",
    testMatch: "**/*.walk.end-to-end.ts",
    dependencies: ["icons"],
    timeout: WALK_TIME + widths.length * WIDTH_TIME,
    use: { ...DEVICES[browser], locale: language === "es" ? "es" : "en", language, widths },
  };
}

/** The projects of the walks of this run. */
function walkProjects(): Project<PlaywrightTestOptions & WalkOptions>[] {
  return process.env["CEYX_WALKS"] === "every"
    ? LANGUAGES.flatMap((language) =>
        browsers.map((browser) => walksIn(browser, language, EVERY_WIDTH)),
      )
    : [walksIn("chromium", "en", TWO_WIDTHS)];
}

/**
 * The projects `others` with those of the walks among them, evenly: the night is done in parts that
 * follow this order (CIN-3.18), and a walk takes longer than most tests.
 */
export function withWalks(others: readonly Project[]): Project[] {
  const walks = walkProjects();
  const every = others.length / walks.length;
  return others.flatMap((project, index) => {
    const isPlace = Math.floor((index + 1) / every) > Math.floor(index / every);
    const walk = walks[Math.floor((index + 1) / every) - 1];
    return isPlace && walk !== undefined ? [project, walk] : [project];
  });
}

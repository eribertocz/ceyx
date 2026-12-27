// The matrix of the checks in a real browser (TST-2.3, TST-2.5 kinds 9 to 11, CIN-1.2, CIN-2.1):
// one Playwright project for each kind, browser, appearance and language, named
// `<kind>-<browser>-<appearance>-<language>`, so that a pull request selects its part by name
// (Chromium and English) and the nightly `full-matrix` runs them all. Image tests run in Chromium
// alone, the one pinned browser of TST-2.1.
import { devices, type PlaywrightTestOptions, type Project } from "@playwright/test";

/**
 * The kinds of test that run in a real browser (TST-2.5). A project of a kind runs the tests of
 * the folder of that kind, `<kind>/`, and the files `<name>.<kind>.end-to-end.ts` of the folders
 * of the parts of the application, at any depth (`base_components/`, `shell/`, ...).
 */
export const kinds = ["image", "interaction", "accessibility"] as const;

/** A kind of test that runs in a real browser. */
export type Kind = (typeof kinds)[number];

/** The browsers of the pinned test runner (TST-3.4). */
export const browsers = ["chromium", "firefox", "webkit"] as const;

/** A browser of the pinned test runner. */
export type Browser = (typeof browsers)[number];

/** The four appearances (TST-2.3): light, dark, high contrast and forced colors. */
export const appearances = ["light", "dark", "high-contrast", "forced-colors"] as const;

/** One of the four appearances. */
export type Appearance = (typeof appearances)[number];

/** The interface languages (PRI-21), as the locale of the browser. */
export const languages = ["en", "es"] as const;

/** An interface language. */
export type Language = (typeof languages)[number];

/** The options of the browser that give each appearance, as media features it reports. */
type AppearanceOptions = Pick<PlaywrightTestOptions, "colorScheme" | "contrast" | "forcedColors">;

const appearanceOptions: Record<Appearance, AppearanceOptions> = {
  light: { colorScheme: "light", contrast: "no-preference", forcedColors: "none" },
  dark: { colorScheme: "dark", contrast: "no-preference", forcedColors: "none" },
  "high-contrast": { colorScheme: "light", contrast: "more", forcedColors: "none" },
  "forced-colors": { colorScheme: "light", contrast: "no-preference", forcedColors: "active" },
};

const browserDevices: Record<Browser, (typeof devices)[string]> = {
  chromium: devices["Desktop Chrome"],
  firefox: devices["Desktop Firefox"],
  webkit: devices["Desktop Safari"],
};

/**
 * The launch options of Chromium for the image projects: every tile is rasterized whole, by one
 * thread, so that a part painted after the first raster, such as a focus ring, is drawn the same
 * way on every run (TST-2.1).
 */
const IMAGE_LAUNCH = { args: ["--disable-partial-raster", "--num-raster-threads=1"] };

/**
 * The options of the image projects. For each image Playwright writes an element `style` into the
 * page, which stills the caret and has the page work out its colors again: the policy of the server
 * refuses it. So the images alone are drawn without the policy; every screen is opened under it by the
 * other projects, and by the test of the built application (UXQ-5.6).
 */
const IMAGE_USE = { launchOptions: IMAGE_LAUNCH, bypassCSP: true };

/** The browsers a kind runs in: image tests in Chromium alone (TST-2.1), the others in all. */
function browsersOf(kind: Kind): readonly Browser[] {
  return kind === "image" ? ["chromium"] : browsers;
}

/**
 * Where the reference image `<arg>` of a project is: in `references/` beside its test file, so
 * that `image/` keeps its own and each part of the application has its own.
 */
const REFERENCES = "{testDir}/{testFileDir}/references/{arg}/{projectName}{ext}";

/**
 * Whether a project draws the films of the movements, the files `<name>.film.end-to-end.ts`
 * (UXQ-5.4): the image projects of the light and of the dark theme, in one language, since a
 * movement is the same in both.
 */
function drawsFilms(kind: Kind, appearance: Appearance, language: Language): boolean {
  return kind === "image" && ["light", "dark"].includes(appearance) && language === "en";
}

/** The patterns of the test files a kind runs: its own folder, and its files in the others. */
function testFilesOf(kind: Kind, appearance: Appearance, language: Language): string[] {
  return [
    `${kind}/**/*.end-to-end.ts`,
    `*/**/*.${kind}.end-to-end.ts`,
    ...(drawsFilms(kind, appearance, language) ? ["*/**/*.film.end-to-end.ts"] : []),
  ];
}

/**
 * The project every other one depends on: it checks the icons the server of the test page copied
 * into `src/icons/svg/` before it served it, as the build does (technology 9.4).
 */
const iconsProject: Project = { name: "icons", testDir: "./page", testMatch: "icons.setup.ts" };

/**
 * Return every project of the matrix, in the order kind, browser, appearance, language, after
 * the project that copies the icons.
 */
export function matrixProjects(): Project[] {
  return [iconsProject, ...kindProjects()];
}

/** The projects of the kinds, in the order kind, browser, appearance, language. */
function kindProjects(): Project[] {
  return kinds.flatMap((kind) =>
    browsersOf(kind).flatMap((browser) =>
      appearances.flatMap((appearance) =>
        languages.map((language) => ({
          name: `${kind}-${browser}-${appearance}-${language}`,
          testDir: ".",
          testMatch: testFilesOf(kind, appearance, language),
          dependencies: [iconsProject.name ?? ""],
          snapshotPathTemplate: REFERENCES,
          use: {
            ...browserDevices[browser],
            ...appearanceOptions[appearance],
            locale: language,
            ...(kind === "image" ? IMAGE_USE : {}),
          },
        })),
      ),
    ),
  );
}

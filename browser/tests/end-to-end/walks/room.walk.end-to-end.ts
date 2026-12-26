// Every part chooses its form by its own room (UXQ-1.5, DSG-10.3, NAV-14.3, NAV-21.1): at the widths
// of a tablet, with the left bar contracted and expanded, in both languages and in the
// pseudo-language, whose texts are 40 % longer, each List with columns stays in its card, each row
// of Preferences and the top bar are read whole, and a dialog stands over the bars.
import type { Page } from "@playwright/test";

import { adoptStyle, expect, settled, test } from "../base_components/gallery";
import { brokenTopBar, outOfCard, pressedLabels, underTheBars } from "./room";
import { misplaced } from "./measures";

/** The widths, in CSS px, of a tablet held in either way, and those around the least of them. */
const WIDTHS = [640, 700, 800, 834, 900, 1024] as const;

/** The languages of the interface, and that of the long texts (TST-2.3). */
const LANGUAGES = ["en", "es", "pseudo"] as const;

/** A language of these tests. */
type Language = (typeof LANGUAGES)[number];

/** The width of the left bar a person chooses. */
const BARS = ["collapsed", "expanded"] as const;

/** A screen, or what a press opens on it, that holds a List with columns. */
interface Place {
  /** Its name in what a test finds. */
  readonly name: string;
  /** Its address. */
  readonly at: string;
  /** The company it reads. */
  readonly scene: string;
  /** What a person does to reach its list. */
  readonly reach?: (page: Page) => Promise<void>;
}

/** Chooses the act `act` in the menu of the row that holds `name`, in the list `list` of the screen. */
function choosing(name: string, act: string, list = 0): (page: Page) => Promise<void> {
  return async (page) => {
    const row = page.getByRole("table").nth(list).getByRole("row").filter({ hasText: name });
    await row.locator(".acts button").click();
    await page.locator(`[role='menu']:not([hidden]) [data-value='${act}']`).click();
    await expect(page.getByRole("dialog").getByRole("table")).toBeVisible();
  };
}

/** Every List with columns that exists. */
const LISTS: readonly Place[] = [
  { name: "Library", at: "/admin/library", scene: "admin-library" },
  { name: "People and personal folders", at: "/admin/people", scene: "admin-people" },
  { name: "Activity", at: "/admin/activity", scene: "admin-activity" },
  { name: "Every folder", at: "/admin/folders", scene: "admin-folders" },
  { name: "Health", at: "/admin/health", scene: "admin-health-trouble" },
  { name: "Your activity", at: "/activity", scene: "activity" },
  { name: "A folder", at: "/folders/f_sales", scene: "folders" },
  { name: "The top level", at: "/folders", scene: "folders" },
  { name: "Trash bin", at: "/trash", scene: "trash" },
  { name: "Search", at: "/?search=store", scene: "search" },
  {
    name: "A folder of Administration",
    at: "/admin/folders",
    scene: "admin-folders",
    reach: async (page) => {
      await page.getByRole("button", { name: "Sales", exact: true }).click();
      await expect(
        page.getByRole("table").getByText("Budget review", { exact: true }),
      ).toBeVisible();
    },
  },
];

/** The lists inside a dialog, which covers the bars. */
const LISTS_IN_DIALOGS: readonly Place[] = [
  {
    name: "Who can view",
    at: "/admin/folders",
    scene: "admin-folders",
    reach: choosing("North region", "access"),
  },
  {
    name: "Reassign",
    at: "/admin/people",
    scene: "admin-people",
    reach: choosing("Ana Ruiz", "reassign", 1),
  },
];

/** Opens `place` in `language`, in a window `width` wide. */
async function open(page: Page, place: Place, language: Language, width = 1024): Promise<void> {
  await page.setViewportSize({ width, height: 1200 });
  const query = new URLSearchParams({ at: place.at, scene: place.scene, language });
  await page.goto(`/walks/application.html?${query.toString()}`);
  await expect(page.getByRole("heading", { level: 1 }).first()).toBeVisible();
  await expect(page.locator("[aria-busy='true']")).toHaveCount(0);
  await page.evaluate(() => document.fonts.ready);
  await place.reach?.(page);
  await settled(page);
}

/** Gives the left bar the width `bar`, as a person does with the control at its end. */
async function giveBar(page: Page, bar: (typeof BARS)[number]): Promise<void> {
  const frame = page.locator(".frame");
  if ((await frame.getAttribute("data-width")) !== bar) {
    await page.locator("nav.bar .fold button").click();
    await expect(frame).toHaveAttribute("data-width", bar);
    await settled(page);
  }
}

/** Makes the window of `page` `width` wide, and waits until the screen is drawn for it. */
async function resize(page: Page, width: number, height = 1200): Promise<void> {
  await page.setViewportSize({ width, height });
  await expect.poll(() => page.evaluate(() => innerWidth)).toBe(width);
  await settled(page);
}

/** Does `look` at every width with both widths of the left bar, told where it is. */
async function everywhere(page: Page, look: (where: string) => Promise<void>): Promise<void> {
  for (const bar of BARS) {
    for (const width of WIDTHS) {
      await resize(page, width);
      await giveBar(page, bar);
      await look(`${String(width)} px, bar ${bar}`);
    }
  }
}

/** Expects that the menu of the last row of each list opens in the window, if its rows have one. */
async function menusOpen(page: Page): Promise<string[]> {
  const found: string[] = [];
  const lists = page.locator("[data-component='list-with-columns']");
  for (let index = 0; index < (await lists.count()); index += 1) {
    const button = lists.nth(index).locator(".acts [aria-haspopup='menu']").last();
    if ((await button.count()) === 0) {
      continue;
    }
    // Out of the window no person reaches it: that is told, and not waited for.
    const isReached = await button.click({ timeout: 3_000 }).then(
      () => true,
      () => false,
    );
    if (!isReached) {
      found.push(`the menu of list ${String(index)} is out of reach`);
      continue;
    }
    const menu = page.locator("[role='menu']:not([hidden])");
    await expect(menu).toBeVisible();
    await settled(page);
    const box = await menu.boundingBox();
    const width = page.viewportSize()?.width ?? 0;
    if (box === null || box.x < 0 || box.x + box.width > width) {
      found.push(`the menu of list ${String(index)} leaves the window`);
    }
    await page.keyboard.press("Escape");
    await expect(menu).toHaveCount(0);
  }
  return found;
}

for (const language of LANGUAGES) {
  for (const place of LISTS) {
    test(`uxq_1_5_dsg_10_3_a_list_stays_in_its_card: ${place.name}, ${language}`, async ({
      page,
    }) => {
      await open(page, place, language);
      const found: string[] = [];
      await everywhere(page, async (where) => {
        for (const each of [
          ...(await page.evaluate(outOfCard)),
          ...(await page.evaluate(misplaced)),
          ...(await menusOpen(page)),
        ]) {
          found.push(`${where}: ${each}`);
        }
      });
      expect(found.join("\n")).toBe("");
    });
  }
  for (const place of LISTS_IN_DIALOGS) {
    test(`uxq_1_5_dsg_10_3_a_list_stays_in_its_dialog: ${place.name}, ${language}`, async ({
      page,
    }) => {
      await open(page, place, language);
      const found: string[] = [];
      for (const width of WIDTHS) {
        await resize(page, width);
        (await page.evaluate(outOfCard)).forEach((each) => found.push(`${String(width)}: ${each}`));
      }
      expect(found.join("\n")).toBe("");
    });
  }

  test(`nav_14_3_a_label_of_preferences_takes_two_lines_at_most: ${language}`, async ({ page }) => {
    await open(page, { name: "Preferences", at: "/preferences", scene: "home" }, language);
    const found: string[] = [];
    await everywhere(page, async (where) => {
      for (const each of [
        ...(await page.evaluate(pressedLabels)),
        ...(await page.evaluate(misplaced)),
      ]) {
        found.push(`${where}: ${each}`);
      }
    });
    expect(found.join("\n")).toBe("");
  });

  test(`nav_21_1_the_top_bar_is_one_line_with_its_name_whole: ${language}`, async ({ page }) => {
    const found: string[] = [];
    for (const at of [
      "/preferences",
      "/admin/people",
      "/admin/library",
      "/admin/activity",
      "/trash",
      "/folders/f_north",
      "/activity",
    ]) {
      await open(page, { name: at, at, scene: "folders" }, language);
      await everywhere(page, async (where) => {
        (await page.evaluate(brokenTopBar)).forEach((each) =>
          found.push(`${at}: ${where}: ${each}`),
        );
      });
    }
    expect(found.join("\n")).toBe("");
  });
}

test("uxq_1_5_nav_1_5_a_dialog_drawn_from_the_top_bar_stands_over_the_bars", async ({
  page,
  t,
}) => {
  await page.goto("/?fixture=frame&shortcuts=1");
  await expect(page.getByRole("main")).toBeVisible();
  const found: string[] = [];
  for (const width of [390, ...WIDTHS, 1440]) {
    await resize(page, width);
    if (width >= 640) {
      await giveBar(page, "expanded");
    }
    await page.getByRole("button", { name: new RegExp(t("frame.menu.label"), "u") }).click();
    await page.getByRole("menuitem", { name: t("frame.menu.shortcuts") }).click();
    const dialog = page.getByRole("dialog", { name: t("frame.menu.shortcuts") });
    await expect(dialog.getByRole("listitem")).toHaveCount(2);
    await settled(page);
    (await page.evaluate(underTheBars)).forEach((each) => found.push(`${String(width)}: ${each}`));
    await page.keyboard.press("Escape");
    await expect(page.getByRole("dialog")).toHaveCount(0);
  }
  expect(found.join("\n")).toBe("");
});

test("uxq_1_5_a_dialog_of_a_screen_stands_over_the_bars", async ({ page }) => {
  await open(page, { name: "Reassign", at: "/admin/people", scene: "admin-people" }, "es", 800);
  await giveBar(page, "expanded");
  await choosing("Ana Ruiz", "reassign", 1)(page);
  const found: string[] = [];
  for (const width of [390, ...WIDTHS, 1440]) {
    await resize(page, width);
    (await page.evaluate(underTheBars)).forEach((each) => found.push(`${String(width)}: ${each}`));
  }
  expect(found.join("\n")).toBe("");
});

/** What `list` was while the page changed: its forms, one after another, and what else was seen. */
interface Seen {
  readonly forms: string[];
  readonly shifts: number;
  readonly tasks: number[];
}

/** Watches the first list of `page` while `act` is done, and until nothing moves. */
async function watched(page: Page, act: () => Promise<void>): Promise<Seen> {
  await page.evaluate(() => {
    const seen = { forms: [] as string[], shifts: 0, tasks: [] as number[] };
    Object.assign(globalThis, { seen });
    const list = document.querySelector("[data-component='list-with-columns']");
    const look = (): void => {
      const form = list?.hasAttribute("data-alone") === true ? "alone" : "columns";
      if (seen.forms.at(-1) !== form) {
        seen.forms.push(form);
      }
      requestAnimationFrame(look);
    };
    look();
    new PerformanceObserver((entries) => {
      for (const entry of entries.getEntries() as (PerformanceEntry & {
        readonly value: number;
        readonly hadRecentInput: boolean;
      })[]) {
        seen.shifts += entry.hadRecentInput ? 0 : entry.value;
      }
    }).observe({ type: "layout-shift" });
    new PerformanceObserver((entries) => {
      seen.tasks.push(...entries.getEntries().map(({ duration }) => duration));
    }).observe({ type: "longtask" });
  });
  await act();
  await settled(page);
  await page.waitForTimeout(600);
  return page.evaluate(() => (globalThis as unknown as { seen: Seen }).seen);
}

for (const scrollBar of ["over the page", "in the page"] as const) {
  test(`dsg_10_3_uxq_5_1_a_list_changes_its_form_once: scroll bar ${scrollBar}`, async ({
    page,
    browserName,
  }) => {
    await open(page, { name: "People", at: "/admin/people", scene: "admin-people" }, "en", 800);
    if (scrollBar === "in the page") {
      await adoptStyle(page, "html::-webkit-scrollbar, .room::-webkit-scrollbar { width: 15px; }");
      const bar = await page.evaluate(() => innerWidth - document.documentElement.clientWidth);
      expect(bar).toBeGreaterThanOrEqual(0);
    }
    const menu = page.getByRole("button", { name: "Actions for Ana Ruiz" }).first();
    for (const [bar, forms] of [
      ["expanded", ["columns", "alone"]],
      ["collapsed", ["alone", "columns"]],
    ] as const) {
      const seen = await watched(page, () => giveBar(page, bar));
      expect(seen.forms).toEqual(forms);
      if (browserName === "chromium") {
        expect([seen.shifts, seen.tasks]).toEqual([0, []]);
      }
    }
    // The tablet is turned while a control of a row has the focus.
    await menu.focus();
    for (const width of [640, 1024, 640]) {
      const seen = await watched(page, () => resize(page, width));
      expect(seen.forms).toHaveLength(2);
      await expect(menu).toBeFocused();
    }
    // In a window where only the columns make the page scroll, the bar they bring takes no room from
    // them that would bring the other form back.
    await resize(page, 740, 300);
    await expect(page.locator("[data-alone]").first()).toBeVisible();
    const height = 10 + (await page.evaluate(() => document.documentElement.scrollHeight));
    const scrolled = new Set<boolean>();
    // The columns come at 768 px, and at 784 px where the bar takes room, as in WebKit.
    for (let width = 740; width <= 800; width += 4) {
      const seen = await watched(page, () => resize(page, width, height));
      expect(seen.forms.length).toBeLessThanOrEqual(2);
      scrolled.add(await page.evaluate(() => document.documentElement.scrollHeight > innerHeight));
    }
    expect(scrolled.size).toBe(2);
  });
}

test("dsg_5_8_the_focus_stays_in_its_row_when_its_control_leaves_with_the_form", async ({
  page,
}) => {
  await open(page, { name: "Trash bin", at: "/trash", scene: "trash" }, "en", 1024);
  const recover = page.getByRole("table").last().getByRole("button", { name: "Recover" }).first();
  await recover.focus();
  await resize(page, 640);
  await expect(recover).toBeFocused();
  await resize(page, 1024);
  await expect(recover).toBeFocused();
});

test("nav_21_1_the_path_is_whole_with_room_and_its_parent_alone_without", async ({ page }) => {
  await open(page, { name: "People", at: "/admin/people", scene: "admin-people" }, "en", 1440);
  const path = page.locator("header [data-component='breadcrumb'] li");
  await expect(path).toHaveText([/Administration/u, /People/u]);
  await resize(page, 800);
  await giveBar(page, "expanded");
  await expect(path).toHaveText([/Administration/u, /People/u]);
  await resize(page, 640);
  await expect(path).toHaveText([/Administration/u]);
  await resize(page, 800);
  await expect(path).toHaveText([/Administration/u, /People/u]);
});

test("nav_15_9_at_800_px_with_the_bar_open_a_name_is_read_whole", async ({ page }) => {
  await open(page, { name: "Library", at: "/admin/library", scene: "admin-library" }, "es", 800);
  await giveBar(page, "expanded");
  const name = page.getByRole("cell").getByText("Budget review", { exact: true });
  const [needed, given] = await name.evaluate((each) => [each.scrollWidth, each.clientWidth]);
  expect(needed).toBeLessThanOrEqual(given ?? 0);
});

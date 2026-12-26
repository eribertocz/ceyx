// The Sign-in screen in a real browser (TST-2.5 kind 10, NAV-13): the logo scaled into its box
// (navigation-sign-in test case 2), the notices and the countdown (test case 3), the busy button
// (test case 4, DSG-10.5), the language switch (test case 5, NAV-6.5), the two halves with the
// place of the form and of the switch (NAV-21.14, NAV-13.3) and the keyboard (test case 7); and
// the choice of a company, its surface and its light (REL-6.1, delivery test cases 30, 30a, 30b).
import type { Locator, Page } from "@playwright/test";

import { adoptStyle, settled } from "../../base_components/gallery";
import { changedBy, hold, holdFromTheStart, prepareFilm } from "../../movement/film";
import { answerLogo, formOf, expect, openSignIn, test } from "./signin";

const LOGO = `/brand/${"e".repeat(64)}`;

for (const [width, height, shown] of [
  [2000, 680, [212, 72]],
  [100, 400, [18, 72]],
] as const) {
  test(`nav_13_2_a_logo_of_${width}_by_${height}_is_scaled_to_${shown[0]}_by_${shown[1]}`, async ({
    page,
  }) => {
    await answerLogo(page, LOGO, width, height);
    await openSignIn(page, { name: "Sales", logo: LOGO });
    const logo = page.locator('[data-part="logo"]');
    await expect(logo).toBeVisible();
    const box = await logo.boundingBox();
    expect([Math.round(box?.width ?? 0), Math.round(box?.height ?? 0)]).toEqual(shown);
  });
}

for (const [width, formWidth] of [
  [1440, 400],
  [834, 400],
  [390, 358],
] as const) {
  test(`nav_21_14_at_${width}_px_the_form_is_${formWidth}_wide_in_the_middle_of_its_side`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 900 });
    await openSignIn(page);
    const form = await formOf(page).boundingBox();
    const hero = await page.locator('[data-part="hero"]').boundingBox();
    expect(Math.round(form?.width ?? 0)).toBe(formWidth);
    const start = width >= 1024 ? (hero?.width ?? 0) : 0;
    expect(Math.round(hero?.width ?? 0)).toBe(width >= 1024 ? width / 2 : width);
    const middle = (form?.x ?? 0) + (form?.width ?? 0) / 2;
    expect(Math.round(middle)).toBe(Math.round((start + width) / 2));
  });
}

test("nav_13_5_nav_21_14_the_test_case_14_from_1024_px_the_hero_has_a_drawing_except_in_high_contrast", async ({
  page,
  t,
}, testInfo) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await openSignIn(page);
  await expect(page.getByRole("heading", { level: 2 })).toHaveText(t("signin.panel"));
  const drawing = page.locator('[data-part="drawing"]');
  await expect(drawing).toHaveAttribute("aria-hidden", "true");
  const plain = /high-contrast|forced-colors/u.test(testInfo.project.name);
  await (plain ? expect(drawing).toBeHidden() : expect(drawing).toBeVisible());
  await page.setViewportSize({ width: 834, height: 900 });
  await expect(page.getByRole("heading", { level: 2 })).toHaveCount(0);
  await expect(drawing).toHaveCount(0);
});

for (const [width, gap] of [
  [1440, 24],
  [390, 12],
] as const) {
  test(`nav_13_3_at_${width}_px_the_switch_is_${gap}_px_from_the_top_and_the_end_of_its_side`, async ({
    page,
    t,
  }) => {
    await page.setViewportSize({ width, height: 900 });
    await openSignIn(page);
    const hero = await page.locator('[data-part="hero"]').boundingBox();
    const top = width >= 1024 ? 0 : (hero?.height ?? 0);
    const box = await page
      .getByRole("radiogroup", { name: t("signin.language") })
      .locator(".ceyx-segments")
      .boundingBox();
    expect(Math.round((box?.y ?? 0) - top)).toBe(gap);
    expect(Math.round(width - (box?.x ?? 0) - (box?.width ?? 0))).toBe(gap);
  });
}

test("nav_13_2_could_not_sign_in_is_in_the_form_with_retry", async ({ page, t }) => {
  await openSignIn(page, { code: "CYX_SIGN_FAILED", request: "r1" });
  const form = formOf(page);
  await expect(form).toContainText(t("error.sign_failed.title"));
  await expect(form.getByText("r1", { exact: true }).first()).toBeVisible();
  await expect(form.getByRole("button")).toHaveCount(2);
  await expect(form.getByRole("button").first()).toHaveAccessibleName(
    t("common.copy", { name: "r1" }),
  );
  await expect(form.getByRole("button").last()).toHaveText(t("common.retry"));
});

test("nav_13_2_too_many_attempts_counts_3_2_1_then_enables_the_button", async ({ page, t }) => {
  await page.clock.install();
  await openSignIn(page, { code: "CYX_SIGN_TOO_MANY_ATTEMPTS", request: "r1", retry: "3" });
  const button = page.getByRole("button", { name: t("signin.button") });
  const wait = page.locator('[data-part="wait"]');
  await expect(button).toBeDisabled();
  for (const seconds of [3, 2, 1]) {
    await expect(wait).toHaveText(
      t("signin.wait", { seconds: { count: seconds, shown: `${seconds}` } }),
    );
    await page.clock.runFor(1000);
  }
  await expect(wait).toHaveCount(0);
  await expect(button).toBeEnabled();
});

test("nav_13_2_no_role_has_no_button_and_no_help_line", async ({ page, t }) => {
  await openSignIn(page, { code: "CYX_SIGN_NO_ROLE", request: "r1" });
  await expect(formOf(page)).toContainText(t("error.sign_no_role.title"));
  await expect(page.getByRole("button")).toHaveCount(0);
  await expect(page.getByText(t("signin.help"))).toHaveCount(0);
});

test("nav_13_2_pressed_twice_one_navigation_busy_from_the_first_press", async ({ page, t }) => {
  await openSignIn(page);
  const button = page.getByRole("button", { name: t("signin.button") });
  await button.click();
  await button.click();
  await expect(page.getByTestId("left")).toHaveText("/signin?place=%2F");
  await expect(button).toHaveAttribute("aria-busy", "true");
  await expect(button.locator('[data-icon="loader-circle"]')).toBeVisible();
});

test("nav_13_3_a_choice_of_language_redraws_at_once_and_a_reload_forgets_it", async ({
  page,
  t,
}) => {
  await openSignIn(page);
  const other = t("signin.button") === "Sign in" ? "Español" : "English";
  const otherButton = other === "Español" ? "Iniciar sesión" : "Sign in";
  await page.getByRole("radiogroup").getByText(other).click();
  await expect(page.getByRole("button", { name: otherButton })).toBeVisible();
  await expect(page.locator("html")).toHaveAttribute("lang", other === "Español" ? "es" : "en");
  expect(await page.evaluate(() => localStorage.length + sessionStorage.length)).toBe(0);
  await page.reload();
  await expect(page.getByRole("button", { name: t("signin.button") })).toBeVisible();
});

test("nav_13_6_tab_reaches_the_switch_then_the_button_each_with_its_focus", async ({ page, t }) => {
  await openSignIn(page);
  await page.keyboard.press("Tab");
  const radio = page.getByRole("radio", { checked: true });
  await expect(radio).toBeFocused();
  await page.keyboard.press("Tab");
  const button = page.getByRole("button", { name: t("signin.button") });
  await expect(button).toBeFocused();
  const outline = await button.evaluate((element) => getComputedStyle(element).outlineStyle);
  expect(outline).not.toBe("none");
});

for (const issuers of ["2", "8"]) {
  test(`rel_6_1_test_case_30_the_keyboard_reaches_the_rows_of_${issuers}_issuers_in_order`, async ({
    page,
  }) => {
    await page.setViewportSize({ width: 390, height: 900 });
    await openSignIn(page, { name: "Sales", issuers });
    const buttons = page.getByRole("main").getByRole("button");
    await expect(buttons).toHaveCount(Number(issuers));
    await page.getByRole("radio", { checked: true }).focus();
    for (const button of await buttons.all()) {
      await page.keyboard.press("Tab");
      await expect(button).toBeFocused();
      await expect(button).toBeInViewport({ ratio: 1 });
    }
  });
}

/** The places in the window of `parts`, in whole px. */
async function placesOf(parts: Locator): Promise<number[][]> {
  return parts.evaluateAll((elements) =>
    elements.map((element) => {
      const { x, y, width, height } = element.getBoundingClientRect();
      return [x, y, width, height].map(Math.round);
    }),
  );
}

test("rel_6_1_test_case_30a_a_row_pressed_waits_the_others_are_disabled_and_nothing_jumps", async ({
  page,
  t,
}) => {
  await openSignIn(page, { name: "Sales", issuers: "8" });
  const rows = page.getByRole("main").getByRole("button");
  await rows.nth(1).hover();
  await settled(page);
  const parts = page.locator(".ceyx-choices, .ceyx-choices :is(.choice, .square, .name, .end)");
  const before = await placesOf(parts);
  await rows.nth(1).click();
  await expect(page.getByTestId("left")).toHaveText("/signin?place=%2F&issuer=company_2");
  await expect(rows.nth(1)).toHaveAttribute("aria-busy", "true");
  await expect(rows.nth(1)).toHaveAccessibleName(t("signin.with", { name: "Patagonia Logistics" }));
  await expect(page.locator(".ceyx-choices button:disabled")).toHaveCount(7);
  await expect(page.locator(".item[data-lit]")).toHaveCount(1);
  await page.mouse.move(0, 0);
  await expect(rows.nth(1).locator('[data-icon="loader-circle"]')).toBeVisible();
  await settled(page);
  expect(await placesOf(parts)).toEqual(before);
});

test("rel_6_1_test_case_30a_a_row_pressed_while_the_rows_still_come_goes_at_once", async ({
  page,
}) => {
  await prepareFilm(page);
  await holdFromTheStart(page);
  await openSignIn(page, { name: "Sales", issuers: "8" });
  const last = page.getByRole("main").getByRole("button").last();
  const item = page.getByRole("listitem").last();
  await expect(item).toHaveCSS("opacity", "0");
  const box = await last.boundingBox();
  await page.mouse.click((box?.x ?? 0) + 100, (box?.y ?? 0) + 20);
  await expect(page.getByTestId("left")).toHaveText("/signin?place=%2F&issuer=company_8");
  await expect(item).toHaveCSS("opacity", "0");
});

test.describe("reduced motion (REL-6.1, DSG-7.3)", () => {
  test.use({ contextOptions: { reducedMotion: "reduce" } });

  test("rel_6_1_test_case_30a_every_row_is_there_from_the_first_frame", async ({ page }) => {
    await prepareFilm(page);
    await holdFromTheStart(page);
    await openSignIn(page, { name: "Sales", issuers: "8" });
    const rows = page.getByRole("listitem");
    await expect(rows).toHaveCount(8);
    for (const row of await rows.all()) {
      await expect(row).toHaveCSS("opacity", "1");
    }
  });
});

test("rel_6_1_one_surface_goes_from_row_to_row_and_leaves_with_the_pointer", async ({ page }) => {
  await openSignIn(page, { name: "Sales", issuers: "8" });
  const rows = page.getByRole("main").getByRole("button");
  const mark = page.locator(".ceyx-choices .mark");
  for (const index of [0, 7, 3]) {
    await rows.nth(index).hover();
    await settled(page);
    await expect(mark).toHaveCount(1);
    await expect(mark).toHaveCSS("opacity", "1");
    expect(await placesOf(mark)).toEqual(await placesOf(rows.nth(index)));
  }
  await page.mouse.move(0, 0);
  await expect(mark).toHaveCSS("opacity", "0");
});

test("rel_6_1_each_row_is_68_px_high_and_a_name_on_two_lines_is_centered_with_its_square", async ({
  page,
}) => {
  await page.setViewportSize({ width: 320, height: 900 });
  await openSignIn(page, { name: "Sales", issuers: "8" });
  await settled(page);
  const middles = async (part: string): Promise<number[]> =>
    page.locator(`.ceyx-choices ${part}`).evaluateAll((elements) =>
      elements.map((element) => {
        const { top, height } = element.getBoundingClientRect();
        return Math.round(top + height / 2);
      }),
    );
  expect(await middles(".name")).toEqual(await middles(".square"));
  const heights = (await placesOf(page.locator(".choice"))).map(([, , , height]) => height ?? 0);
  expect(Math.min(...heights)).toBe(68);
  expect(heights.at(-1)).toBeGreaterThan(68);
});

/** The middle of `part` in the window, from its top. */
async function middleOf(part: Locator): Promise<number> {
  const box = await part.boundingBox();
  return (box?.y ?? 0) + (box?.height ?? 0) / 2;
}

/** How much of the page there is to scroll, both ways. */
async function sizeOf(page: Page): Promise<number[]> {
  return page.evaluate(() => {
    const { scrollWidth, scrollHeight } = document.documentElement;
    return [scrollWidth, scrollHeight];
  });
}

/** The least contrast of the text of `part` with what is drawn behind it. */
async function contrastOf(page: Page, part: Locator): Promise<number> {
  const color = await part.evaluate((element) => getComputedStyle(element).color);
  const box = await part.boundingBox();
  const remove = await adoptStyle(page, "h1, h2, p { color: transparent !important; }");
  const picture = await page.screenshot({
    clip: box ?? { x: 0, y: 0, width: 1, height: 1 },
    animations: "disabled",
  });
  await remove();
  // The policy of the page refuses a picture written into it, so an empty page reads this one.
  const reader = await page.context().newPage();
  const least = await reader.evaluate(
    async ({ encoded, text }) => {
      const image = new Image();
      image.src = `data:image/png;base64,${encoded}`;
      await image.decode();
      const canvas = document.createElement("canvas");
      canvas.width = image.width;
      canvas.height = image.height + 1;
      const context = canvas.getContext("2d");
      if (context === null) {
        return 0;
      }
      context.drawImage(image, 0, 0);
      context.fillStyle = text;
      context.fillRect(0, image.height, 1, 1);
      const lightness = (pixels: Uint8ClampedArray, at: number): number =>
        [0.2126, 0.7152, 0.0722].reduce((sum, weight, index) => {
          const part = (pixels[at + index] ?? 0) / 255;
          return sum + weight * (part <= 0.04045 ? part / 12.92 : ((part + 0.055) / 1.055) ** 2.4);
        }, 0);
      const own = lightness(context.getImageData(0, image.height, 1, 1).data, 0);
      const { data } = context.getImageData(0, 0, image.width, image.height);
      let least = 21;
      for (let at = 0; at < data.length; at += 4) {
        const behind = lightness(data, at);
        const [low, high] = [Math.min(own, behind), Math.max(own, behind)];
        least = Math.min(least, (high + 0.05) / (low + 0.05));
      }
      return least;
    },
    { encoded: picture.toString("base64"), text: color },
  );
  await reader.close();
  return least;
}

for (const width of [390, 1440]) {
  test(`rel_6_1_test_case_30b_the_light_stands_at_the_first_and_the_last_row_at_${width}_px`, async ({
    page,
    t,
  }, testInfo) => {
    await page.setViewportSize({ width, height: 900 });
    await openSignIn(page, { name: "Sales", issuers: "8" });
    await settled(page);
    const size = await sizeOf(page);
    const lights = page.locator(".ceyx-light");
    await expect(lights).toHaveCount(width === 1440 ? 2 : 1);
    const isPlain = /high-contrast|forced-colors/u.test(testInfo.project.name);
    const rows = page.getByRole("main").getByRole("button");
    for (const row of [rows.first(), rows.last()]) {
      await row.hover();
      await settled(page);
      expect(await sizeOf(page)).toEqual(size);
      for (const light of await lights.all()) {
        if (isPlain) {
          await expect(light).toBeHidden();
        } else {
          await expect(light).not.toHaveCSS("opacity", "0");
          expect(Math.abs((await middleOf(light)) - (await middleOf(row)))).toBeLessThan(1);
        }
      }
      const texts = [
        page.getByRole("heading", { level: 1 }),
        page.getByText("Sales", { exact: true }),
        page.getByText(t("signin.help")),
        page.getByText(t("frame.product_name"), { exact: true }),
        ...(width === 1440 ? [page.getByRole("heading", { level: 2 })] : []),
      ];
      for (const text of testInfo.project.name.includes("forced-colors") ? [] : texts) {
        await text.scrollIntoViewIfNeeded();
        expect(await contrastOf(page, text)).toBeGreaterThanOrEqual(4.5);
      }
    }
    await page.mouse.move(0, 0);
    await settled(page);
    await expect(page.locator(".ceyx-light[data-lit]")).toHaveCount(0);
  });
}

/**
 * The appearance that draws the lights, given when the browser opens: Firefox keeps the forced
 * colors it opened with.
 */
const WITH_LIGHTS = {
  colorScheme: "light",
  contrast: "no-preference",
  forcedColors: "none",
} as const;

test.describe("the lights on their way (REL-6.1)", () => {
  test.use(WITH_LIGHTS);

  test("rel_6_1_test_case_30b_a_row_pointed_at_on_the_way_turns_the_lights_from_where_they_are", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await openSignIn(page, { name: "Sales", issuers: "8" });
    await page.getByRole("main").getByRole("button").first().hover();
    await settled(page);
    // With no frame in between: the clock of the page stands, and only the test moves it.
    const [first, onTheWay, turned] = await page.evaluate(async () => {
      const rows = [...document.querySelectorAll(".ceyx-choices .item")];
      const tops = (): number[] =>
        // The light behind the card, the one of the hero, and the surface.
        [
          document.querySelector(".ceyx-light[data-place='card']"),
          document.querySelector(".ceyx-light[data-place='hero']"),
          document.querySelector(".ceyx-choices .mark"),
        ].map((part) => part?.getBoundingClientRect().top ?? 0);
      const pointAt = async (index: number): Promise<void> => {
        rows[index]?.dispatchEvent(
          new PointerEvent("pointerenter", { clientX: 1, clientY: index }),
        );
        while (rows[index]?.hasAttribute("data-lit") === false) {
          await Promise.resolve();
        }
      };
      const start = tops();
      await pointAt(7);
      for (const movement of document.getAnimations()) {
        movement.pause();
        movement.currentTime = 100;
      }
      const middle = tops();
      await pointAt(3);
      return [start, middle, tops()];
    });
    for (const [index, top] of (turned ?? []).entries()) {
      expect(onTheWay?.[index]).toBeGreaterThan((first?.[index] ?? 0) + 20);
      expect(Math.abs(top - (onTheWay?.[index] ?? 0))).toBeLessThanOrEqual(1);
    }
  });
});

test.describe("reduced motion (REL-6.1, DSG-7.3)", () => {
  test.use({ ...WITH_LIGHTS, contextOptions: { reducedMotion: "reduce" } });

  test("rel_6_1_test_case_30b_the_lights_are_at_their_place_and_only_fade", async ({ page }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await prepareFilm(page);
    await openSignIn(page, { name: "Sales", issuers: "8" });
    const rows = page.getByRole("main").getByRole("button");
    await hold(page);
    await rows.first().hover();
    await expect.poll(() => changedBy(page)).toEqual(["opacity"]);
    await rows.last().hover();
    await expect(page.locator(".item[data-lit]")).toHaveCount(1);
    for (const light of await page.locator(".ceyx-light").all()) {
      expect(Math.abs((await middleOf(light)) - (await middleOf(rows.last())))).toBeLessThan(1);
    }
    expect(await changedBy(page)).toEqual(["opacity"]);
  });
});

// The walker itself (UXQ-1.1, excellence test cases 1, 2, 3 and 7): on a page made to miss a rule it
// fails and names the part, and on the same page mended it finds nothing.
import type { Page } from "@playwright/test";

import { misplaced, primaryButtons, unknownValues } from "./measures";
import { record, type Recorded } from "./recorder";
import { expect, test } from "./walker";

/** Opens an empty page of the test server with `body`, recorded as a walk is. */
async function open(page: Page, body: string): Promise<void> {
  await page.route("**/walked", (route) =>
    route.fulfill({ contentType: "text/html", body: `<!doctype html><body>${body}</body>` }),
  );
  await page.goto("/walked");
}

/** What the recorder of `page` found, two drawings later. */
function recorded(page: Page): Promise<Recorded> {
  return page.evaluate(async () => {
    for (let drawing = 0; drawing < 2; drawing += 1) {
      await new Promise((resolve) => requestAnimationFrame(resolve));
    }
    return (globalThis as typeof globalThis & { recorded: Recorded }).recorded;
  });
}

for (const [name, isKept] of [
  ["without_its_place_kept", false],
  ["with_its_place_kept", true],
] as const) {
  test(`uxq_1_2_test_case_1_a_list_that_arrives_${name}`, async ({ page, browserName }) => {
    await page.addInitScript(record);
    const place = isKept ? "height: 120px" : "";
    await open(page, `<ul id="list" style="margin: 0; ${place}"></ul><p id="after">After it</p>`);
    await page.evaluate(async () => {
      await new Promise((resolve) => requestAnimationFrame(resolve));
      const list = document.getElementById("list");
      list?.append(...["one", "two", "three"].map((text) => new Text(text)));
      list?.insertAdjacentHTML("beforeend", "<li>four</li><li>five</li>");
    });
    // Only Chromium reports the layout shift (UXQ-1.2).
    const isSaid = !isKept && browserName === "chromium";
    const expected = isSaid ? [expect.stringContaining("After it")] : [];
    await expect.poll(async () => (await recorded(page)).jumps).toEqual(expected);
  });
}

for (const [property, from, to] of [
  ["height", "10px", "90px"],
  ["transform", "none", "translateY(80px)"],
] as const) {
  test(`uxq_1_4_test_case_2_a_page_that_animates_${property}`, async ({ page }) => {
    await page.addInitScript(record);
    await open(
      page,
      `<div id="moves" style="${property}: ${from}; transition: ${property} 50ms">Moves</div>`,
    );
    const ended = page.evaluate(
      ([name, value]) =>
        new Promise<void>((resolve) => {
          const moves = document.getElementById("moves");
          moves?.addEventListener("transitionend", () => resolve(), { once: true });
          getComputedStyle(moves ?? document.body).getPropertyValue(name);
          moves?.style.setProperty(name, value);
        }),
      [property, to] as const,
    );
    await ended;
    const { movements } = await recorded(page);
    expect(movements).toEqual(
      property === "height" ? [expect.stringMatching(/Moves.* moves height/u)] : [],
    );
  });
}

test("uxq_1_4_test_case_3_escape_in_the_middle_of_the_opening_of_a_dialog_closes_it_at_once", async ({
  walker,
  page,
  t,
}) => {
  await walker.open({ at: "/folders/f_sales", scene: "folders" });
  await walker.rest();
  const opener = page.getByRole("button", { name: t("folders.new_folder") });
  await opener.focus();
  // The movement is held at its middle, however fast the machine is.
  await page.evaluate(() => {
    const animate = Element.prototype.animate;
    Element.prototype.animate = function (...given) {
      const animation = animate.apply(this, given);
      if (this.matches("[role='dialog']")) {
        animation.pause();
        animation.currentTime = Number(animation.effect?.getComputedTiming().duration) / 2;
      }
      return animation;
    };
  });
  await page.keyboard.press("Enter");
  await expect(page.getByRole("dialog")).toBeVisible();
  await expect(page.getByRole("dialog").getByRole("textbox")).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await expect(opener).toBeFocused();
});

test("uxq_1_7_test_case_7_a_color_that_is_no_token_is_named_with_its_element", async ({ page }) => {
  await open(
    page,
    `<style>:root { --color-text: #111111; --font-size-text-font-size: 15px }</style>
     <p style="color: #111111; font-size: 15px">Right</p>
     <p data-component="wrong" style="color: #ab12cd; font-size: 15px">Wrong</p>`,
  );
  const found = await page.evaluate(unknownValues);
  expect(found).toEqual([expect.stringMatching(/^wrong <p .*> has color rgb\(171, 18, 205\)$/u)]);
});

test("uxq_1_7_a_corner_is_a_token_or_has_the_center_of_the_one_around_it", async ({ page }) => {
  await open(
    page,
    `<style>:root { --radius-panel: 12px; --space-8: 8px }</style>
     <section style="border-radius: 20px; padding: 7px">
       <div data-component="right" style="border-radius: 13px">Right</div>
       <div data-component="wrong" style="border-radius: 15px">Wrong</div>
     </section>`,
  );
  const found = (await page.evaluate(unknownValues)).filter((each) => each.includes("radius"));
  expect(found).toEqual([expect.stringMatching(/^wrong <div .*> has border-radius 15px$/u)]);
});

test("uxq_1_5_a_part_out_of_the_window_or_over_another_or_cut_is_named", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 600 });
  await open(
    page,
    `<button style="position: absolute; left: 20px; top: 20px">Under</button>
     <button style="position: absolute; left: 25px; top: 25px">Over</button>
     <button style="position: absolute; left: 380px; top: 200px">Outside</button>
     <p style="position: absolute; top: 300px; width: 40px; height: 12px; overflow: hidden">
       A long text that is cut</p>`,
  );
  const found = (await page.evaluate(misplaced)).join("\n");
  expect(found).toMatch(/"Under"> is over|"Under" is over/u);
  expect(found).toContain('"Outside" leaves the window');
  expect(found).toMatch(/"A long text that is cut" is cut/u);
});

test("uxq_1_8_a_second_primary_button_is_counted_on_the_screen_or_in_the_open_dialog", async ({
  page,
}) => {
  const primary = '<button data-emphasis="primary">Do it</button>';
  await open(page, `${primary}<p>One</p>`);
  expect(await page.evaluate(primaryButtons)).toBe(1);
  await open(page, `${primary}${primary}`);
  expect(await page.evaluate(primaryButtons)).toBe(2);
  await open(page, `${primary}${primary}<div role="dialog">${primary}</div>`);
  expect(await page.evaluate(primaryButtons)).toBe(1);
});

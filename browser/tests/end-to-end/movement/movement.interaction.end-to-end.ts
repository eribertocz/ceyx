// What a movement does besides how it looks (excellence test cases 15 and 18): under reduced
// motion only opacity changes and nothing takes another place or size (DSG-7.3); a movement turned
// back in the middle goes back from where it is, with no jump, and delays no act (UXQ-5.2).
import { openScene } from "../administration/screens";
import { expect, settled, test } from "../base_components/gallery";
import { OPEN_DURATION, REST_DELAY } from "../../../src/base_components/timing";
import { changedBy, hold, prepareFilm, release } from "./film";
import { MOVEMENTS, openMovement } from "./movements";

test.describe("reduced motion (UXQ-5.4, DSG-7.3)", () => {
  test.use({ contextOptions: { reducedMotion: "reduce" } });

  for (const movement of MOVEMENTS) {
    test(`uxq_5_4_the_test_case_18_with_reduced_motion_${movement.name}_changes_opacity_alone`, async ({
      page,
      t,
    }) => {
      await prepareFilm(page);
      await openMovement(page, t, movement);
      await hold(page);
      await movement.start(page, t);
      if (movement.isStillWhenReduced === true) {
        await page.waitForTimeout(REST_DELAY + OPEN_DURATION);
        const changed = await changedBy(page);
        expect(changed.filter((each) => each !== "opacity")).toEqual([]);
      } else {
        await expect.poll(() => changedBy(page)).toEqual(["opacity"]);
      }
      await release(page);
    });
  }
});

test("uxq_5_2_the_test_case_15_a_menu_closed_at_half_its_opening_goes_back_from_there", async ({
  page,
  browserName,
  t,
}) => {
  await openScene(page, "folders", 1024);
  const button = page.getByRole("button", { name: t("item.menu", { name: "Budget review" }) });
  const menu = page.getByRole("menu").first();
  await button.waitFor();
  /** The opacity of the menu. */
  const opacity = async (): Promise<number> =>
    page.evaluate(() => {
      const layer = document.querySelector("[role='menu']:not([hidden])");
      return Number(layer === null ? "0" : getComputedStyle(layer).opacity);
    });
  await button.click();
  await expect(menu).toBeVisible();
  await settled(page);
  expect(await opacity()).toBe(1);
  // Closed, then opened again half way: what it shows never jumps.
  const seen = await page.evaluate(async () => {
    const layer = document.querySelector<HTMLElement>("[role='menu']:not([hidden])");
    if (layer === null) {
      return [];
    }
    const values: number[] = [];
    const read = (): void => {
      values.push(Number(getComputedStyle(layer).opacity));
    };
    const frames = async (count: number): Promise<void> => {
      for (let frame = 0; frame < count; frame += 1) {
        await new Promise((next) => requestAnimationFrame(next));
        read();
      }
    };
    layer.hidden = true;
    read();
    const movements = layer.getAnimations();
    if (movements.length === 0) {
      return [];
    }
    for (const movement of movements) {
      movement.pause();
      movement.currentTime = Number(movement.effect?.getComputedTiming().endTime ?? 0) / 2;
    }
    const half = Number(getComputedStyle(layer).opacity);
    layer.hidden = false;
    const back = Number(getComputedStyle(layer).opacity);
    await frames(2);
    return [half, back];
  });
  if (browserName === "firefox") {
    // It does not move what goes out of the page: the menu is closed at once, with no jump.
    expect(seen).toEqual([]);
    return;
  }
  expect(seen[0]).toBeGreaterThan(0);
  expect(seen[0]).toBeLessThan(1);
  expect(Math.abs((seen[0] ?? 0) - (seen[1] ?? 1))).toBeLessThan(0.05);
});

test("uxq_5_2_the_test_case_15_a_dialog_closed_at_25_percent_goes_back_from_there", async ({
  page,
  t,
}) => {
  await prepareFilm(page);
  await openScene(page, "folders", 1024);
  const button = page.getByRole("button", { name: t("item.menu", { name: "Budget review" }) });
  await button.click();
  await settled(page);
  await hold(page);
  await page.getByRole("menuitem", { name: t("item.rename"), exact: true }).click();
  await expect(page.getByRole("dialog").getByRole("textbox")).toBeFocused();
  const open = await page.evaluate(() => {
    const dialog = document.querySelector<HTMLElement>("[role='dialog']");
    for (const movement of dialog?.getAnimations() ?? []) {
      movement.currentTime = Number(movement.effect?.getComputedTiming().endTime ?? 0) / 4;
    }
    return dialog === null ? 0 : Number(getComputedStyle(dialog).opacity);
  });
  expect(open).toBeGreaterThan(0);
  expect(open).toBeLessThan(1);
  await page.keyboard.press("Escape");
  // It is closed at once, and what goes away is a picture of it.
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await expect(button).toBeFocused();
  const left = await page.evaluate(() =>
    Number(
      getComputedStyle(document.querySelector("[data-leaving] .ceyx-dialog") ?? document.body)
        .opacity,
    ),
  );
  expect(Math.abs(left - open)).toBeLessThan(0.02);
  await release(page);
  await expect(page.locator("[data-leaving]")).toHaveCount(0);
});

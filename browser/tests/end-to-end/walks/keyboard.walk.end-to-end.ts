// The keyboard of a phone (DSG-10.4): it is drawn over the page and only the visual viewport of the
// browser gets smaller, as these tests make it. Each dialog stands whole in what is left, with its
// title, its field and its Buttons in sight, and comes back; a field of a screen is not left under it.
import type { Page } from "@playwright/test";

import { DIALOGS, openDialog } from "../administration/dialogs";
import { expect, settled, test } from "../base_components/gallery";
import type { TextOf } from "../base_components/gallery";

/** A phone, or a tablet, and how high its keyboard is, in CSS px. */
interface Device {
  readonly name: string;
  readonly width: number;
  readonly height: number;
  readonly keyboard: number;
}

/** The devices: a dialog is a sheet on a phone, and in the middle on a tablet. */
const DEVICES: readonly Device[] = [
  { name: "a phone", width: 390, height: 844, keyboard: 336 },
  { name: "the smallest phone", width: 320, height: 568, keyboard: 253 },
  { name: "the smallest phone on its side", width: 568, height: 320, keyboard: 190 },
  { name: "a phone on its side", width: 844, height: 390, keyboard: 209 },
  { name: "a tablet", width: 800, height: 1280, keyboard: 420 },
];

/** Puts a keyboard `height` high over the page, which moved `offset` under the window. */
async function raise(page: Page, height: number, offset = 0): Promise<void> {
  await page.evaluate(
    ([high, moved]) => {
      const sight = globalThis.visualViewport;
      if (sight === null) {
        throw new Error("the browser has no visual viewport");
      }
      const left = innerHeight - high;
      Object.defineProperty(sight, "height", { configurable: true, get: () => left });
      Object.defineProperty(sight, "offsetTop", { configurable: true, get: () => moved });
      sight.dispatchEvent(new Event("resize"));
    },
    [height, offset] as const,
  );
}

/** What of the open dialog a person does not see between `top` and `bottom`. */
function unseen(page: Page, top: number, bottom: number): Promise<string[]> {
  return page.evaluate(
    ([start, end]) => {
      const dialog = document.querySelector("[role='dialog'], [role='alertdialog']");
      const field = document.activeElement?.closest(
        "input, [role='combobox'], [role='treeitem'], button",
      );
      const parts = {
        dialog,
        title: dialog?.querySelector("h2"),
        field,
        ...Object.fromEntries(
          [...(dialog?.querySelectorAll(".buttons button") ?? [])].map((button, index) => [
            `button ${String(index)}`,
            button,
          ]),
        ),
      };
      return Object.entries(parts).flatMap(([name, part]) => {
        const box = part?.getBoundingClientRect();
        if (box === undefined) {
          return [`no ${name}`];
        }
        const isInside = box.top >= start - 0.5 && box.bottom <= end + 0.5;
        const seen = document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2);
        const isOver =
          part?.contains(seen) === true ||
          name === "dialog" ||
          seen?.contains(part ?? null) === true;
        return isInside && isOver
          ? []
          : [`${name}: ${box.top.toFixed(0)} to ${box.bottom.toFixed(0)}, over: ${String(isOver)}`];
      });
    },
    [top, bottom] as const,
  );
}

/** Opens the dialog `name` of an item on `device`, with the focus in its first field if it has one. */
async function openOn(
  page: Page,
  t: TextOf,
  { width, height }: Device,
  name: (typeof DIALOGS)[number],
): Promise<void> {
  await page.setViewportSize({ width, height });
  // In the language of the project, whose texts `t` gives.
  await page.goto("about:blank");
  const language = (await page.evaluate(() => navigator.language)).slice(0, 2);
  await page.goto(
    `/walks/application.html?at=%2Ffolders%2Ff_sales&scene=folders&language=${language}`,
  );
  await openDialog(page, t, name);
  await settled(page);
  const field = page.getByRole("dialog").getByRole("textbox").first();
  if ((await field.count()) > 0) {
    await field.focus();
  }
}

for (const device of DEVICES) {
  for (const name of DIALOGS) {
    test(`dsg_10_4_a_dialog_stands_over_the_keyboard: ${name}, ${device.name}`, async ({
      page,
      t,
    }) => {
      await openOn(page, t, device, name);
      const dialog = page.getByRole("dialog");
      const before = await dialog.boundingBox();
      await raise(page, 0);
      expect(await dialog.boundingBox()).toEqual(before);
      const left = device.height - device.keyboard;
      await raise(page, device.keyboard);
      await settled(page);
      expect(await unseen(page, 0, left)).toEqual([]);
      // Safari also moves what is in sight, and the dialog goes with it.
      await raise(page, device.keyboard, 60);
      await settled(page);
      expect(await unseen(page, 60, left + 60)).toEqual([]);
      await raise(page, 0);
      await settled(page);
      expect(await dialog.boundingBox()).toEqual(before);
    });
  }
}

test("dsg_10_4_uxq_5_1_a_dialog_rises_without_a_jump_and_stays_when_the_phone_is_turned", async ({
  page,
  t,
}) => {
  const [phone, , , onItsSide] = DEVICES;
  if (phone === undefined || onItsSide === undefined) {
    throw new Error("no phone");
  }
  await openOn(page, t, phone, "new-folder");
  const tops = await page.evaluate(async () => {
    const dialog = document.querySelector("[role='dialog']");
    const sight = globalThis.visualViewport;
    const topNow = (): number => dialog?.getBoundingClientRect().top ?? 0;
    const seen = [topNow()];
    if (sight !== null) {
      Object.defineProperty(sight, "height", { configurable: true, get: () => innerHeight - 336 });
      sight.dispatchEvent(new Event("resize"));
    }
    seen.push(topNow());
    for (const movement of dialog?.getAnimations() ?? []) {
      movement.pause();
      for (const share of [0.25, 0.5, 0.75, 1]) {
        movement.currentTime = Number(movement.effect?.getTiming().duration) * share;
        seen.push(topNow());
      }
      movement.finish();
    }
    return seen;
  });
  expect(tops).toHaveLength(6);
  expect(tops[1]).toBeCloseTo(tops[0] ?? 0, 0);
  expect(tops.slice(1)).toEqual(tops.slice(1).toSorted((one, other) => other - one));
  expect(tops[5]).toBeLessThan((tops[0] ?? 0) - 300);
  await page.setViewportSize({ width: onItsSide.width, height: onItsSide.height });
  await raise(page, onItsSide.keyboard);
  await settled(page);
  expect(await unseen(page, 0, onItsSide.height - onItsSide.keyboard)).toEqual([]);
});

test("dsg_10_4_uxq_1_5_a_field_of_a_screen_is_not_left_under_the_keyboard", async ({ page }) => {
  for (const { width, height, keyboard } of DEVICES.slice(0, 4)) {
    await page.setViewportSize({ width, height });
    await page.goto("/walks/application.html?at=%2F&scene=home-empty&language=en");
    const field = page.getByRole("main").getByRole("searchbox");
    await field.focus();
    await raise(page, keyboard);
    const box = await field.boundingBox();
    expect((box?.y ?? Infinity) + (box?.height ?? 0)).toBeLessThanOrEqual(height - keyboard);
    expect(box?.y).toBeGreaterThanOrEqual(0);
    await raise(page, 0);
    expect(await page.evaluate(() => document.body.style.paddingBlockEnd)).toBe("");
  }
});

test("dsg_10_4_a_page_made_larger_with_two_fingers_moves_no_dialog", async ({ page, t }) => {
  const [phone] = DEVICES;
  if (phone === undefined) {
    throw new Error("no phone");
  }
  await openOn(page, t, phone, "new-folder");
  const before = await page.getByRole("dialog").boundingBox();
  await page.evaluate(() => {
    const sight = globalThis.visualViewport;
    if (sight !== null) {
      Object.defineProperty(sight, "height", { configurable: true, get: () => innerHeight / 2 });
      Object.defineProperty(sight, "scale", { configurable: true, get: () => 2 });
      sight.dispatchEvent(new Event("resize"));
    }
  });
  await settled(page);
  expect(await page.getByRole("dialog").boundingBox()).toEqual(before);
});

// The images of the base components of 0.3.0 in their states (TST-2.5 kind 9, FLU-6.5), at
// 1 440 px and at 390 px: one per part of the gallery, in each appearance and language, compared
// pixel for pixel with the approved image. What they show is the look of DSG-6.3, DSG-6.4,
// DSG-8.1, DSG-10.4 and DSG-10.7; the images are the ones the pull request shows for approval.
// A difference fails the test without stopping it, so that one run draws every part (TST-2.7).
import { expect, openFixture, test } from "./gallery";

/** The parts of the gallery of 0.3.0, each one image. */
const PARTS = [
  "checkboxes",
  "radio-group",
  "text-fields",
  "search-fields",
  "tree",
  "list-states",
  "cards",
  "load-more",
  "file-choosers",
  "segmented-narrow",
] as const;

/** How much of the long list is in its image, in CSS px. */
const LIST_HEIGHT = 480;

for (const width of [1440, 390]) {
  test(`dsg_10_3_dsg_10_7_the_components_of_0_3_0_look_as_approved_at_${String(width)}_px`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 900 });
    await openFixture(page, "gallery-0-3-0");
    await page.evaluate(async () => {
      await document.fonts.ready;
    });
    await page.getByTestId("list").evaluate((list) => {
      // Under the room of the top bar, where the header of a list stays.
      scrollBy(0, list.getBoundingClientRect().top - 100);
    });
    // The list has 100 000 rows: its image is of the first ones, as a person sees them.
    const clip = { x: 0, y: 92, width, height: LIST_HEIGHT };
    await expect.soft(page).toHaveScreenshot(`list-${String(width)}.png`, { clip });
    for (const part of PARTS) {
      await expect.soft(page.getByTestId(part)).toHaveScreenshot(`${part}-${String(width)}.png`);
    }
  });
}

// TST-2.5 kind 9: each reference image drawn in the pinned browser and compared as TST-2.1, no
// pixel different, in each project of `image` (the appearances and languages of TST-2.3). A
// reference image enters this list only once it is approved (FLU-6.5); none of 0.2.0 is yet, so
// the check passes empty (CIN-1.4).
import { expect, test } from "@playwright/test";

/** An approved reference image and the address of the page that draws it. */
interface ReferenceImage {
  /** The name of the reference image, the folder of its files under `references/`. */
  readonly name: string;
  /** The address of the page that draws it, relative to the test page. */
  readonly address: string;
}

const referenceImages: readonly ReferenceImage[] = [];

for (const reference of referenceImages) {
  test(`tst_2_5_image_${reference.name}`, async ({ page }) => {
    await page.goto(reference.address);
    await expect(page).toHaveScreenshot(`${reference.name}.png`);
  });
}

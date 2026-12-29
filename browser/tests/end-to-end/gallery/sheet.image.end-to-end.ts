// The images of the sheet of the KPI card (UXQ-3.1, UXQ-3.2, VIS-13.1): each part of it, and the scene
// of a dashboard on a phone and on a computer, in every appearance and language (TST-2.3), compared
// pixel for pixel with the image CI drew (TST-2.7).
import { WIDTHS, fitHeight } from "../administration/screens";
import { expect, test } from "../base_components/gallery";
import { SECTIONS, openSection } from "./sheet";

for (const section of SECTIONS) {
  test(`uxq_3_1_uxq_3_2_kpi_1_18_the_part_${section}_looks_as_approved`, async ({ page }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    const part = await openSection(page, section);
    await fitHeight(page, 1440);
    await expect(part).toHaveScreenshot(`${section.replaceAll("_", "-")}.png`);
  });
}

for (const width of WIDTHS) {
  test(`kpi_1_11_kpi_2_1_the_scene_at_${String(width)}_px_looks_as_approved`, async ({ page }) => {
    await page.setViewportSize({ width, height: 900 });
    const scene = await openSection(page, "scene");
    await fitHeight(page, width);
    await expect(scene).toHaveScreenshot(`scene-${String(width)}.png`);
  });
}

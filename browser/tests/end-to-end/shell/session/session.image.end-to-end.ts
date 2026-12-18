// The image of the session warning (TST-2.5 kind 9, FLU-6.5): the alert dialog of SGN-4.7, two
// minutes before an idle end, in each appearance and language, compared pixel for
// pixel with the approved image. The images are the ones the pull request shows for approval.
import { expect, languageOf, openWarning, test } from "./session";

test("sgn_4_7_the_session_warning_looks_as_approved", async ({ page, locale }) => {
  await page.setViewportSize({ width: 1024, height: 768 });
  await page.clock.install();
  await openWarning(page, languageOf(locale), 120, "idle");
  await page.evaluate(async () => {
    await document.fonts.ready;
  });
  await expect(page.getByRole("alertdialog")).toHaveScreenshot("warning.png");
});

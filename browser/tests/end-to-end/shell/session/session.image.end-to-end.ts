// The image of the session warning (TST-2.5 kind 9, FLU-6.5): the alert dialog of SGN-4.7, two
// minutes before an idle end, in each appearance and language, compared pixel for
// pixel with the approved image. The images are the ones the pull request shows for approval.
// The clock of the page stands still once the warning has taken the focus, so that the image does
// not depend on how long the run takes: the time left counts down each second.
import { expect, languageOf, openWarning, test } from "./session";

/** The moment the clock of the page stands at: that of the `session_ending` the server gives. */
const MOMENT = new Date("2026-12-14T09:55:00Z");

/** How long the clock runs once the warning is shown, for it to take the focus: under a second. */
const OPENING_MILLISECONDS = 100;

/** How long the clock runs between two looks for the warning. */
const STEP_MILLISECONDS = 10;

test("sgn_4_7_the_session_warning_looks_as_approved", async ({ page, locale }) => {
  await page.setViewportSize({ width: 1024, height: 768 });
  await page.clock.install({ time: MOMENT });
  await page.clock.pauseAt(MOMENT);
  const warning = page.getByRole("alertdialog");
  // The message comes when the runner gives it: the clock runs a little at a time until then.
  await openWarning(page, languageOf(locale), 120, "idle", async () => {
    await expect
      .poll(async () => {
        await page.clock.runFor(STEP_MILLISECONDS);
        return warning.isVisible();
      })
      .toBe(true);
  });
  // The page behind is seen round the corners of the warning: it is drawn whole first.
  await expect(page.locator("main .ceyx-hero")).toBeAttached();
  await expect(page.locator("main [aria-busy='true']")).toHaveCount(0);
  await expect(page.locator("main [data-state='empty']")).toBeAttached();
  await page.clock.runFor(OPENING_MILLISECONDS);
  await expect(warning.getByRole("button")).toBeFocused();
  await expect(warning).toHaveScreenshot("warning.png");
});

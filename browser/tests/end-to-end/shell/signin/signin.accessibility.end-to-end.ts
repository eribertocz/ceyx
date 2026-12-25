// The Sign-in screen with the automatic checker and its WCAG 2.2 AA rule set (TST-2.5 kind 11,
// NAV-13): at 390 and 1 440 px, without a notice and with each notice, with a logo; one `h1`,
// whose it is (NAV-21.14), and the reading order switch, form (NAV-13.6).
import AxeBuilder from "@axe-core/playwright";
import type { Page } from "@playwright/test";

import { settled } from "../../base_components/gallery";
import { answerLogo, expect, openSignIn, test, type SignInValues } from "./signin";

/** The rule set of WCAG 2.2 at level AA, as the tags of the automatic checker. */
const wcagLevelAa = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];

const LOGO = `/brand/${"d".repeat(64)}`;

/** What the automatic checker finds on the page. */
async function violations(page: Page) {
  await settled(page);
  const results = await new AxeBuilder({ page }).withTags(wcagLevelAa).analyze();
  return results.violations.map((violation) => ({
    rule: violation.id,
    elements: violation.nodes.map((node) => node.target.join(" ")),
  }));
}

const SCREENS: readonly (readonly [string, SignInValues])[] = [
  ["plain", {}],
  ["logo", { name: "Sales", logo: LOGO }],
  ["could_not_sign_in", { code: "CYX_SIGN_FAILED", request: "r1" }],
  ["too_many_attempts", { code: "CYX_SIGN_TOO_MANY_ATTEMPTS", request: "r1", retry: "30" }],
  ["no_role", { code: "CYX_SIGN_NO_ROLE", request: "r1" }],
];

for (const width of [390, 834, 1440]) {
  for (const issuers of ["2", "8"]) {
    test(`rel_6_1_with_${issuers}_issuers_at_${width}_px_passes_the_checker`, async ({
      page,
      t,
    }) => {
      await page.setViewportSize({ width, height: 900 });
      await openSignIn(page, { name: "Sales", issuers });
      await expect(page.getByText(t("signin.choose"))).toBeVisible();
      expect(await violations(page)).toEqual([]);
    });
  }
}

for (const width of [1440, 390]) {
  for (const [name, values] of SCREENS) {
    test(`nav_13_1_${name}_at_${width}_px_passes_the_checker`, async ({ page, t }) => {
      await page.setViewportSize({ width, height: 900 });
      await answerLogo(page, LOGO, 400, 100);
      await openSignIn(page, values);
      await expect(page.getByRole("heading", { level: 1 })).toHaveText(
        values.name ?? t("frame.product_name"),
      );
      expect(await violations(page)).toEqual([]);
    });
  }
}

test("nav_13_6_the_switch_comes_before_the_form_in_reading_order", async ({ page, t }) => {
  await openSignIn(page);
  await expect(page.locator("body")).toMatchAriaSnapshot(`
    - banner:
      - radiogroup "${t("signin.language")}"
    - main:
      - heading "${t("frame.product_name")}" [level=1]
  `);
});

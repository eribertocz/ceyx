// The list of reference images of 0.3.0 (TST-2.5 kind 9, FLU-6.4, FLU-6.5): every screen of the
// application at its address (NAV-1.2, NAV-1.7, NAV-16.1), with its bars (NAV-2.7, NAV-16.2) and
// its pinned items (NAV-16.4), at 390 px and at 1 440 px, drawn in the pinned browser and compared
// as TST-2.1, no pixel different, in each project of `image` (the appearances and languages of
// TST-2.3). A reference image is the one CI drew (TST-2.7).
import { WIDTHS, expect, fitHeight, test } from "../administration/screens";
import type { TextOf } from "../base_components/gallery";

test.use({ timezoneId: "UTC" });

/** A reference image of the application. */
interface ReferenceImage {
  /** The name of the reference image, the start of its folder under `references/`. */
  readonly name: string;
  /** The address of the screen. */
  readonly address: string;
  /** What shows that the screen is drawn whole, in the language of the test. */
  readonly shown: (t: TextOf) => string;
  /** The person who opens it; the administrator when absent. */
  readonly person?: "reader";
}

const referenceImages: readonly ReferenceImage[] = [
  { name: "home", address: "/", shown: () => "Margin by store" },
  { name: "search", address: "/?search=store", shown: () => "Store plan" },
  { name: "preferences", address: "/preferences", shown: (t) => t("preferences.sessions") },
  { name: "folders", address: "/folders", shown: () => "Andina Retail" },
  { name: "folder", address: "/folders/f_sales", shown: () => "Budget review" },
  { name: "place", address: "/folders/f_sales?item=d_margin", shown: () => "Margin by store" },
  { name: "trash", address: "/trash", shown: () => "Second quarter" },
  { name: "admin-folders", address: "/admin/folders", shown: () => "Andina Retail" },
  { name: "admin-library", address: "/admin/library", shown: () => "Weekly report" },
  { name: "admin-people", address: "/admin/people", shown: () => "Mariana Rojas" },
  {
    name: "admin-activity",
    address: "/admin/activity",
    shown: (t) => t("activity.act.rename"),
  },
  {
    name: "admin-health",
    address: "/admin/health",
    shown: (t) => t("admin.health.no_damage"),
  },
  { name: "activity", address: "/activity", shown: (t) => t("activity.act.rename") },
  {
    name: "not-found",
    address: "/admin",
    shown: (t) => t("notice.not_found.title"),
    person: "reader",
  },
];

for (const { name, address, shown, person } of referenceImages) {
  for (const width of WIDTHS) {
    test(`nav_1_2_nav_2_7_the_screen_${name}_at_${String(width)}_px_looks_as_approved`, async ({
      page,
      t,
    }) => {
      await page.setViewportSize({ width, height: 900 });
      const parameters = new URLSearchParams({ fixture: "application", at: address });
      if (person !== undefined) {
        parameters.set("person", person);
      }
      await page.goto(`/?${parameters.toString()}`);
      const main = page.getByRole("main");
      await expect(main.getByText(shown(t), { exact: true }).last()).toBeVisible();
      await page.waitForLoadState("networkidle");
      await fitHeight(page, width);
      await expect(page).toHaveScreenshot(`${name}-${String(width)}.png`, { fullPage: true });
    });
  }
}

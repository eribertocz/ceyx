// The walk of Sign-in (UXQ-1.1, NAV-21.14, REL-6.1): with one identity provider and with several,
// after each failure, in the other language, and leaving to the provider.
import { expect, walk } from "./walker";

walk("sign-in", async ({ walker, page, t }) => {
  await walker.open({ at: "/", is: ["signed-out"], delay: 600 });
  await walker.look("with one identity provider");
  await page.getByRole("button", { name: t("signin.button") }).dblclick({ delay: 25 });
  expect(await walker.left()).toEqual(["/signin?place=%2F"]);
  await walker.look("leaving");
  for (const issuers of [2, 8]) {
    await walker.open({ at: "/", is: ["signed-out"], issuers });
    await expect(page.getByRole("heading", { level: 1, name: t("signin.choose") })).toBeVisible();
    await walker.look(`with ${String(issuers)} identity providers`);
  }
  await page
    .getByRole("button", { name: t("signin.with", { name: "Patagonia Logistics" }) })
    .dblclick({ delay: 25 });
  expect(await walker.left()).toEqual(["/signin?place=%2F&issuer=company_2"]);
  await walker.look("leaving to one of several");
  for (const [state, fragment] of [
    ["could not sign in", "code=CYX_SIGN_FAILED&request=0194c3d2-1a2b-7c3d-8e4f-5a6b7c8d9e02"],
    ["too many attempts", "code=CYX_SIGN_TOO_MANY_ATTEMPTS&retry=600"],
    ["no role", "code=CYX_SIGN_NO_ROLE"],
  ] as const) {
    for (const issuers of [1, 2]) {
      await walker.open({ at: `/#signin?${fragment}`, is: ["signed-out"], issuers });
      await expect(page.locator("[data-part='notice']")).toBeVisible();
      await walker.look(`${state}, with ${String(issuers)} identity providers`);
    }
  }
  await page.getByRole("radiogroup").getByText(t("language.es")).click();
  await expect(page.locator("html")).toHaveAttribute("lang", "es");
});

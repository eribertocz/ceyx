// @vitest-environment jsdom
// The Sign-in screen drawn by the root of the Shell (NAV-13, NAV-21.14, SGN-10.1, ERR-1.7,
// ERR-5.2): whose it is and its two halves (navigation-depth test case 14), the notice and the
// countdown (navigation-sign-in test case 3), the busy button (test case 4), the language switch
// (test case 5, NAV-6.5) and the order of the keyboard (test case 7).
import { cleanup, fireEvent, render, within } from "@testing-library/svelte";
import { tick } from "svelte";
import { afterEach, describe, expect, test, vi } from "vitest";

import { elementsOutsideTheCatalog } from "../../../src/base_components";
import { browserPorts } from "../../../src/server_client";
import type { InstallationDocument } from "../../../src/server_client/calls/index";
import { Root } from "../../../src/shell";
import type { SignInNotice } from "../../../src/shell/signin";
import { catalogOf, type Language } from "../../../src/texts";

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

const LIGHT_LOGO = `/brand/${"a".repeat(64)}`;
const DARK_LOGO = `/brand/${"b".repeat(64)}`;

/** An installation of 0.2.0, with `changes` over the one without brand. */
function installation(changes: Partial<InstallationDocument> = {}): InstallationDocument {
  return {
    contract: "ceyx.installation",
    contract_version: "1.0.0",
    development: false,
    language: "en",
    locale: "en-US",
    ...changes,
  };
}

/** What a drawing of the screen is given. */
interface Drawn {
  readonly document?: InstallationDocument;
  readonly notice?: SignInNotice | undefined;
  readonly language?: Language;
  readonly theme?: "light" | "dark";
  readonly onSignIn?: () => void;
}

/** The root, not signed in, with `drawn`. */
async function drawSignIn(drawn: Drawn = {}) {
  const language = drawn.language ?? "en";
  const view = render(Root, {
    props: {
      installation: drawn.document ?? installation(),
      protocol: "h2",
      theme: drawn.theme ?? "light",
      path: "/preferences",
      catalog: catalogOf(language),
      onSignOut: () => undefined,
      signIn: {
        language,
        notice: drawn.notice,
        wait: browserPorts().wait,
        onSignIn: drawn.onSignIn ?? (() => undefined),
      },
    },
  });
  await view.findByRole("heading", { level: 1 });
  return view;
}

/** The form of the screen of `view`. */
function formOf(view: Awaited<ReturnType<typeof drawSignIn>>): HTMLElement {
  const form = view.container.querySelector<HTMLElement>('[data-part="form"]');
  if (form === null) {
    throw new Error("no form");
  }
  return form;
}

describe("whose it is (NAV-21.14, NAV-13.2)", () => {
  test("nav_21_14_without_logo_or_name_the_h1_is_ceyx_and_the_hero_has_its_mark", async () => {
    const view = await drawSignIn();
    const form = formOf(view);
    expect(form.querySelector("img")).toBeNull();
    expect(within(form).getByRole("heading", { level: 1 }).textContent).toBe("Ceyx");
    const mark = view.container.querySelector('[data-part="hero"] [data-part="mark"]');
    expect(mark?.getAttribute("aria-hidden")).toBe("true");
    expect(mark?.getAttribute("data-surface")).toBe("deep");
  });

  test("nav_21_14_with_a_logo_and_a_name_the_logo_the_name_and_what_to_do", async () => {
    const view = await drawSignIn({
      document: installation({ name: "Sales", logo_light: LIGHT_LOGO }),
    });
    const form = formOf(view);
    expect(form.querySelector("img")?.getAttribute("src")).toBe(LIGHT_LOGO);
    expect(form.querySelector("img")?.getAttribute("alt")).toBe("");
    expect(within(form).getByRole("heading", { level: 1 }).textContent).toBe("Sales");
    expect(within(form).getByText("Sign in to see your dashboards.")).toBeDefined();
  });

  test("nav_13_4_nav_21_14_the_test_case_1_the_mark_of_ceyx_is_in_the_hero_with_a_logo_or_none", async () => {
    const cases = [
      { document: installation({}) },
      { document: installation({ name: "Sales", logo_light: LIGHT_LOGO }) },
      { document: installation({ name: "Sales", logo_light: LIGHT_LOGO }), theme: "dark" },
    ] as const;
    for (const each of cases) {
      const view = await drawSignIn(each);
      const hero = view.container.querySelector<HTMLElement>('[data-part="hero"]');
      expect(hero?.querySelector('[data-part="mark"]')?.getAttribute("aria-hidden")).toBe("true");
      expect(within(hero as HTMLElement).getByText("Ceyx")).toBeDefined();
      expect(view.container.querySelector('[data-part="signature"]')).toBeNull();
      cleanup();
    }
  });

  test("nav_13_2_a_dark_theme_uses_logo_dark_else_logo_light", async () => {
    const both = await drawSignIn({
      document: installation({ logo_light: LIGHT_LOGO, logo_dark: DARK_LOGO }),
      theme: "dark",
    });
    expect(formOf(both).querySelector("img")?.getAttribute("src")).toBe(DARK_LOGO);
    cleanup();
    const light = await drawSignIn({
      document: installation({ logo_light: LIGHT_LOGO }),
      theme: "dark",
    });
    expect(formOf(light).querySelector("img")?.getAttribute("src")).toBe(LIGHT_LOGO);
  });

  test("nav_13_2_one_h1_and_the_screen_has_no_frame", async () => {
    const view = await drawSignIn();
    expect(view.getAllByRole("heading", { level: 1 })).toHaveLength(1);
    expect(view.queryByRole("navigation")).toBeNull();
    expect(view.queryByRole("button", { name: /Your menu/u })).toBeNull();
    expect(view.getByRole("main")).toBeDefined();
    expect(view.getByRole("banner")).toBeDefined();
  });

  test("nav_13_5_nav_21_14_the_test_case_14_two_halves_from_1024_px_and_a_band_below", async () => {
    vi.stubGlobal("innerWidth", 1024);
    const wide = await drawSignIn();
    expect(wide.getByRole("heading", { level: 2 }).textContent).toBe(
      "Your company's data, in one place.",
    );
    const drawing = wide.container.querySelector('[data-part="drawing"]');
    expect(drawing?.getAttribute("aria-hidden")).toBe("true");
    expect(drawing?.textContent?.trim()).toBe("");
    cleanup();
    vi.stubGlobal("innerWidth", 834);
    const band = await drawSignIn();
    expect(band.queryByRole("heading", { level: 2 })).toBeNull();
    const hero = band.container.querySelector('[data-part="hero"]');
    expect(hero?.textContent?.trim()).toBe("Ceyx");
    expect(hero?.querySelector('[data-part="drawing"]')).toBeNull();
  });

  test("nav_13_1_the_screen_is_drawn_only_with_the_components_of_the_catalog", async () => {
    for (const notice of [undefined, { kind: "could-not-sign-in", request: "r1" }] as const) {
      const view = await drawSignIn({ notice });
      expect(elementsOutsideTheCatalog(view.container)).toEqual([]);
      cleanup();
    }
  });
});

describe("the notice (NAV-13.2, SGN-10.1, ERR-1.7, ERR-5.2, test case 3)", () => {
  test("err_5_2_could_not_sign_in_has_its_title_what_to_do_retry_and_the_request_identifier", async () => {
    const view = await drawSignIn({ notice: { kind: "could-not-sign-in", request: "r1" } });
    const form = formOf(view);
    const notice = form.querySelector<HTMLElement>('[data-part="notice"]');
    expect(notice?.textContent).toContain("Error");
    expect(notice?.textContent).toContain("Could not sign in.");
    expect(notice?.textContent).toContain(
      "Try signing in again. If it happens again, ask your administrator.",
    );
    expect(notice?.textContent).toContain("Details");
    expect(notice?.textContent).toContain("Request identifier:");
    expect(within(form).getByRole("button", { name: "Copy r1" })).toBeDefined();
    expect(
      within(form)
        .getAllByRole("button")
        .map((button) => button.textContent?.trim()),
    ).toEqual(["", "Retry"]);
    expect(within(form).getByText("You will sign in with your company account.")).toBeDefined();
  });

  test("nav_13_2_could_not_sign_in_without_a_request_identifier_shows_no_details", async () => {
    const view = await drawSignIn({ notice: { kind: "could-not-sign-in" } });
    const notice = formOf(view).querySelector('[data-part="notice"]');
    expect(notice?.textContent).toContain("Could not sign in.");
    expect(notice?.textContent).not.toContain("Details");
  });

  test("err_1_7_every_notice_says_what_the_person_can_do_next", async () => {
    const failed = await drawSignIn({ notice: { kind: "could-not-sign-in", request: "r1" } });
    expect(formOf(failed).textContent).toContain("Try signing in again.");
    cleanup();
    const waiting = await drawSignIn({ notice: { kind: "too-many-attempts", seconds: 5 } });
    expect(formOf(waiting).textContent).toContain("You can try again in 5 seconds.");
    cleanup();
    const noRole = await drawSignIn({ notice: { kind: "no-role" } });
    expect(formOf(noRole).textContent).toContain("Ask your administrator.");
  });

  test("err_5_5_the_notice_never_shows_a_code", async () => {
    for (const notice of [
      { kind: "could-not-sign-in", request: "r1" },
      { kind: "too-many-attempts", seconds: 3 },
      { kind: "no-role" },
    ] as const) {
      const view = await drawSignIn({ notice });
      expect(view.container.textContent).not.toMatch(/CYX_/u);
      cleanup();
    }
  });

  test("nav_13_2_too_many_attempts_counts_down_then_enables_the_button", async () => {
    vi.useFakeTimers();
    const view = await drawSignIn({ notice: { kind: "too-many-attempts", seconds: 3 } });
    const button = view.getByRole("button", { name: "Sign in" });
    const wait = () => view.container.querySelector('[data-part="wait"]')?.textContent?.trim();
    expect(button.hasAttribute("disabled")).toBe(true);
    expect(wait()).toBe("You can try again in 3 seconds.");
    await vi.advanceTimersByTimeAsync(1000);
    expect(wait()).toBe("You can try again in 2 seconds.");
    await vi.advanceTimersByTimeAsync(1000);
    expect(wait()).toBe("You can try again in 1 second.");
    expect(button.hasAttribute("disabled")).toBe(true);
    await vi.advanceTimersByTimeAsync(1000);
    expect(wait()).toBeUndefined();
    expect(view.getByRole("button", { name: "Sign in" }).hasAttribute("disabled")).toBe(false);
    expect(view.container.querySelector('[data-part="notice"] [data-icon="clock"]')).not.toBeNull();
    expect(view.container.textContent).toContain("Too many attempts. Try again in a moment.");
  });

  test("nav_13_2_no_role_has_no_button_and_no_help_line", async () => {
    const view = await drawSignIn({ notice: { kind: "no-role" } });
    const form = formOf(view);
    expect(within(form).queryByRole("button")).toBeNull();
    expect(form.textContent).not.toContain("You will sign in with your company account.");
    expect(form.textContent).toContain("You do not have access to Ceyx. Ask your administrator.");
    expect(form.querySelector('[data-icon="lock"]')).not.toBeNull();
  });

  test("nav_13_2_the_live_region_announces_the_notice_once_and_takes_no_focus", async () => {
    const view = await drawSignIn({ notice: { kind: "could-not-sign-in", request: "r1" } });
    await tick();
    const regions = view.container.querySelectorAll('[aria-live="polite"]');
    expect(regions).toHaveLength(1);
    expect(regions[0]?.textContent?.trim()).toBe("Could not sign in.");
    expect(view.queryByRole("alert")).toBeNull();
    expect(document.activeElement).toBe(document.body);
  });
});

describe("the button (NAV-13.2, DSG-10.5, test case 4)", () => {
  test("nav_13_2_pressed_twice_one_navigation_busy_from_the_first_press", async () => {
    const onSignIn = vi.fn<() => void>();
    const view = await drawSignIn({ onSignIn });
    const button = view.getByRole("button", { name: "Sign in" });
    expect(button.dataset["emphasis"]).toBe("primary");
    expect(button.querySelector('[data-icon="log-in"]')).not.toBeNull();
    await fireEvent.click(button);
    await fireEvent.click(button);
    expect(onSignIn).toHaveBeenCalledTimes(1);
    expect(button.getAttribute("aria-busy")).toBe("true");
    expect(button.querySelector('[data-icon="loader-circle"]')).not.toBeNull();
  });
});

describe("the page the browser kept as it left (UXQ-1.6)", () => {
  test("uxq_1_6_back_from_the_identity_provider_the_button_can_be_pressed_again", async () => {
    const onSignIn = vi.fn<() => void>();
    const view = await drawSignIn({ onSignIn });
    const press = () => fireEvent.click(view.getByRole("button", { name: "Sign in" }));
    await press();
    await fireEvent(window, new PageTransitionEvent("pageshow", { persisted: false }));
    await press();
    expect(onSignIn).toHaveBeenCalledTimes(1);
    await fireEvent(window, new PageTransitionEvent("pageshow", { persisted: true }));
    expect(view.getByRole("button", { name: "Sign in" }).getAttribute("aria-busy")).toBeNull();
    await press();
    expect(onSignIn).toHaveBeenCalledTimes(2);
  });
});

describe("the language switch (NAV-13.3, NAV-6.5, test case 5)", () => {
  test("nav_13_3_choosing_a_language_redraws_the_screen_at_once_and_stores_nothing", async () => {
    const view = await drawSignIn({ language: "es" });
    expect(view.getByRole("button", { name: "Iniciar sesión" })).toBeDefined();
    const group = view.getByRole("radiogroup", { name: "Idioma" });
    await fireEvent.click(within(group).getByText("English"));
    await tick();
    expect(view.getByRole("button", { name: "Sign in" })).toBeDefined();
    expect(view.getByRole("radiogroup", { name: "Language" })).toBeDefined();
    expect(document.documentElement.lang).toBe("en");
    expect(localStorage.length).toBe(0);
    expect(sessionStorage.length).toBe(0);
  });

  test("nav_13_3_the_switch_is_in_the_banner_with_its_name", async () => {
    const view = await drawSignIn();
    const banner = view.getByRole("banner");
    expect(within(banner).getByRole("radiogroup", { name: "Language" })).toBeDefined();
  });

  test("nav_13_3_each_option_carries_the_lang_of_its_language", async () => {
    const view = await drawSignIn();
    await tick();
    const group = view.getByRole("radiogroup", { name: "Language" });
    expect(within(group).getByText("English").closest("[lang]")?.getAttribute("lang")).toBe("en");
    expect(within(group).getByText("Español").closest("[lang]")?.getAttribute("lang")).toBe("es");
  });
});

describe("the keyboard (NAV-13.6, test case 7)", () => {
  test("nav_13_6_the_switch_comes_before_the_button_in_the_order_of_the_keyboard", async () => {
    const view = await drawSignIn();
    const reachable = Array.from(
      view.container.querySelectorAll<HTMLElement>("input:not([disabled]), button:not([disabled])"),
    ).filter((element) => element.tabIndex >= 0);
    const first = reachable[0];
    expect(first?.closest('[data-component="segmented-control"]')).not.toBeNull();
    const button = view.getByRole("button", { name: "Sign in" });
    expect(reachable.filter((element) => element.closest("header") === null)[0]).toBe(button);
  });
});

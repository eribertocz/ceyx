// @vitest-environment jsdom
// The Sign-in screen drawn by the root of the Shell (NAV-13, SGN-10.1, ERR-1.7, ERR-5.2): whose
// it is and the signature (navigation-sign-in test case 1), the notice in the card and the
// countdown (test case 3), the busy button (test case 4), the language switch (test case 5,
// NAV-6.5), the order of the keyboard (test case 7) and the decorative background (NAV-13.5).
import { cleanup, fireEvent, render, within } from "@testing-library/svelte";
import { tick } from "svelte";
import { afterEach, describe, expect, test, vi } from "vitest";

import { elementsOutsideTheCatalog } from "../../../src/base_components";
import type { InstallationDocument } from "../../../src/server_client/calls/index";
import { Root } from "../../../src/shell";
import type { SignInNotice } from "../../../src/shell/signin";
import { catalogOf, type Language } from "../../../src/texts";

afterEach(() => {
  cleanup();
  vi.useRealTimers();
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
function drawSignIn(drawn: Drawn = {}) {
  const language = drawn.language ?? "en";
  return render(Root, {
    props: {
      installation: drawn.document ?? installation(),
      protocol: "h2",
      theme: drawn.theme ?? "light",
      path: "/preferences",
      catalog: catalogOf(language),
      onSignOut: () => undefined,
      signIn: { language, notice: drawn.notice, onSignIn: drawn.onSignIn ?? (() => undefined) },
    },
  });
}

/** The card of the screen of `view`. */
function cardOf(view: ReturnType<typeof drawSignIn>): HTMLElement {
  const card = view.container.querySelector<HTMLElement>('[data-part="card"]');
  if (card === null) {
    throw new Error("no card");
  }
  return card;
}

describe("whose it is and the signature (NAV-13.2, NAV-13.4, test case 1)", () => {
  test("nav_13_2_without_logo_or_name_the_mark_of_ceyx_and_ceyx_and_no_signature", () => {
    const view = drawSignIn();
    const card = cardOf(view);
    const mark = card.querySelector('[data-part="mark"]');
    expect(mark?.getAttribute("alt")).toBe("");
    expect(within(card).getByText("Ceyx")).toBeDefined();
    expect(view.container.querySelector('[data-part="signature"]')).toBeNull();
  });

  test("nav_13_4_with_a_logo_and_a_name_the_logo_the_name_and_the_signature", () => {
    const view = drawSignIn({ document: installation({ name: "Sales", logo_light: LIGHT_LOGO }) });
    const card = cardOf(view);
    const logo = within(card).getByRole("img", { name: "Sales" });
    expect(logo.getAttribute("src")).toBe(LIGHT_LOGO);
    expect(within(card).getByText("Sales", { selector: "p" })).toBeDefined();
    const signature = view.container.querySelector('[data-part="signature"]');
    expect(signature?.textContent?.trim()).toBe("Ceyx");
    expect(signature?.querySelector("img")?.getAttribute("alt")).toBe("");
  });

  test("nav_13_2_a_logo_without_a_name_is_named_ceyx", () => {
    const view = drawSignIn({ document: installation({ logo_light: LIGHT_LOGO }) });
    expect(within(cardOf(view)).getByRole("img", { name: "Ceyx" })).toBeDefined();
  });

  test("nav_13_2_a_dark_theme_uses_logo_dark_else_logo_light", () => {
    const both = drawSignIn({
      document: installation({ logo_light: LIGHT_LOGO, logo_dark: DARK_LOGO }),
      theme: "dark",
    });
    expect(cardOf(both).querySelector("img")?.getAttribute("src")).toBe(DARK_LOGO);
    cleanup();
    const light = drawSignIn({ document: installation({ logo_light: LIGHT_LOGO }), theme: "dark" });
    expect(cardOf(light).querySelector("img")?.getAttribute("src")).toBe(LIGHT_LOGO);
  });

  test("nav_13_2_the_h1_is_sign_in_and_the_screen_has_no_frame", () => {
    const view = drawSignIn();
    expect(view.getByRole("heading", { level: 1 }).textContent).toBe("Sign in");
    expect(view.getAllByRole("heading")).toHaveLength(1);
    expect(view.queryByRole("navigation")).toBeNull();
    expect(view.queryByRole("button", { name: /Your menu/u })).toBeNull();
    expect(view.getByRole("main")).toBeDefined();
    expect(view.getByRole("banner")).toBeDefined();
  });

  test("nav_13_1_the_screen_is_drawn_only_with_the_components_of_the_catalog", () => {
    for (const notice of [undefined, { kind: "could-not-sign-in", request: "r1" }] as const) {
      const view = drawSignIn({ notice });
      expect(elementsOutsideTheCatalog(view.container)).toEqual([]);
      cleanup();
    }
  });
});

describe("the notice in the card (NAV-13.2, SGN-10.1, ERR-1.7, ERR-5.2, test case 3)", () => {
  test("err_5_2_could_not_sign_in_has_its_title_what_to_do_retry_and_the_request_identifier", () => {
    const view = drawSignIn({ notice: { kind: "could-not-sign-in", request: "r1" } });
    const card = cardOf(view);
    const notice = card.querySelector<HTMLElement>('[data-part="notice"]');
    expect(notice?.textContent).toContain("Error");
    expect(notice?.textContent).toContain("Could not sign in.");
    expect(notice?.textContent).toContain(
      "Try signing in again. If it happens again, ask your administrator.",
    );
    expect(notice?.textContent).toContain("Details");
    expect(notice?.textContent).toContain("Request identifier: r1");
    expect(
      within(card)
        .getAllByRole("button")
        .map((button) => button.textContent?.trim()),
    ).toEqual(["Retry"]);
    expect(within(card).getByText("You will sign in with your company account.")).toBeDefined();
  });

  test("nav_13_2_could_not_sign_in_without_a_request_identifier_shows_no_details", () => {
    const view = drawSignIn({ notice: { kind: "could-not-sign-in" } });
    const notice = cardOf(view).querySelector('[data-part="notice"]');
    expect(notice?.textContent).toContain("Could not sign in.");
    expect(notice?.textContent).not.toContain("Details");
  });

  test("err_1_7_every_notice_says_what_the_person_can_do_next", () => {
    const failed = drawSignIn({ notice: { kind: "could-not-sign-in", request: "r1" } });
    expect(cardOf(failed).textContent).toContain("Try signing in again.");
    cleanup();
    const waiting = drawSignIn({ notice: { kind: "too-many-attempts", seconds: 5 } });
    expect(cardOf(waiting).textContent).toContain("You can try again in 5 seconds.");
    cleanup();
    const noRole = drawSignIn({ notice: { kind: "no-role" } });
    expect(cardOf(noRole).textContent).toContain("Ask your administrator.");
  });

  test("err_5_5_the_notice_never_shows_a_code", () => {
    for (const notice of [
      { kind: "could-not-sign-in", request: "r1" },
      { kind: "too-many-attempts", seconds: 3 },
      { kind: "no-role" },
    ] as const) {
      const view = drawSignIn({ notice });
      expect(view.container.textContent).not.toMatch(/CYX_/u);
      cleanup();
    }
  });

  test("nav_13_2_too_many_attempts_counts_down_then_enables_the_button", async () => {
    vi.useFakeTimers();
    const view = drawSignIn({ notice: { kind: "too-many-attempts", seconds: 3 } });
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

  test("nav_13_2_no_role_has_no_button_and_no_help_line", () => {
    const view = drawSignIn({ notice: { kind: "no-role" } });
    const card = cardOf(view);
    expect(within(card).queryByRole("button")).toBeNull();
    expect(card.textContent).not.toContain("You will sign in with your company account.");
    expect(card.textContent).toContain("You do not have access to Ceyx. Ask your administrator.");
    expect(card.querySelector('[data-icon="lock"]')).not.toBeNull();
  });

  test("nav_13_2_the_live_region_announces_the_notice_once_and_takes_no_focus", async () => {
    const view = drawSignIn({ notice: { kind: "could-not-sign-in", request: "r1" } });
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
    const view = drawSignIn({ onSignIn });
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

describe("the language switch (NAV-13.3, NAV-6.5, test case 5)", () => {
  test("nav_13_3_choosing_a_language_redraws_the_screen_at_once_and_stores_nothing", async () => {
    const view = drawSignIn({ language: "es" });
    expect(view.getByRole("heading", { level: 1 }).textContent).toBe("Iniciar sesión");
    const group = view.getByRole("radiogroup", { name: "Idioma" });
    await fireEvent.click(within(group).getByText("English"));
    await tick();
    expect(view.getByRole("heading", { level: 1 }).textContent).toBe("Sign in");
    expect(view.getByRole("radiogroup", { name: "Language" })).toBeDefined();
    expect(document.documentElement.lang).toBe("en");
    expect(localStorage.length).toBe(0);
    expect(sessionStorage.length).toBe(0);
  });

  test("nav_13_3_the_icon_globe_comes_before_the_switch_and_is_not_read", () => {
    const view = drawSignIn();
    const banner = view.getByRole("banner");
    const globe = banner.querySelector('[data-icon="globe"]');
    expect(globe?.getAttribute("aria-hidden")).toBe("true");
    const group = within(banner).getByRole("radiogroup", { name: "Language" });
    expect(globe?.compareDocumentPosition(group)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
  });

  test("nav_13_3_each_option_carries_the_lang_of_its_language", async () => {
    const view = drawSignIn();
    await tick();
    const group = view.getByRole("radiogroup", { name: "Language" });
    expect(within(group).getByText("English").closest("[lang]")?.getAttribute("lang")).toBe("en");
    expect(within(group).getByText("Español").closest("[lang]")?.getAttribute("lang")).toBe("es");
  });
});

describe("the keyboard and the background (NAV-13.5, NAV-13.6, test case 7)", () => {
  test("nav_13_6_the_switch_comes_before_the_button_in_the_order_of_the_keyboard", () => {
    const view = drawSignIn();
    const reachable = Array.from(
      view.container.querySelectorAll<HTMLElement>("input:not([disabled]), button:not([disabled])"),
    ).filter((element) => element.tabIndex >= 0);
    const first = reachable[0];
    expect(first?.closest('[data-component="segmented-control"]')).not.toBeNull();
    const button = view.getByRole("button", { name: "Sign in" });
    expect(reachable.filter((element) => element.closest("header") === null)[0]).toBe(button);
  });

  test("nav_13_5_the_background_is_decorative", () => {
    const view = drawSignIn();
    const backdrop = view.container.querySelector('[data-part="backdrop"]');
    expect(backdrop?.getAttribute("aria-hidden")).toBe("true");
  });
});

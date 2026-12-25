// @vitest-environment jsdom
// The start of the Shell draws the Sign-in screen in place of the frame when the person is not
// signed in (NAV-1.8, NAV-13): when `GET /me` answers `not_signed_in`, and when the address
// carries the fragment of a failed sign-in, read once and removed (CON-43.4, service test case
// 29). Without a session the page is in the first browser language the interface has (NAV-6.5,
// navigation test case 16); a reload starts again from it (navigation-sign-in test case 5).
import { cleanup, fireEvent, waitFor, within } from "@testing-library/svelte";
import { afterEach, describe, expect, test, vi } from "vitest";

import "../../base_components/resize_observer";
import type { Ports } from "../../../src/server_client";
import { browserEnvironment, startShell, type ShellEnvironment } from "../../../src/shell";

/** What removes each Shell a test started. */
const stops: (() => void)[] = [];

afterEach(() => {
  for (const stop of stops.splice(0)) {
    stop();
  }
  cleanup();
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

/** An answer of `status` with the JSON `body`. */
function answer(status: number, body: unknown): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "Content-Type": "application/json" },
  });
}

const INSTALLATION = {
  contract: "ceyx.installation",
  contract_version: "1.0.0",
  development: false,
  language: "en",
  locale: "en-US",
};

/** An error answer of `code` and `kind`, the class of the code. */
function error(status: number, code: string, kind: string): Response {
  return answer(status, {
    contract: "ceyx.error",
    contract_version: "1.0.0",
    code,
    class: kind,
    source: "ceyx",
    message: "Sign in to continue.",
    request_id: "01938f2a-5b6c-7d8e-9f01-23456789abcd",
  });
}

/** Ports that answer `/installation` and `GET /me` with `me`, and record each path asked. */
function ports(me: () => Response, asked: string[]): Ports {
  return {
    fetch: (url) => {
      asked.push(url);
      if (url === "/installation") {
        return Promise.resolve(answer(200, INSTALLATION));
      }
      return url === "/api/v1/me" ? Promise.resolve(me()) : Promise.reject(new TypeError("none"));
    },
    now: () => 0,
    random: () => 0,
    wait: () => Promise.resolve(),
  };
}

/** An environment at `/preferences` with the browser's `languages` and the `fragment`. */
function environment(
  me: () => Response,
  asked: string[],
  languages: readonly string[],
  fragment = "",
  leave: (address: string) => void = () => undefined,
): ShellEnvironment {
  return {
    ports: ports(me, asked),
    timeline: [{ entryType: "navigation", nextHopProtocol: "h2" }],
    system: { prefersDark: false, prefersMoreContrast: false },
    path: "/preferences",
    leave,
    languages,
    takeFragment: () => fragment,
  };
}

const NOT_SIGNED_IN = () => error(401, "CYX_SIGN_REQUIRED", "not_signed_in");

describe("the Sign-in screen in place of the frame (NAV-1.8, NAV-13)", () => {
  test("nav_6_5_not_signed_in_the_screen_is_in_the_first_browser_language_with_a_switch", async () => {
    const asked: string[] = [];
    stops.push(
      await startShell(document, document.body, environment(NOT_SIGNED_IN, asked, ["de", "es"])),
    );
    const body = within(document.body);
    expect(await body.findByRole("button", { name: "Iniciar sesión" })).toBeDefined();
    expect(document.documentElement.lang).toBe("es");
    expect(body.getByRole("radiogroup", { name: "Idioma" })).toBeDefined();
    expect(body.queryByRole("navigation")).toBeNull();
    expect(asked).toEqual(["/installation", "/api/v1/me"]);
  });

  test("nav_13_2_the_button_goes_to_get_signin_with_the_current_path", async () => {
    const leave = vi.fn<(address: string) => void>();
    stops.push(
      await startShell(document, document.body, environment(NOT_SIGNED_IN, [], ["en"], "", leave)),
    );
    await fireEvent.click(await within(document.body).findByRole("button", { name: "Sign in" }));
    expect(leave).toHaveBeenCalledWith("/signin?place=%2Fpreferences");
  });

  test("nav_13_2_the_fragment_of_a_failed_sign_in_shows_its_notice_without_asking", async () => {
    const asked: string[] = [];
    const given = environment(
      NOT_SIGNED_IN,
      asked,
      ["en"],
      "#signin?code=CYX_SIGN_NO_ROLE&request=r1",
    );
    stops.push(await startShell(document, document.body, given));
    const body = within(document.body);
    await body.findByRole("heading", { level: 1 });
    const form = document.body.querySelector<HTMLElement>('[data-part="form"]');
    expect(form?.textContent).toContain("You do not have access to Ceyx. Ask your administrator.");
    expect(body.queryByRole("button", { name: "Sign in" })).toBeNull();
    expect(asked).toEqual(["/installation"]);
  });

  test("nav_1_8_any_other_answer_of_get_me_draws_the_frame", async () => {
    const failing = () => error(500, "CYX_INTERNAL", "internal");
    stops.push(await startShell(document, document.body, environment(failing, [], ["es"])));
    const body = within(document.body);
    expect(body.getByRole("button", { name: /Your menu/u })).toBeDefined();
    expect(document.body.querySelector('[data-part="sign-in"]')).toBeNull();
    expect(document.documentElement.lang).toBe("en");
  });

  test("nav_6_5_a_reload_starts_again_in_the_browser_language", async () => {
    stops.push(await startShell(document, document.body, environment(NOT_SIGNED_IN, [], ["es"])));
    const body = within(document.body);
    await fireEvent.click(within(await body.findByRole("radiogroup")).getByText("English"));
    await waitFor(() => {
      expect(body.getByRole("button", { name: "Sign in" })).toBeDefined();
    });
    for (const stop of stops.splice(0)) {
      stop();
    }
    document.body.replaceChildren();
    stops.push(await startShell(document, document.body, environment(NOT_SIGNED_IN, [], ["es"])));
    expect(await body.findByRole("button", { name: "Iniciar sesión" })).toBeDefined();
    expect(localStorage.length).toBe(0);
    expect(sessionStorage.length).toBe(0);
  });
});

describe("the address of the browser (CON-43.4)", () => {
  test("nav_13_2_the_fragment_is_read_once_and_removed_from_the_address", () => {
    history.replaceState(null, "", "/?view=1#signin?code=CYX_SIGN_FAILED&request=r1");
    const given = browserEnvironment();
    expect(given.takeFragment?.()).toBe("#signin?code=CYX_SIGN_FAILED&request=r1");
    expect(location.hash).toBe("");
    expect(`${location.pathname}${location.search}`).toBe("/?view=1");
    expect(given.takeFragment?.()).toBe("");
    expect(given.languages).toEqual(navigator.languages);
  });
});

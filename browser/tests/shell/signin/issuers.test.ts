// @vitest-environment jsdom
// The Sign-in screen with several identity providers (REL-6.1, REL-5.4), started over the answer
// of `GET /installation`: a row for each, in their order, the notices of a failed sign-in, the
// row pressed, and the address of a sign-in that named none.
import { cleanup, fireEvent, waitFor, within } from "@testing-library/svelte";
import { tick } from "svelte";
import { afterEach, describe, expect, test, vi } from "vitest";

import { browserPorts } from "../../../src/server_client";
import { startShell } from "../../../src/shell";
import { ADMINISTRATOR, applicationPorts, invented } from "../screens/application";
import { errorAnswer } from "../../administration/library";

/** What removes each Shell a test started. */
const stops: (() => void)[] = [];

afterEach(() => {
  for (const stop of stops.splice(0)) {
    stop();
  }
  cleanup();
  document.body.replaceChildren();
});

/** `count` identity providers, `i1` "Company 1" the first. */
function issuers(count: number): readonly { id: string; name: string }[] {
  return Array.from({ length: count }, (_, index) => ({
    id: `i${String(index + 1)}`,
    name: `Company ${String(index + 1)}`,
  }));
}

/** What a start is given. */
interface Given {
  readonly count?: number;
  readonly fragment?: string;
  readonly name?: string;
  readonly isSignedIn?: boolean;
  readonly language?: string;
}

/** Starts the application, not signed in unless `isSignedIn`; the addresses it leaves to. */
async function open(given: Given = {}): Promise<string[]> {
  const left: string[] = [];
  const { count = 3, fragment = "", name, isSignedIn = false, language = "en" } = given;
  const installation = {
    ...(count === 1 ? {} : { issuers: issuers(count) }),
    ...(name === undefined ? { name: undefined } : { name }),
  };
  const ports = applicationPorts(invented(), { ...ADMINISTRATOR, installation });
  const environment = {
    ports: {
      ...ports,
      // The answers come at once, so no wait ends before them (IDY-3.3).
      wait: browserPorts().wait,
      fetch: (url: string, init: RequestInit) =>
        !isSignedIn && url === "/api/v1/me"
          ? Promise.resolve(errorAnswer("CYX_SIGN_REQUIRED", "not_signed_in", 401))
          : ports.fetch(url, init),
    },
    timeline: [{ entryType: "navigation", nextHopProtocol: "h2" }],
    system: { prefersDark: false, prefersMoreContrast: false },
    path: "/folders/f_sales",
    leave: (address: string) => left.push(address),
    languages: [language],
    takeFragment: () => fragment,
  };
  stops.push(await startShell(document, document.body, environment));
  await within(document.body).findByRole("heading", { level: 1 });
  return left;
}

/** The form of the screen. */
function form(): HTMLElement {
  const found = document.querySelector<HTMLElement>('[data-part="form"]');
  if (found === null) {
    throw new Error("no form");
  }
  return found;
}

/** The rows that sign in. */
function buttons(): HTMLElement[] {
  return within(form()).getAllByRole("button", { name: /^(Sign in with|Entrar con) / });
}

describe("a row for each identity provider (REL-6.1)", () => {
  test("rel_6_1_one_row_for_each_in_their_order_all_alike", async () => {
    const left = await open({ name: "Sales" });
    expect(within(form()).getByRole("heading", { level: 1 }).textContent).toBe(
      "Choose your company",
    );
    expect(within(form()).getByText("Sales")).toBeDefined();
    expect(within(form()).queryByText("Sign in to see your dashboards.")).toBeNull();
    const names = ["Company 1", "Company 2", "Company 3"];
    expect(within(form()).getAllByRole("listitem")).toHaveLength(3);
    expect(buttons().map((button) => button.getAttribute("aria-label"))).toEqual(
      names.map((name) => `Sign in with ${name}`),
    );
    expect(buttons().map((button) => button.textContent?.trim())).toEqual(names);
    const initials = buttons().map((button) => button.querySelector("[data-initials]"));
    expect(initials.map((each) => each?.getAttribute("data-initials"))).toEqual(["C1", "C2", "C3"]);
    for (const button of buttons()) {
      expect(button.querySelector('[data-icon="chevron-right"]')).not.toBeNull();
      expect(button.querySelector('[data-icon="log-in"]')).toBeNull();
    }
    expect(within(form()).getByText("You will sign in with your company account.")).toBeDefined();
    expect(left).toEqual([]);
  });

  test("rel_6_1_without_a_name_of_the_installation_the_product_stands_under_the_title", async () => {
    await open({ count: 2 });
    expect(within(form()).getByText("Ceyx")).toBeDefined();
  });

  test("rel_6_1_the_screen_is_in_the_language_chosen", async () => {
    await open({ language: "es", count: 2 });
    expect(within(form()).getByRole("heading", { level: 1 }).textContent).toBe("Elija su empresa");
    expect(buttons()[1]?.getAttribute("aria-label")).toBe("Entrar con Company 2");
  });

  test("rel_6_1_test_case_30a_the_one_pressed_goes_with_its_issuer_and_is_busy_and_the_others_disabled", async () => {
    const left = await open();
    const [first, second, third] = buttons();
    await fireEvent.click(second as HTMLElement);
    await fireEvent.click(second as HTMLElement);
    await fireEvent.click(first as HTMLElement);
    expect(left).toEqual(["/signin?place=%2Ffolders%2Ff_sales&issuer=i2"]);
    expect(second?.getAttribute("aria-busy")).toBe("true");
    expect(second?.querySelector('[data-icon="loader-circle"]')).not.toBeNull();
    expect(second?.closest("li")?.hasAttribute("data-lit")).toBe(true);
    expect(second?.hasAttribute("disabled")).toBe(false);
    expect(first?.hasAttribute("disabled")).toBe(true);
    expect(third?.hasAttribute("disabled")).toBe(true);
  });

  test("uxq_5_1_the_title_the_name_and_the_rows_come_at_the_start_and_not_when_the_page_comes_back", async () => {
    const came: string[] = [];
    Element.prototype.animate = function (this: Element) {
      came.push(this.tagName);
      return new EventTarget() as Animation;
    };
    await open({ count: 2 });
    expect(came).toEqual(["H1", "P", "LI", "LI"]);
    const back = new Event("pageshow");
    Object.defineProperty(back, "persisted", { value: true });
    globalThis.dispatchEvent(back);
    await tick();
    expect(came).toHaveLength(4);
    Reflect.deleteProperty(Element.prototype, "animate");
  });

  test("rel_6_1_the_page_the_browser_kept_and_brings_back_has_every_button_again", async () => {
    await open();
    await fireEvent.click(buttons()[1] as HTMLElement);
    const back = new Event("pageshow");
    Object.defineProperty(back, "persisted", { value: true });
    globalThis.dispatchEvent(back);
    await waitFor(() => {
      expect(buttons().map((button) => button.hasAttribute("disabled"))).toEqual([
        false,
        false,
        false,
      ]);
    });
    expect(buttons()[1]?.getAttribute("aria-busy")).toBeNull();
  });

  test("rel_6_1_after_could_not_sign_in_the_texts_do_not_change", async () => {
    await open({ count: 2, fragment: "#signin?code=CYX_SIGN_FAILED&request=r1" });
    expect(form().querySelector('[data-kind="could-not-sign-in"]')).not.toBeNull();
    expect(buttons()).toHaveLength(2);
    expect(within(form()).queryByRole("button", { name: "Retry" })).toBeNull();
  });

  test("rel_6_1_too_many_attempts_disables_every_one_and_no_role_has_none", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    await open({ fragment: "#signin?code=CYX_SIGN_TOO_MANY_ATTEMPTS&request=r1&retry=2" });
    expect(buttons().every((button) => button.hasAttribute("disabled"))).toBe(true);
    await vi.advanceTimersByTimeAsync(2000);
    expect(buttons().some((button) => button.hasAttribute("disabled"))).toBe(false);
    vi.useRealTimers();
    stops.splice(0).forEach((stop) => stop());
    document.body.replaceChildren();
    await open({ fragment: "#signin?code=CYX_SIGN_NO_ROLE&request=r1" });
    expect(within(form()).queryAllByRole("button", { name: /^Sign in with/u })).toEqual([]);
  });

  test("rel_6_1_with_one_the_screen_is_that_of_nav_21_14", async () => {
    const left = await open({ count: 1, name: "Sales" });
    expect(within(form()).getByRole("heading", { level: 1 }).textContent).toBe("Sales");
    await fireEvent.click(within(form()).getByRole("button", { name: "Sign in" }));
    expect(left).toEqual(["/signin?place=%2Ffolders%2Ff_sales"]);
  });
});

test("rel_5_4_a_sign_in_that_named_no_issuer_shows_the_screen_also_with_a_live_session", async () => {
  await open({ fragment: "#signin", isSignedIn: true, count: 2 });
  expect(buttons()).toHaveLength(2);
  expect(form().querySelector('[data-part="notice"]')).toBeNull();
});

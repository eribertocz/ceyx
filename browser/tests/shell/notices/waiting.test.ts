// @vitest-environment jsdom
// The logo that says "wait" (IDY-3, identity test cases 6 and 9): shown only after 400 ms, then for
// at least 500 ms, over what arrives; its text said once; and the mark of the hero
// that moves while the Sign-in screen leaves (test case 8).
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";

import "../../base_components/resize_observer";
import type { Ports } from "../../../src/server_client";
import { browserPorts } from "../../../src/server_client";
import { startShell, type ShellEnvironment } from "../../../src/shell";
import { signInAddress } from "../../../src/shell/signin";

/** What removes each Shell a test started. */
const stops: (() => void)[] = [];

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  for (const stop of stops.splice(0)) {
    stop();
  }
  document.body.replaceChildren();
  Reflect.deleteProperty(Element.prototype, "animate");
  vi.useRealTimers();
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

/** The answer of `GET /me` to a person who is not signed in. */
function notSignedIn(): Response {
  return answer(401, {
    contract: "ceyx.error",
    contract_version: "1.0.0",
    code: "CYX_SIGN_REQUIRED",
    class: "not_signed_in",
    source: "ceyx",
    message: "Sign in to continue.",
    request_id: "01938f2a-5b6c-7d8e-9f01-23456789abcd",
  });
}

/** Ports whose `GET /installation` answers after `milliseconds`, with real waits of a set clock. */
function ports(milliseconds: number, installation: () => Response): Ports {
  return {
    ...browserPorts(),
    fetch: async (url) => {
      if (url === "/installation") {
        await browserPorts().wait(milliseconds);
        return installation();
      }
      return url === "/api/v1/me" ? notSignedIn() : Promise.reject(new TypeError("none"));
    },
  };
}

/** Starts Ceyx, whose installation answers after `milliseconds`. */
function start(milliseconds: number, given: Partial<ShellEnvironment> = {}): void {
  void startShell(document, document.body, {
    ports: ports(milliseconds, () => answer(200, INSTALLATION)),
    timeline: [{ entryType: "navigation", nextHopProtocol: "h2" }],
    system: { prefersDark: true, prefersMoreContrast: false },
    path: "/",
    leave: () => undefined,
    languages: ["es"],
    takeFragment: () => "",
    ...given,
  }).then((stop) => stops.push(stop));
}

/** The logo that says "wait", when it is in the page. */
function wait(): HTMLElement | null {
  return document.querySelector<HTMLElement>('[data-part="wait"]');
}

/** The Sign-in screen, when it is drawn. */
function signIn(): Element | null {
  return document.querySelector('[data-part="sign-in"]');
}

/** Lets `milliseconds` pass, with what they let happen. */
async function pass(milliseconds: number): Promise<void> {
  await vi.advanceTimersByTimeAsync(milliseconds);
}

describe("it never blinks (IDY-3.3, NAV-1.8)", () => {
  test("idy_3_3_nav_1_8_the_test_case_6_an_answer_after_100_ms_never_shows_it", async () => {
    start(100);
    for (let passed = 0; passed < 1500; passed += 50) {
      await pass(50);
      expect(wait()).toBeNull();
    }
    expect(signIn()).not.toBeNull();
  });

  test("idy_3_3_the_test_case_6_an_answer_after_450_ms_shows_it_from_400_to_900_over_the_screen", async () => {
    start(450);
    await pass(399);
    expect(wait()).toBeNull();
    expect(document.body.childElementCount).toBe(0);
    await pass(1);
    expect(wait()).not.toBeNull();
    await pass(60);
    await vi.dynamicImportSettled();
    await pass(20);
    expect(signIn()).not.toBeNull();
    await pass(419);
    expect(wait()).not.toBeNull();
    await pass(1);
    expect(wait()).toBeNull();
    expect(signIn()).not.toBeNull();
  });

  test("idy_3_3_the_test_case_6_an_answer_after_2_s_shows_it_until_then", async () => {
    start(2000);
    await pass(400);
    expect(wait()).not.toBeNull();
    await pass(1599);
    expect(wait()).not.toBeNull();
    await pass(20);
    await vi.dynamicImportSettled();
    await pass(20);
    expect(wait()).toBeNull();
    expect(signIn()).not.toBeNull();
  });

  test("idy_3_3_an_answer_that_cannot_be_read_ends_the_wait_too", async () => {
    start(1000, { ports: ports(1000, () => answer(200, { contract: "ceyx.other" })) });
    await pass(400);
    expect(wait()).not.toBeNull();
    await pass(700);
    expect(wait()).toBeNull();
  });
});

describe("it leaves over what arrived (IDY-3.3)", () => {
  /** The movements played on the logo, whose end the test says. */
  function movements(): { duration: unknown; ends: EventTarget }[] {
    const played: { duration: unknown; ends: EventTarget }[] = [];
    Element.prototype.animate = function (this: Element, _, options) {
      const ends = new EventTarget();
      if (this.getAttribute("data-part") === "wait" && typeof options === "object") {
        played.push({ duration: options.duration, ends });
      }
      return ends as unknown as Animation;
    };
    return played;
  }

  test("idy_3_3_it_fades_within_duration_open_and_is_gone_at_the_end", async () => {
    const played = movements();
    start(450);
    await pass(480);
    await vi.dynamicImportSettled();
    await pass(1000);
    expect(played.map(({ duration }) => duration)).toEqual([200]);
    expect(wait()).not.toBeNull();
    played[0]?.ends.dispatchEvent(new Event("finish"));
    expect(wait()).toBeNull();
  });

  test("idy_3_3_removed_in_the_middle_of_its_fade_it_is_removed_once", async () => {
    const played = movements();
    start(450);
    await pass(480);
    await vi.dynamicImportSettled();
    await pass(1000);
    stops.splice(0).forEach((stop) => stop());
    expect(wait()).toBeNull();
    played[0]?.ends.dispatchEvent(new Event("finish"));
    expect(wait()).toBeNull();
  });
});

describe("for everyone (IDY-3.4)", () => {
  test("idy_3_4_the_test_case_9_the_mark_is_hidden_and_the_text_is_said_once_in_the_language_of_the_browser", async () => {
    start(5000);
    await pass(400);
    const region = wait()?.querySelector('[role="status"]');
    expect(region?.textContent).toBe("");
    await pass(50);
    expect(region?.textContent).toBe("Abriendo Ceyx");
    expect(document.querySelectorAll('[role="status"]')).toHaveLength(1);
    expect(wait()?.querySelector('[data-part="mark"]')?.closest("[aria-hidden]")).not.toBeNull();
    expect(document.documentElement.lang).toBe("es");
    expect(document.documentElement.dataset["theme"]).toBe("dark");
  });

  test("idy_3_4_a_language_the_interface_has_not_is_english", async () => {
    start(5000, { languages: ["de"] });
    await pass(450);
    expect(wait()?.textContent.trim()).toBe("Opening Ceyx");
  });
});

describe("the Sign-in screen leaves (IDY-3.2)", () => {
  /** Starts Ceyx, waits for the Sign-in screen and presses its button. */
  async function leave(): Promise<string[]> {
    const left: string[] = [];
    start(0, { languages: ["en"], leave: (address) => left.push(address) });
    await pass(20);
    await vi.dynamicImportSettled();
    await pass(1000);
    document.querySelector<HTMLElement>("main button")?.click();
    return left;
  }

  /** The drawing of the mark of the hero. */
  function drawing(): string | null | undefined {
    return document.querySelector('[data-part="hero"] .ceyx-mark')?.getAttribute("data-file");
  }

  /** How many times the page says that it leaves. */
  function said(): number {
    return document.body.textContent.split("Going to the sign-in page").length - 1;
  }

  test("idy_3_2_idy_3_3_idy_3_4_after_400_ms_the_mark_of_the_hero_moves_and_nothing_is_over_the_screen", async () => {
    expect(await leave()).toEqual([signInAddress("/")]);
    await pass(399);
    expect(drawing()).toBe("whole");
    expect(said()).toBe(0);
    await pass(51);
    expect(drawing()).toBe("moving");
    expect(said()).toBe(1);
    await pass(5000);
    expect(drawing()).toBe("moving");
    expect(wait()).toBeNull();
  });

  test("idy_3_3_a_page_the_browser_brings_back_shows_the_mark_still", async () => {
    await leave();
    await pass(500);
    dispatchEvent(new Event("pageshow"));
    await pass(1);
    expect(drawing()).toBe("moving");
    const back = new Event("pageshow");
    Object.defineProperty(back, "persisted", { value: true });
    dispatchEvent(back);
    await pass(1);
    expect(drawing()).toBe("whole");
    await pass(1000);
    expect(drawing()).toBe("whole");
  });
});

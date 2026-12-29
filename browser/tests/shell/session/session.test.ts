// @vitest-environment jsdom
// The session warning of the root of the Shell (SGN-4.4, SGN-4.7, sign-in test cases 26 and 27):
// an alert dialog that takes the focus, with the time left as text (NAV-1.6) and "Continue";
// "Continue" before an idle end sends `GET /api/v1/capabilities` as an act and closes, before the
// longest life it goes to Sign-in with the place of the page. A page left open with its event
// stream sends nothing as an act (SGN-4.8, sign-in test case 25).
import "../../base_components/resize_observer";
import { cleanup, fireEvent, render, waitFor, within } from "@testing-library/svelte";
import { tick } from "svelte";
import { afterEach, describe, expect, test, vi } from "vitest";

import type { Ports, StreamMessage } from "../../../src/server_client";
import type { InstallationDocument } from "../../../src/server_client/calls/index";
import { Root, browserEnvironment, startShell } from "../../../src/shell";
import { Session } from "../../../src/shell/session";
import { catalogOf } from "../../../src/texts";

afterEach(() => {
  cleanup();
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

/** A request the double received: its address, method and the cause of `Ceyx-Request`. */
interface Sent {
  readonly url: string;
  readonly method: string;
  readonly cause: string | null;
}

/** A wait asked of the double, which ends when the test says so. */
interface Waiting {
  readonly milliseconds: number;
  readonly end: () => void;
}

/** The capabilities the double answers. */
const CAPABILITIES = {
  contract: "ceyx.capabilities",
  contract_version: "1.0.0",
};

/** The answer of a request without a session (SGN-4.5). */
const NOT_SIGNED_IN = {
  contract: "ceyx.error",
  contract_version: "1.0.0",
  code: "CYX_SIGN_REQUIRED",
  class: "not_signed_in",
  source: "ceyx",
  message: "Sign in to continue.",
  request_id: "01938f2a-5b6c-7d8e-9f01-23456789abcd",
};

/** Ports whose requests are recorded and whose waits and clock the test moves. */
class Double {
  readonly sent: Sent[] = [];
  readonly waits: Waiting[] = [];
  now = 0;
  /** Whether `GET /me` answers that the person is not signed in. */
  signedOut = false;
  readonly #events: ReadableStreamDefaultController<Uint8Array>[] = [];

  readonly ports: Ports = {
    fetch: (url, init) => {
      const headers = new Headers(init.headers);
      this.sent.push({ url, method: init.method ?? "GET", cause: headers.get("Ceyx-Request") });
      if (url === "/api/v1/events") {
        return Promise.resolve(this.#stream(init.signal ?? undefined));
      }
      if (url === "/api/v1/me" && this.signedOut) {
        return Promise.resolve(
          new Response(JSON.stringify(NOT_SIGNED_IN), {
            status: 401,
            headers: { "Content-Type": "application/json" },
          }),
        );
      }
      const document = url === "/installation" ? installation("en") : CAPABILITIES;
      return Promise.resolve(
        new Response(JSON.stringify(document), {
          status: 200,
          headers: { "Content-Type": "application/json" },
        }),
      );
    },
    now: () => 0,
    random: () => 0,
    wait: (milliseconds) =>
      new Promise((resolve) => {
        this.waits.push({ milliseconds, end: () => resolve() });
      }),
  };

  /** Sends `text` on the open event stream. */
  send(text: string): void {
    for (const controller of this.#events) {
      controller.enqueue(new TextEncoder().encode(text));
    }
  }

  /** Moves the clock by `milliseconds` and ends every wait asked. */
  async pass(milliseconds: number): Promise<void> {
    this.now += milliseconds;
    for (const waiting of this.waits.splice(0)) {
      waiting.end();
    }
    await settle();
  }

  /** An event stream that stays open until `signal` aborts. */
  #stream(signal: AbortSignal | undefined): Response {
    const body = new ReadableStream<Uint8Array>({
      start: (controller) => {
        this.#events.push(controller);
        signal?.addEventListener("abort", () => {
          this.#events.splice(this.#events.indexOf(controller), 1);
          controller.error(new DOMException("aborted", "AbortError"));
        });
      },
    });
    return new Response(body, { status: 200, headers: { "Content-Type": "text/event-stream" } });
  }
}

/** Lets the promises and the drawing of the page settle. */
async function settle(): Promise<void> {
  for (let round = 0; round < 5; round += 1) {
    await new Promise((resolve) => setTimeout(resolve, 0));
    await tick();
  }
}

/** The data of a `session_ending` of `secondsLeft` before `end`. */
function endingData(secondsLeft: number, end: "idle" | "longest"): string {
  return JSON.stringify({
    contract: "ceyx.event",
    contract_version: "1.0.0",
    id: "f1:0000000000000042",
    event: "session_ending",
    at: "2026-12-14T09:55:00Z",
    detail: { seconds_left: secondsLeft, end },
  });
}

/** The message of a `session_ending` of `secondsLeft` before `end`. */
function ending(secondsLeft: number, end: "idle" | "longest"): StreamMessage {
  return { id: "f1:0000000000000042", event: "session_ending", data: endingData(secondsLeft, end) };
}

/** The message of `session_ended`. */
const ENDED: StreamMessage = {
  id: "f1:0000000000000043",
  event: "session_ended",
  data: JSON.stringify({
    contract: "ceyx.event",
    contract_version: "1.0.0",
    id: "f1:0000000000000043",
    event: "session_ended",
    at: "2026-12-14T10:00:00Z",
  }),
};

/** An installation of 0.2.0 in `language`. */
function installation(language: "en" | "es"): InstallationDocument {
  return {
    contract: "ceyx.installation",
    contract_version: "1.0.0",
    development: false,
    language,
    locale: language === "es" ? "es-ES" : "en-US",
  };
}

/** The session part over `double`, at `place`, leaving with `leave`. */
function sessionOf(
  double: Double,
  leave: (address: string) => void = () => undefined,
  place = "/",
): Session {
  return new Session({ ports: double.ports, now: () => double.now, place: () => place, leave });
}

/** The root at `/` with `session`, in `language`. */
function drawRoot(session: Session, language: "en" | "es" = "en") {
  return render(Root, {
    props: {
      installation: installation(language),
      protocol: "h2",
      theme: "light",
      path: "/",
      catalog: catalogOf(language),
      onSignOut: () => undefined,
      session,
    },
  });
}

describe("the warning (SGN-4.7, sign-in test case 26)", () => {
  test("sgn_4_4_sgn_4_7_two_minutes_before_the_idle_end_an_alert_dialog_with_the_time_left_and_continue", async () => {
    const open = vi.fn<() => void>();
    vi.stubGlobal("open", open);
    const double = new Double();
    const session = sessionOf(double);
    const view = drawRoot(session);
    session.heard(ending(120, "idle"));
    await settle();
    const dialog = await view.findByRole("alertdialog", {
      name: "Your session ends in 2 minutes.",
    });
    const continueButton = within(dialog).getByRole("button", { name: "Continue" });
    expect(within(dialog).getAllByRole("button")).toEqual([continueButton]);
    await waitFor(() => expect(dialog.contains(document.activeElement)).toBe(true));
    expect(open).not.toHaveBeenCalled();
    expect(view.container.querySelector("iframe")).toBeNull();
  });

  test("sgn_4_7_without_a_warning_nothing_is_drawn_over_the_page", async () => {
    const double = new Double();
    const leave = vi.fn<(address: string) => void>();
    const session = sessionOf(double, leave);
    const view = drawRoot(session);
    await session.heard({ id: "f1:1", event: "session_ending", data: "{}" });
    await session.heard({
      id: "f1:2",
      event: "resync",
      data: ENDED.data.replace("session_ended", "resync"),
    });
    session.continue();
    await settle();
    expect(view.queryByRole("alertdialog")).toBeNull();
    expect(double.sent).toEqual([]);
    expect(leave).not.toHaveBeenCalled();
  });

  test("sgn_4_7_escape_does_not_close_the_warning", async () => {
    const session = sessionOf(new Double());
    const view = drawRoot(session);
    session.heard(ending(120, "idle"));
    const dialog = await view.findByRole("alertdialog");
    await fireEvent.keyDown(dialog, { key: "Escape" });
    await settle();
    expect(view.getByRole("alertdialog")).toBe(dialog);
  });

  test("sgn_4_7_the_warning_comes_from_session_ending_on_the_event_stream", async () => {
    const double = new Double();
    const session = sessionOf(double);
    const view = drawRoot(session);
    session.start();
    await settle();
    double.send(
      `id: f1:0000000000000042\nevent: session_ending\ndata: ${endingData(300, "idle")}\n\n`,
    );
    expect(
      await view.findByRole("alertdialog", { name: "Your session ends in 5 minutes." }),
    ).toBeTruthy();
    session.stop();
  });

  test("sgn_4_7_the_warning_is_in_the_interface_language", async () => {
    const session = sessionOf(new Double());
    const view = drawRoot(session, "es");
    session.heard(ending(30, "longest"));
    const dialog = await view.findByRole("alertdialog", {
      name: "Su sesión termina en 30 segundos.",
    });
    expect(within(dialog).getByRole("button", { name: "Continuar" })).toBeTruthy();
  });
});

describe("Continue (SGN-4.4, SGN-4.7, sign-in test case 27)", () => {
  test("sgn_4_4_sgn_4_7_before_an_idle_end_continue_asks_the_capabilities_as_an_act_and_closes", async () => {
    const double = new Double();
    const leave = vi.fn<(address: string) => void>();
    const session = sessionOf(double, leave);
    const view = drawRoot(session);
    session.heard(ending(120, "idle"));
    const dialog = await view.findByRole("alertdialog");
    await fireEvent.click(within(dialog).getByRole("button", { name: "Continue" }));
    await settle();
    expect(double.sent).toEqual([{ url: "/api/v1/capabilities", method: "GET", cause: "act" }]);
    await waitFor(() => {
      expect(view.queryByRole("alertdialog")).toBeNull();
    });
    expect(leave).not.toHaveBeenCalled();
    expect(within(view.getByRole("main")).getByRole("heading", { level: 1 }).textContent).toBe(
      "Home",
    );
  });

  test("sgn_4_7_before_the_longest_life_continue_goes_in_the_same_tab_to_sign_in_with_the_place", async () => {
    const double = new Double();
    const leave = vi.fn<(address: string) => void>();
    const open = vi.fn<() => void>();
    vi.stubGlobal("open", open);
    const session = sessionOf(double, leave, "/preferences?tab=sessions");
    const view = drawRoot(session);
    session.heard(ending(120, "longest"));
    const dialog = await view.findByRole("alertdialog");
    await fireEvent.click(within(dialog).getByRole("button", { name: "Continue" }));
    await settle();
    expect(leave).toHaveBeenCalledExactlyOnceWith("/signin?place=%2Fpreferences%3Ftab%3Dsessions");
    expect(double.sent).toEqual([]);
    expect(open).not.toHaveBeenCalled();
  });
});

describe("the time left follows the time (NAV-1.6)", () => {
  test("nav_1_6_the_text_follows_the_time_from_the_arrival_and_stays_at_0_until_session_ended", async () => {
    const double = new Double();
    double.now = 5000;
    const session = sessionOf(double);
    const view = drawRoot(session);
    session.heard(ending(61, "idle"));
    const dialog = await view.findByRole("alertdialog", { name: "Your session ends in 1 minute." });
    await double.pass(1000);
    expect(dialog.getAttribute("aria-labelledby")).not.toBeNull();
    expect(view.getByRole("alertdialog", { name: "Your session ends in 1 minute." })).toBe(dialog);
    await double.pass(1000);
    expect(view.getByRole("alertdialog", { name: "Your session ends in 59 seconds." })).toBe(
      dialog,
    );
    for (let second = 0; second < 70; second += 1) {
      await double.pass(1000);
    }
    expect(view.getByRole("alertdialog", { name: "Your session ends in 0 seconds." })).toBe(dialog);
    expect(double.waits).toEqual([]);
    session.heard(ENDED);
    await waitFor(() => {
      expect(view.queryByRole("alertdialog")).toBeNull();
    });
  });

  test("nav_1_6_a_new_session_ending_replaces_the_warning", async () => {
    const double = new Double();
    const session = sessionOf(double);
    const view = drawRoot(session);
    session.heard(ending(10, "idle"));
    await view.findByRole("alertdialog", { name: "Your session ends in 10 seconds." });
    await double.pass(3000);
    session.heard(ending(300, "longest"));
    await settle();
    expect(view.getAllByRole("alertdialog")).toHaveLength(1);
    expect(view.getByRole("alertdialog", { name: "Your session ends in 5 minutes." })).toBeTruthy();
    await double.pass(1000);
    expect(view.getByRole("alertdialog", { name: "Your session ends in 4 minutes." })).toBeTruthy();
  });

  test("nav_1_6_the_opening_is_the_only_announcement", async () => {
    const session = sessionOf(new Double());
    const view = drawRoot(session);
    session.heard(ending(30, "idle"));
    const dialog = await view.findByRole("alertdialog");
    expect(dialog.querySelector("[aria-live]")).toBeNull();
    expect(dialog.closest("[aria-live]")).toBeNull();
  });
});

describe("a page left open (SGN-4.8, sign-in test case 25)", () => {
  test("sgn_4_8_the_event_stream_and_an_unanswered_warning_send_no_act", async () => {
    const double = new Double();
    const session = sessionOf(double);
    const view = drawRoot(session);
    session.start();
    await settle();
    double.send(
      `id: f1:0000000000000042\nevent: session_ending\ndata: ${endingData(5, "idle")}\n\n`,
    );
    await view.findByRole("alertdialog");
    for (let second = 0; second < 10; second += 1) {
      await double.pass(1000);
    }
    double.send(`id: f1:0000000000000043\nevent: session_ended\ndata: ${ENDED.data}\n\n`);
    await waitFor(() => {
      expect(view.queryByRole("alertdialog")).toBeNull();
    });
    expect(double.sent.length).toBeGreaterThan(0);
    expect(
      double.sent.every((sent) => sent.url === "/api/v1/events" && sent.cause === "auto"),
    ).toBe(true);
    session.stop();
  });
});

describe("after sign-out (SGN-7.3)", () => {
  test("sgn_7_3_the_page_is_replaced_so_back_does_not_bring_it_back", () => {
    const replace = vi.fn<(address: string) => void>();
    const assign = vi.fn<(address: string) => void>();
    vi.stubGlobal("matchMedia", () => ({ matches: false }));
    vi.stubGlobal("location", { pathname: "/", replace, assign });
    browserEnvironment().leave("https://id.example.org/end");
    expect(replace).toHaveBeenCalledExactlyOnceWith("https://id.example.org/end");
    expect(assign).not.toHaveBeenCalled();
  });
});

describe("the start of the session part (SGN-4.7)", () => {
  test("sgn_4_7_idy_3_2_the_test_case_8_the_shell_opens_the_stream_draws_its_warning_and_leaves_with_no_logo", async () => {
    const double = new Double();
    const leave = vi.fn<(address: string) => void>();
    const stop = await startShell(document, document.body, {
      ports: double.ports,
      timeline: [{ entryType: "navigation", nextHopProtocol: "h2" }],
      system: { prefersDark: false, prefersMoreContrast: false },
      path: "/",
      leave,
    });
    await settle();
    expect(double.sent.map((sent) => [sent.url, sent.cause])).toEqual([
      ["/installation", null],
      ["/api/v1/me", "auto"],
      ["/api/v1/events", "auto"],
      ["/api/v1/capabilities", "auto"],
    ]);
    double.send(
      `id: f1:0000000000000042\nevent: session_ending\ndata: ${endingData(90, "longest")}\n\n`,
    );
    const dialog = await within(document.body).findByRole("alertdialog", {
      name: "Your session ends in 1 minute.",
    });
    await fireEvent.click(within(dialog).getByRole("button", { name: "Continue" }));
    expect(leave).toHaveBeenCalledExactlyOnceWith(
      `/signin?place=${encodeURIComponent(location.pathname + location.search)}`,
    );
    await double.pass(1_000);
    expect(document.querySelector('[data-file="moving"]')).toBeNull();
    stop();
    await double.pass(60_000);
    expect(double.sent).toHaveLength(4);
  });

  test("sgn_4_7_not_signed_in_there_is_no_session_to_warn_about_and_no_event_stream", async () => {
    const double = new Double();
    double.signedOut = true;
    const stop = await startShell(document, document.body, {
      ports: double.ports,
      timeline: [{ entryType: "navigation", nextHopProtocol: "h2" }],
      system: { prefersDark: false, prefersMoreContrast: false },
      path: "/",
      leave: () => undefined,
    });
    await settle();
    expect(double.sent.map((sent) => sent.url)).toEqual(["/installation", "/api/v1/me"]);
    expect(within(document.body).queryByRole("alertdialog")).toBeNull();
    stop();
  });
});

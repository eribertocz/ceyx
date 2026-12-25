// @vitest-environment jsdom
// The line of a server that is read-only (REL-6.3, REL-6.4), in the application started over the
// invented library: on every screen inside the frame, under the notice of development, said once
// by the polite live region, never closed and never with the focus; and not on Sign-in.
import { cleanup, screen, waitFor } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";

import "../../base_components/resize_observer";
import { errorAnswer } from "../../administration/library";
import { modeEvent } from "../screens/delivery";
import { ADMINISTRATOR, invented, start, stopAll, type Answers } from "../screens/application";

const LINE = "Ceyx is read-only now: nothing can be saved";

/** The line shown, if any. */
function line(): HTMLElement | null {
  return document.querySelector('[data-component="read-only"]');
}

/** What the live region says. */
function said(): string {
  return document.querySelector("[aria-live]")?.textContent?.trim() ?? "";
}

/** The stream of an application, whose messages the test sends. */
class Stream {
  readonly #sent = new TransformStream<Uint8Array, Uint8Array>();
  readonly #writer = this.#sent.writable.getWriter();

  /** Answers the event stream, and `more` before the application's own ports. */
  fetch(url: string): Promise<Response> | undefined {
    const headers = { "Content-Type": "text/event-stream" };
    return url === "/api/v1/events"
      ? Promise.resolve(new Response(this.#sent.readable, { status: 200, headers }))
      : undefined;
  }

  /** Sends `text`. */
  send(text: string): void {
    void this.#writer.write(new TextEncoder().encode(text));
  }
}

beforeEach(() => {
  vi.stubGlobal("innerWidth", 1440);
});

afterEach(() => {
  stopAll();
  cleanup();
  vi.unstubAllGlobals();
});

/** Starts the application at `address` with a stream the test holds. */
async function open(address: string, answers: Answers = ADMINISTRATOR): Promise<Stream> {
  const stream = new Stream();
  await start(invented(), address, answers, 1440, { fetch: (url) => stream.fetch(url) });
  await screen.findByRole("main");
  return stream;
}

describe("the line on the screens (REL-6.3)", () => {
  test.each(["/", "/?search=", "/folders", "/trash", "/admin/people", "/activity", "/preferences"])(
    "rel_6_3_the_line_is_shown_and_said_once_at_%s_and_goes_by_itself",
    async (address) => {
      const stream = await open(address);
      await screen.findByRole("heading", { level: 1 });
      expect(line()).toBeNull();
      stream.send(modeEvent(true));
      await waitFor(() => expect(line()?.textContent?.trim()).toBe(LINE));
      expect(line()?.querySelector("[data-icon]")?.getAttribute("data-icon")).toBe("lock");
      expect(line()?.getAttribute("data-tone")).toBe("warning");
      expect(line()?.querySelector("button, a, [tabindex]")).toBeNull();
      expect(line()?.closest("[aria-live]")).toBeNull();
      expect(document.querySelectorAll("[aria-live]")).toHaveLength(1);
      await waitFor(() => expect(said()).toBe(LINE));
      expect(screen.getByRole("banner").contains(document.activeElement)).toBe(false);
      stream.send(modeEvent(false));
      await waitFor(() => expect(line()).toBeNull());
    },
  );

  test("rel_6_3_it_is_under_the_notice_of_development_in_the_banner", async () => {
    const answers = { ...ADMINISTRATOR, installation: { development: true } };
    const stream = await open("/", answers);
    stream.send(modeEvent(true));
    await waitFor(() => expect(line()).not.toBeNull());
    const notice = screen.getByText("Development mode: not for real use");
    const banner = screen.getByRole("banner");
    expect(banner.contains(notice) && banner.contains(line())).toBe(true);
    expect(notice.compareDocumentPosition(line() as Node)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
  });

  test("rel_6_4_an_act_refused_with_the_code_shows_it_at_once", async () => {
    const stream = new Stream();
    await start(invented(), "/", ADMINISTRATOR, 1440, {
      fetch: (url, init) =>
        url === "/api/v1/me" && init.method === "PATCH"
          ? Promise.resolve(errorAnswer("CYX_STO_READ_ONLY", "unavailable", 503, 60))
          : stream.fetch(url),
    });
    const star = await screen.findByRole("button", { name: /favorites/u });
    expect(line()).toBeNull();
    star.click();
    await waitFor(() => expect(line()).not.toBeNull());
  });
});

// @vitest-environment jsdom
// The start of the Shell with the person's preferences (DSG-9.2, NAV-14.4): `GET /me` gives the
// language, the theme and the density of the document; a change of language in Preferences
// redraws every text in the new language, without a reload, and is saved with `PATCH /me`.
import { cleanup, fireEvent, waitFor, within } from "@testing-library/svelte";
import { afterEach, describe, expect, test, vi } from "vitest";

import "../../base_components/resize_observer";
import type { Ports } from "../../../src/server_client";
import { CAPABILITIES } from "../../../src/server_client/test_server/data";
import { startShell } from "../../../src/shell";
import { catalogOf } from "../../../src/texts";
import { INSTALLATION, SESSIONS } from "./screen";

/** What removes each Shell a test started. */
const stops: (() => void)[] = [];

afterEach(() => {
  for (const stop of stops.splice(0)) {
    stop();
  }
  cleanup();
  document.body.replaceChildren();
  document.documentElement.removeAttribute("lang");
  vi.unstubAllGlobals();
});

/** An answer of 200 with the JSON `body`. */
function answer(body: unknown): Response {
  return new Response(JSON.stringify(body), {
    status: 200,
    headers: { "Content-Type": "application/json" },
  });
}

/** The person's record sent with `preferences`. */
function person(preferences: Record<string, unknown>) {
  return {
    contract: "ceyx.person",
    contract_version: "1.0.0",
    id: { issuer: "https://identity.example.invalid", subject: "person-1" },
    last_sign_in: "2026-12-01",
    name: "Mariana Rojas",
    preferences,
  };
}

/** The error answer of a refused preference (CON-19.6). */
const REFUSED = {
  contract: "ceyx.error",
  contract_version: "1.0.0",
  code: "CYX_PERSON_PREFERENCE_INVALID",
  class: "invalid_document",
  source: "ceyx",
  message: "This preference value is not accepted.",
  request_id: "0193f1a2-7c4e-7a1b-9c2d-3e4f5a6b7c8d",
};

/**
 * Ports answering the reads of 0.2.0 with `preferences`, keeping each request in `sent`,
 * refusing every change when `refuse` is set and answering the capabilities when `offered` is.
 */
function ports(
  preferences: Record<string, unknown>,
  sent: string[],
  { refuse = false, offered = false }: { refuse?: boolean; offered?: boolean } = {},
): Ports {
  return {
    fetch: (url, init) => {
      const method = init.method ?? "GET";
      sent.push(`${method} ${url}`);
      if (url === "/installation") {
        return Promise.resolve(answer(INSTALLATION));
      }
      if (url === "/api/v1/me" && method === "PATCH" && refuse) {
        return Promise.resolve(
          new Response(JSON.stringify(REFUSED), {
            status: 400,
            headers: { "Content-Type": "application/json" },
          }),
        );
      }
      if (url === "/api/v1/me") {
        return Promise.resolve(
          answer(person(method === "PATCH" ? { language: "en" } : preferences)),
        );
      }
      if (url === "/api/v1/capabilities" && offered) {
        return Promise.resolve(answer(CAPABILITIES));
      }
      if (url.startsWith("/api/v1/me/sessions/") && method === "DELETE") {
        return Promise.resolve(new Response(null, { status: 204 }));
      }
      if (url === "/api/v1/me/sessions") {
        return Promise.resolve(
          answer({ contract: "ceyx.sessions", contract_version: "1.0.0", sessions: SESSIONS }),
        );
      }
      return Promise.reject(new TypeError("offline"));
    },
    now: () => 0,
    random: () => 0,
    wait: () => new Promise(() => undefined),
  };
}

/** Starts the Shell at `path` over `given`. */
async function start(path: string, given: Ports): Promise<void> {
  stops.push(
    await startShell(document, document.body, {
      ports: given,
      timeline: [{ entryType: "navigation", nextHopProtocol: "h2" }],
      system: { prefersDark: false, prefersMoreContrast: false },
      path,
      leave: () => undefined,
    }),
  );
}

describe("the interface language is the person's (DSG-9.2)", () => {
  test("dsg_9_2_the_shell_reads_me_and_draws_in_the_persons_language_theme_and_density", async () => {
    const sent: string[] = [];
    await start("/", ports({ language: "es", theme: "dark", density: "compact" }, sent));
    const root = document.documentElement;
    expect([root.lang, root.dataset["theme"], root.dataset["density"]]).toEqual([
      "es",
      "dark",
      "compact",
    ]);
    const heading = await within(document.body).findByRole("heading", { level: 1 });
    expect(heading.textContent?.trim()).toBe(catalogOf("es").texts["home.question"]);
    expect(sent.slice(0, 2)).toEqual(["GET /installation", "GET /api/v1/me"]);
  });

  test("dsg_9_2_without_a_record_the_installation_language_and_no_preferences_screen", async () => {
    const sent: string[] = [];
    const given = ports({}, sent);
    await start("/preferences", {
      ...given,
      fetch: (url, init) =>
        url === "/api/v1/me" ? Promise.reject(new TypeError("offline")) : given.fetch(url, init),
    });
    expect(document.documentElement.lang).toBe("en");
    await vi.dynamicImportSettled();
    expect(within(document.body).queryByRole("heading", { level: 1 })).toBeNull();
  });

  test("dsg_9_2_a_change_of_language_in_preferences_applies_without_a_reload", async () => {
    const sent: string[] = [];
    await start("/preferences", ports({ language: "es" }, sent));
    const body = document.body;
    const main = within(body).getByRole("main");
    const heading = await within(main).findByRole("heading", { level: 1 });
    expect(heading.textContent).toBe("Preferencias");
    await fireEvent.click(within(main).getByText("English"));
    await waitFor(() => {
      expect(document.documentElement.lang).toBe("en");
    });
    expect(within(body).getByRole("main")).toBe(main);
    expect(within(main).getByRole("heading", { level: 1 }).textContent).toBe("Preferences");
    expect(within(body).getByText(catalogOf("en").texts["frame.skip_link"])).toBeTruthy();
    await waitFor(() => {
      expect(sent).toContain("PATCH /api/v1/me");
    });
    await waitFor(() => {
      expect(main.querySelector('[aria-live="polite"]')?.textContent?.trim()).toBe("Saved");
    });
  });

  test("uxq_1_3_the_option_pressed_answers_first_and_the_page_changes_after_it", async () => {
    await start("/preferences", ports({ language: "es" }, []));
    const main = within(document.body).getByRole("main");
    const option = await within(main).findByRole<HTMLInputElement>("radio", { name: "English" });
    await fireEvent.click(option);
    expect(option.checked).toBe(true);
    expect(document.documentElement.lang).toBe("es");
    await waitFor(() => {
      expect(document.documentElement.lang).toBe("en");
    });
  });

  test("dsg_9_2_a_refused_change_of_language_is_undone_in_the_document", async () => {
    const sent: string[] = [];
    await start("/preferences", ports({ language: "es" }, sent, { refuse: true }));
    const main = within(document.body).getByRole("main");
    await fireEvent.click(await within(main).findByText("English"));
    await waitFor(() => {
      expect(
        within(main).getAllByText(catalogOf("es").texts["error.person_preference_invalid.title"]),
      ).toHaveLength(2);
    });
    expect(document.documentElement.lang).toBe("es");
  });

  test("dsg_9_2_a_session_is_ended_through_the_server", async () => {
    const sent: string[] = [];
    await start("/preferences", ports({}, sent, { offered: true }));
    const main = within(document.body).getByRole("main");
    const [end] = await within(main).findAllByRole("button", { name: "End session" });
    if (end !== undefined) {
      await fireEvent.click(end);
    }
    await waitFor(() => {
      expect(sent).toContain(`DELETE /api/v1/me/sessions/${"b".repeat(64)}`);
    });
    expect(sent).toContain("GET /api/v1/capabilities");
  });
});

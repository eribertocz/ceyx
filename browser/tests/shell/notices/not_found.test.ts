// @vitest-environment jsdom
// The notice screen "Not found" (NAV-1.3, NAV-1.7): one screen, with one text, for an address of
// no screen and for an item that is not found (navigation-library test case 1), with the Link "Go
// to Home"; and a link of the frame opened without loading the page (NAV-16.1).
import { cleanup, fireEvent, render, waitFor, within } from "@testing-library/svelte";
import { afterEach, describe, expect, test } from "vitest";

import "../../base_components/resize_observer";
import type { Ports } from "../../../src/server_client";
import type { InstallationDocument } from "../../../src/server_client/calls/index";
import { testServerPorts } from "../../../src/server_client/test_server/index";
import { browserHistory } from "../../../src/router";
import { Root, startShell } from "../../../src/shell";
import { catalogOf } from "../../../src/texts";

/** What removes each Shell a test started. */
const stops: (() => void)[] = [];

afterEach(() => {
  for (const stop of stops.splice(0)) {
    stop();
  }
  cleanup();
  document.body.replaceChildren();
});

/** The installation of 0.2.0 without brand. */
const INSTALLATION: InstallationDocument = {
  contract: "ceyx.installation",
  contract_version: "1.0.0",
  development: false,
  language: "en",
  locale: "en-US",
};

/** The root at `path`, in `language`, with what the router read it shows when given. */
function drawRoot(path: string, language: "en" | "es" = "en", notFound = false) {
  return render(Root, {
    props: {
      installation: INSTALLATION,
      protocol: "h2",
      theme: "light",
      path,
      catalog: catalogOf(language),
      onSignOut: () => undefined,
      ...(notFound ? { shown: { kind: "not-found" } as const } : {}),
    },
  });
}

/** The texts of the `main` of `view`: its heading, its line and its link. */
function mainOf(view: ReturnType<typeof drawRoot>) {
  const main = within(view.getByRole("main"));
  return {
    heading: main.getByRole("heading", { level: 1 }).textContent,
    link: main.getByRole("link").textContent.trim(),
    href: main.getByRole("link").getAttribute("href"),
  };
}

describe("the notice screen Not found (NAV-1.3)", () => {
  test("nav_1_3_an_address_of_no_screen_draws_not_found_with_go_to_home", () => {
    expect(mainOf(drawRoot("/d/sales"))).toEqual({
      heading: "This page does not exist.",
      link: "Go to Home",
      href: "/",
    });
    expect(drawRoot("/nada", "es").getAllByText("Vuelva al inicio.").length).toBe(1);
  });

  test("nav_1_3_nav_16_1_an_item_not_found_draws_the_same_screen_as_an_address_of_none", () => {
    const missing = mainOf(drawRoot("/folders/f9", "en", true));
    cleanup();
    expect(missing).toEqual(mainOf(drawRoot("/d/sales")));
  });

  test("nav_16_1_an_address_of_0_3_0_draws_no_screen_until_its_row", () => {
    const view = drawRoot("/folders");
    expect(within(view.getByRole("main")).queryByRole("heading")).toBeNull();
  });
});

/** The ports of the test server, keeping the method and the address of each request in `sent`. */
function recorded(sent: string[]): Ports {
  const ports = testServerPorts();
  return {
    ...ports,
    fetch: (url, init) => {
      sent.push(`${init.method ?? "GET"} ${url}`);
      return ports.fetch(url, init);
    },
  };
}

/** Starts the Shell at `path` and `query` over the test server, keeping its requests in `sent`. */
async function startAt(path: string, sent: string[], query?: string): Promise<void> {
  stops.push(
    await startShell(document, document.body, {
      ports: recorded(sent),
      timeline: [{ entryType: "navigation", nextHopProtocol: "h2" }],
      system: { prefersDark: false, prefersMoreContrast: false },
      path,
      ...(query === undefined ? {} : { query }),
      leave: () => undefined,
    }),
  );
}

/** Waits until the `h1` of the page is "Not found". */
async function notFoundDrawn(): Promise<void> {
  await waitFor(() => {
    expect(within(document.body).getByRole("heading", { level: 1 }).textContent).toBe(
      "This page does not exist.",
    );
  });
}

describe("the Shell follows the addresses (NAV-1.7, NAV-16.1)", () => {
  test("nav_16_1_the_shell_at_a_folder_that_is_not_found_draws_not_found", async () => {
    const sent: string[] = [];
    await startAt("/folders/f9", sent);
    await notFoundDrawn();
    expect(sent).toContain("GET /api/v1/folders/f9");
  });

  test("nav_16_1_nav_16_3_the_shell_at_the_place_of_an_entry_not_found_draws_not_found", async () => {
    const sent: string[] = [];
    await startAt("/folders/f_preview_finance", sent, "?item=d_missing");
    await notFoundDrawn();
    expect(sent).toContain("GET /api/v1/entries/d_missing");
  });

  test("nav_16_1_the_shell_at_the_trash_bin_without_delete_draws_not_found", async () => {
    const sent: string[] = [];
    await startAt("/trash", sent);
    await notFoundDrawn();
    expect(sent).toContain("GET /api/v1/capabilities");
  });

  test("uxq_1_6_the_trash_bin_says_that_the_capabilities_could_not_be_read_and_retries", async () => {
    const ports = testServerPorts();
    let isLost = true;
    stops.push(
      await startShell(document, document.body, {
        ports: {
          ...ports,
          wait: () => new Promise((done) => setTimeout(done, 0)),
          fetch: (url, init) =>
            isLost && url.endsWith("/capabilities")
              ? Promise.reject(new TypeError("offline"))
              : ports.fetch(url, init),
        },
        timeline: [{ entryType: "navigation", nextHopProtocol: "h2" }],
        system: { prefersDark: false, prefersMoreContrast: false },
        path: "/trash",
        leave: () => undefined,
      }),
    );
    const retry = await within(document.body).findByRole("button", { name: "Retry" });
    expect(within(document.body).queryByText("This page does not exist.")).toBeNull();
    isLost = false;
    await fireEvent.click(retry);
    await notFoundDrawn();
    expect(document.body.textContent).toContain("This page does not exist.");
  });

  test("nav_16_1_a_read_answered_after_the_shell_stopped_changes_nothing", async () => {
    const ports = testServerPorts();
    let answerFolder: () => void = () => undefined;
    const folderAsked = new Promise<void>((asked) => {
      answerFolder = asked;
    });
    let answered: Promise<Response> | undefined;
    const stop = await startShell(document, document.body, {
      ports: {
        ...ports,
        fetch: (url, init) => {
          if (!url.includes("/folders/")) {
            return ports.fetch(url, init);
          }
          answered = folderAsked.then(() => ports.fetch(url, init));
          return answered;
        },
      },
      timeline: [{ entryType: "navigation", nextHopProtocol: "h2" }],
      system: { prefersDark: false, prefersMoreContrast: false },
      path: "/folders/f9",
      leave: () => undefined,
    });
    stop();
    answerFolder();
    await answered;
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(document.body.querySelector("h1")).toBeNull();
  });

  test("nav_1_7_a_shell_started_at_another_path_than_its_page_keeps_its_address_in_memory", async () => {
    stops.push(
      await startShell(document, document.body, {
        ports: testServerPorts(),
        timeline: [{ entryType: "navigation", nextHopProtocol: "h2" }],
        system: { prefersDark: false, prefersMoreContrast: false },
        path: "/nothing-here",
        history: browserHistory(),
        leave: () => undefined,
      }),
    );
    await notFoundDrawn();
    expect(location.pathname).toBe("/");
  });

  test("nav_1_7_a_shell_at_the_path_of_its_page_follows_the_history_api", async () => {
    history.replaceState(null, "", "/d/sales");
    stops.push(
      await startShell(document, document.body, {
        ports: { ...testServerPorts(), wait: () => new Promise((done) => setTimeout(done, 0)) },
        timeline: [{ entryType: "navigation", nextHopProtocol: "h2" }],
        system: { prefersDark: false, prefersMoreContrast: false },
        path: "/d/sales",
        history: browserHistory(),
        leave: () => undefined,
      }),
    );
    await notFoundDrawn();
    const main = within(document.body.querySelector("main") ?? document.body);
    await fireEvent.click(main.getByRole("link", { name: "Go to Home" }));
    await waitFor(() => {
      expect(location.pathname).toBe("/");
    });
  });

  test("nav_1_7_go_to_home_opens_home_without_loading_the_page", async () => {
    const left: string[] = [];
    stops.push(
      await startShell(document, document.body, {
        ports: { ...testServerPorts(), wait: () => new Promise((done) => setTimeout(done, 0)) },
        timeline: [{ entryType: "navigation", nextHopProtocol: "h2" }],
        system: { prefersDark: false, prefersMoreContrast: false },
        path: "/nothing-here",
        leave: (address) => left.push(address),
      }),
    );
    const main = within(document.body.querySelector("main") ?? document.body);
    const link = await main.findByRole("link", { name: "Go to Home" });
    expect(await fireEvent.click(link)).toBe(false);
    await waitFor(() => {
      expect(main.getByRole("heading", { level: 1 }).textContent?.trim()).toBe(
        "What do you want to find?",
      );
    });
    expect(left).toEqual([]);
  });
});

// @vitest-environment jsdom
// The reload offer (ADM-11.2, ADM-8.13; administration-upgrade test case 2): an answer with
// another `Ceyx-Version` shows the warning once, "Reload" reloads the same address, the page never
// reloads by itself, and only a third version shows it again.
import { cleanup, fireEvent, render, within } from "@testing-library/svelte";
import { flushSync } from "svelte";
import { afterEach, describe, expect, test, vi } from "vitest";

import "../../base_components/resize_observer";
import type { Ports } from "../../../src/server_client";
import { versionHeardPorts } from "../../../src/server_client";
import { startShell } from "../../../src/shell";
import { APPLICATION_VERSION, ReloadNotice, ReloadOffer } from "../../../src/shell/reload";

afterEach(() => {
  cleanup();
  document.body.replaceChildren();
});

/** Ports of a signed-in person whose every answer carries the `Ceyx-Version` `version`. */
function versionedPorts(version: string): Ports {
  const documents: Record<string, unknown> = {
    "/installation": {
      contract: "ceyx.installation",
      contract_version: "1.0.0",
      development: false,
      language: "en",
      locale: "en-US",
    },
  };
  return {
    fetch: (url) => {
      if (url === "/api/v1/events") {
        return new Promise<Response>(() => undefined);
      }
      const document = documents[url] ?? {
        contract: "ceyx.capabilities",
        contract_version: "1.0.0",
      };
      return Promise.resolve(
        new Response(JSON.stringify(document), {
          status: 200,
          headers: { "Content-Type": "application/json", "Ceyx-Version": version },
        }),
      );
    },
    random: () => 0,
    now: () => 0,
    wait: () => new Promise<void>(() => undefined),
  };
}

describe("the reload offer (ADM-11.2)", () => {
  test("adm_11_2_the_application_knows_its_own_version_built_in", () => {
    expect(APPLICATION_VERSION).toMatch(/^\d+\.\d+\.\d+$/u);
  });

  test("adm_11_2_case_2_another_version_shows_the_offer_once_and_a_third_shows_it_again", () => {
    const reloads: string[] = [];
    const offer = new ReloadOffer("0.2.0", () => reloads.push("reload"));
    offer.heard("0.2.0");
    expect(offer.shown).toBe(false);
    offer.heard("0.3.0");
    expect(offer.shown).toBe(true);
    offer.close();
    offer.heard("0.3.0");
    expect(offer.shown).toBe(false);
    offer.heard("0.1.0");
    expect(offer.shown).toBe(true);
    expect(reloads).toEqual([]);
    offer.reload();
    expect(reloads).toEqual(["reload"]);
  });

  test("adm_11_2_every_answer_tells_the_offer_the_version_it_carries_also_a_failure", async () => {
    const heard: string[] = [];
    const ports: Ports = {
      fetch: () =>
        Promise.resolve(new Response(null, { status: 404, headers: { "Ceyx-Version": "0.3.0" } })),
      wait: () => Promise.resolve(),
      random: () => 0,
      now: () => 0,
    };
    await versionHeardPorts(ports, (version) => heard.push(version)).fetch("/api/v1/me", {});
    expect(heard).toEqual(["0.3.0"]);
  });

  test("adm_8_13_the_notice_draws_the_warning_and_its_reload_button", async () => {
    const reloads: string[] = [];
    const offer = new ReloadOffer("0.2.0", () => reloads.push("reload"));
    const view = render(ReloadNotice, { props: { offer } });
    expect(view.container.querySelector("[data-component='reload']")).toBeNull();
    offer.heard("0.3.0");
    flushSync();
    const drawn = within(view.container);
    expect(
      drawn.getByText("A new version of Ceyx is available. Reload the page to use it."),
    ).toBeTruthy();
    await fireEvent.click(drawn.getByRole("button", { name: "Reload" }));
    expect(reloads).toEqual(["reload"]);
    await fireEvent.click(drawn.getByRole("button", { name: "Close" }));
    flushSync();
    expect(view.container.querySelector("[data-component='reload']")).toBeNull();
  });

  test("adm_11_2_the_shell_offers_to_reload_the_same_address_when_the_server_is_another_version", async () => {
    const leave = vi.fn<(address: string) => void>();
    const stop = await startShell(document, document.body, {
      ports: versionedPorts("99.0.0"),
      timeline: [{ entryType: "navigation", nextHopProtocol: "h2" }],
      system: { prefersDark: false, prefersMoreContrast: false },
      path: "/",
      leave,
    });
    const reload = await within(document.body).findByRole("button", { name: "Reload" });
    await fireEvent.click(reload);
    expect(leave).toHaveBeenCalledExactlyOnceWith(
      location.pathname + location.search + location.hash,
    );
    stop();
  });
});

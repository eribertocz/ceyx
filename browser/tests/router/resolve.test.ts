// What an address shows (NAV-1.3, NAV-16.1, NAV-16.3), read from the invented data of the test
// server: "Not found" for a folder the person may not view, one in the trash bin and one that does
// not exist (navigation-library test case 1); `/trash` for a Reader (test case 2); and the place of
// a pinned dashboard, its address and the read of its entry (test case 5, its address and its read).
import { describe, expect, test } from "vitest";

import { parseIdentifier, type Identifier } from "../../src/contracts";
import {
  type AddressReads,
  addressOf,
  hrefOf,
  placeOfEntry,
  placeOfFolder,
  shownAt,
} from "../../src/router";
import type { Ports } from "../../src/server_client";
import { ServerCalls } from "../../src/server_client/calls/index";
import { testServerPorts } from "../../src/server_client/test_server/index";

/** The identifier `text`, which the test expects to be one. */
function id(text: string): Identifier {
  const parsed = parseIdentifier(text);
  if (parsed === undefined) {
    throw new Error(`${text} is not an identifier`);
  }
  return parsed;
}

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

/** The reads of an address over `ports`, with the actions `may`. */
function readsOf(ports: Ports, may: readonly string[] = []): AddressReads {
  const library = new ServerCalls(ports).library();
  return {
    folder: (folder, signal) => library.folder(folder, "act", signal),
    entry: (entry, signal) => library.entry(entry, "act", signal),
    may: () => Promise.resolve({ kind: "document", value: may }),
  };
}

describe("what an address shows (NAV-16.1, NAV-1.3)", () => {
  test("nav_16_1_nav_1_3_test_case_1_one_not_found_for_a_folder_hidden_trashed_or_missing", async () => {
    const reads = readsOf(testServerPorts());
    const shown = await Promise.all(
      ["/folders/f_hidden", "/folders/f_trashed", "/folders/f9"].map((path) =>
        shownAt(addressOf(path), reads),
      ),
    );
    expect(shown).toEqual([{ kind: "not-found" }, { kind: "not-found" }, { kind: "not-found" }]);
  });

  test("nav_16_1_test_case_2_a_reader_opens_the_trash_bin", async () => {
    const reader = await shownAt(addressOf("/trash"), readsOf(testServerPorts(), ["view"]));
    expect(reader).toEqual({ kind: "not-found" });
    const author = await shownAt(addressOf("/trash"), readsOf(testServerPorts(), ["delete"]));
    expect(author).toEqual({ kind: "screen", address: { screen: "trash" } });
  });

  test("nav_16_1_a_folder_the_person_may_view_shows_folders_with_it_read", async () => {
    const shown = await shownAt(
      addressOf("/folders/f_preview_finance"),
      readsOf(testServerPorts()),
    );
    expect(shown.kind === "screen" ? shown.folder?.name : shown.kind).toBe("Finance");
  });

  test("nav_1_3_an_address_of_no_screen_reads_nothing", async () => {
    const sent: string[] = [];
    expect(await shownAt(addressOf("/d/sales"), readsOf(recorded(sent)))).toEqual({
      kind: "not-found",
    });
    expect(await shownAt(addressOf("/folders"), readsOf(recorded(sent)))).toEqual({
      kind: "screen",
      address: { screen: "folders" },
    });
    expect(sent).toEqual([]);
  });

  test("nav_16_1_a_read_that_fails_otherwise_is_shown_failed_in_its_place", async () => {
    const offline: Ports = {
      ...testServerPorts(),
      fetch: () => Promise.reject(new TypeError("offline")),
    };
    const shown = await shownAt(addressOf("/folders/f_preview_finance"), readsOf(offline));
    expect(shown.kind === "failed" ? shown.failure : shown.kind).toEqual({ kind: "unreachable" });
  });
});

describe("what an entry leads to in 0.3.0 (NAV-16.3)", () => {
  test("nav_16_3_a_place_whose_entry_cannot_be_read_is_shown_failed", async () => {
    const ports = testServerPorts();
    const entryOffline: Ports = {
      ...ports,
      fetch: (url, init) =>
        url.includes("/entries/")
          ? Promise.reject(new TypeError("offline"))
          : ports.fetch(url, init),
    };
    const place = addressOf("/folders/f_preview_finance", "?item=d_preview_budget");
    const shown = await shownAt(place, readsOf(entryOffline));
    expect(shown.kind === "failed" ? shown.failure : shown.kind).toEqual({ kind: "unreachable" });
  });

  test("nav_16_3_test_case_5_a_pinned_dashboard_leads_to_its_place_which_reads_its_entry", async () => {
    const place = placeOfEntry({ id: id("d_preview_budget"), folder: id("f_preview_finance") });
    expect(place === undefined ? undefined : hrefOf(place)).toBe(
      "/folders/f_preview_finance?item=d_preview_budget",
    );
    const sent: string[] = [];
    const shown = place === undefined ? undefined : await shownAt(place, readsOf(recorded(sent)));
    expect(sent).toContain("GET /api/v1/entries/d_preview_budget");
    expect(shown?.kind === "screen" ? [shown.folder?.name, shown.entry?.name] : shown).toEqual([
      "Finance",
      "Budget review",
    ]);
  });

  test("nav_16_3_a_favorite_or_pinned_folder_leads_to_its_folder", () => {
    expect(hrefOf(placeOfFolder(id("f_sales")))).toBe("/folders/f_sales");
  });

  test("nav_16_3_nothing_leads_to_a_screen_that_does_not_exist", async () => {
    expect(placeOfEntry({ id: id("d_loose") })).toBeUndefined();
    const elsewhere = addressOf("/folders/f_preview_company", "?item=d_preview_budget");
    expect(await shownAt(elsewhere, readsOf(testServerPorts()))).toEqual({ kind: "not-found" });
    const missing = addressOf("/folders/f_preview_finance", "?item=d_missing");
    expect(await shownAt(missing, readsOf(testServerPorts()))).toEqual({ kind: "not-found" });
  });
});

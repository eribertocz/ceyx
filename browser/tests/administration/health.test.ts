// @vitest-environment jsdom
// The area Health of Administration (NAV-15.8, NAV-15.9, ADM-3.12): its cards, their fields, texts
// and icons, the servers whose configuration differs, the damage found, and its reading.
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, describe, expect, test } from "vitest";

import { Administration, type AdministrationPorts } from "../../src/administration";
import { hrefOf } from "../../src/router";
import { healthOf, server } from "./administration";
import { Library, type Sent } from "./library";
import { TestPorts } from "./ports.svelte";

afterEach(() => {
  cleanup();
});

/** Draws Health over `health`, `width` px wide; the library that answers it. */
function draw(health: Sent = healthOf(), width = 1440, prepare?: (library: Library) => void) {
  globalThis.innerWidth = width;
  const library = new Library([]);
  library.installation.health = health;
  prepare?.(library);
  const ports: AdministrationPorts = {
    ...new TestPorts(library).ports,
    areas: ["health"],
    areaHref: (area) => hrefOf({ screen: "administration", area }),
    now: () => Date.UTC(2026, 11, 18, 10),
  };
  render(Administration, { props: { ports, area: "health" } });
  return library;
}

/** The card titled `title`, once it is read. */
async function card(title: string): Promise<HTMLElement> {
  await screen.findByText("Reachable").catch(() => screen.findAllByText("Unreachable"));
  return screen.getByRole("article", { name: title });
}

/** The value of the line `label` of `within_`. */
function line(within_: HTMLElement, label: string): string | undefined {
  return within(within_).getByText(label).nextElementSibling?.textContent?.trim();
}

/** The icon and the tone beside the text `text` in `within_`. */
function stateOf(within_: HTMLElement, text: string): (string | null | undefined)[] {
  const state = within(within_)
    .getAllByText(text)
    .map((each) => each.closest("[data-tone]"))
    .find((each) => each !== null);
  return [
    state?.querySelector("[data-icon]")?.getAttribute("data-icon"),
    state?.getAttribute("data-tone"),
  ];
}

describe("the cards of Health (NAV-15.8, ADM-3.12)", () => {
  test("nav_15_8_adm_3_12_every_card_in_its_order_with_every_field", async () => {
    draw();
    const provider = await card("Identity provider");
    expect(
      screen.getAllByRole("article").map((each) => each.getAttribute("aria-labelledby")),
    ).toEqual(screen.getAllByRole("heading", { level: 3 }).map((each) => each.id));
    expect(
      screen.getAllByRole("heading", { level: 3 }).map((each) => each.textContent?.trim()),
    ).toEqual([
      "Identity provider",
      "Storage",
      "Servers alive",
      "Feeds",
      "Index",
      "Damage found",
      "Limits of use",
    ]);
    expect(stateOf(provider, "Reachable")).toEqual(["circle-check", "positive"]);
    expect(line(provider, "Last checked")).toContain("12/18/2026");
    const storage = await card("Storage");
    expect(stateOf(storage, "Writable")).toEqual(["circle-check", "positive"]);
    expect(line(storage, "Last proof of writing")).toContain("12/18/2026");
    expect(line(storage, "Clock offset")).toBe("1 second");
    expect(line(await card("Feeds"), "Age of the last round")).toBe("2 seconds");
    const index = await card("Index");
    expect([line(index, "Entries"), line(index, "Memory")]).toEqual(["1,250", "18.9 MB"]);
    const limits = await card("Limits of use");
    expect([line(limits, "Requests per minute"), line(limits, "Servers that share it")]).toEqual([
      "600",
      "1",
    ]);
    const damage = await card("Damage found");
    expect(stateOf(damage, "No damage found.")).toEqual(["circle-check", "positive"]);
    expect(within(damage).queryByRole("table")).toBeNull();
    const servers = within(await card("Servers alive")).getByRole("table", {
      name: "Servers alive",
    });
    expect(
      within(servers)
        .getAllByRole("columnheader")
        .map((each) => each.textContent?.trim()),
    ).toEqual(["Name", "Version", "Configuration", "Last sign of life"]);
    expect(servers.textContent).toContain("d4".repeat(32));
    expect(servers.textContent).not.toContain("Its configuration differs");
  });

  test("nav_15_8_the_test_case_8_the_server_whose_configuration_differs_is_marked", async () => {
    const servers = [
      server("ceyx-a", "d4"),
      server("ceyx-b", "e5"),
      server("ceyx-c", "d4"),
      server("ceyx-old", "f6", "0.2.0"),
    ];
    for (const width of [1440, 390]) {
      draw(healthOf({ configurations_differ: true, servers }), width);
      const table = within(await card("Servers alive")).getByRole("table");
      const marks = within(table).getAllByText("Its configuration differs");
      expect(marks.map((each) => each.closest("[role='row']")?.textContent)).toEqual([
        expect.stringContaining("ceyx-b"),
      ]);
      expect(stateOf(table, "Its configuration differs")).toEqual([
        "triangle-exclamation-point",
        "warning",
      ]);
      // On the phone the mark is on the second line, beside the version.
      const mark = marks[0]?.closest("[data-tone]");
      expect(mark?.previousElementSibling?.textContent).toContain(
        width === 390 ? "0.3.0" : "e5".repeat(32),
      );
      cleanup();
    }
  });

  test("nav_15_8_with_two_configurations_as_frequent_every_server_of_the_version_is_marked", async () => {
    draw(
      healthOf({
        configurations_differ: true,
        servers: [server("ceyx-a", "d4"), server("ceyx-b", "e5")],
      }),
    );
    const table = within(await card("Servers alive")).getByRole("table");
    expect(within(table).getAllByText("Its configuration differs")).toHaveLength(2);
  });

  test("nav_15_8_the_test_case_10_storage_unreachable_and_two_damaged_objects", async () => {
    const damage = ["entries/e_q4", "entries/e_q3"].map((sequence) => ({
      found_at: "2026-12-18T03:10:00Z",
      sequence,
      finding: "CYX_STO_CORRUPT",
    }));
    const storage = {
      state: "unreachable",
      last_proof_at: "2026-12-18T03:00:00Z",
      clock_offset_seconds: 0,
    };
    draw(healthOf({ storage, damage, damaged: 2 }));
    expect(stateOf(await card("Storage"), "Unreachable")).toEqual([
      "circle-exclamation-point",
      "negative",
    ]);
    const found = await card("Damage found");
    expect(within(found).getByText("2 damaged objects in the last verification")).toBeTruthy();
    expect(stateOf(found, "Damage found")).toEqual(["circle-exclamation-point", "negative"]);
    const table = within(found).getByRole("table", { name: "Damage found" });
    expect(
      within(table)
        .getAllByRole("row")
        .slice(1)
        .map((row) => row.textContent),
    ).toEqual([
      expect.stringMatching(/entries\/e_q4.*CYX_STO_CORRUPT/u),
      expect.stringMatching(/entries\/e_q3.*CYX_STO_CORRUPT/u),
    ]);
    cleanup();
    draw(healthOf({ damage }), 390);
    const narrow = within(await card("Damage found")).getByRole("table");
    expect(within(narrow).getAllByRole("columnheader")).toHaveLength(1);
    expect(narrow.textContent).toContain("entries/e_q4");
  });

  test("nav_15_8_the_other_states_read_only_unreachable_and_damage_of_the_verification", async () => {
    const storage = {
      state: "writable",
      last_proof_at: "2026-12-18T03:00:00Z",
      clock_offset_seconds: -3,
    };
    draw(
      healthOf({
        identity_provider: { state: "unreachable", checked_at: "2026-12-18T03:00:00Z" },
        storage,
        read_only: true,
        damaged: 1,
      }),
    );
    expect(stateOf(await card("Identity provider"), "Unreachable")).toEqual([
      "circle-exclamation-point",
      "negative",
    ]);
    expect(stateOf(await card("Storage"), "Read only")).toEqual([
      "triangle-exclamation-point",
      "warning",
    ]);
    expect(stateOf(await card("Damage found"), "Damage found")).toEqual([
      "circle-exclamation-point",
      "negative",
    ]);
  });
});

describe("the summary of Health (NAV-21.12, navigation-depth test case 12)", () => {
  /** The summary: its text and its icon. */
  async function summary(text: string): Promise<(string | null | undefined)[]> {
    const said = await screen.findByText(text);
    const row = said.closest("[data-part='summary']");
    return [row?.querySelector("[data-icon]")?.getAttribute("data-icon")];
  }

  test("nav_21_12_the_test_case_12_everything_works_and_when_it_was_read", async () => {
    draw();
    expect(await summary("Everything works")).toEqual(["circle-check"]);
    const row = screen.getByText("Everything works").closest("[data-part='summary']");
    expect(within(row as HTMLElement).getByRole("button", { name: "Refresh" })).toBeTruthy();
  });

  test("nav_21_12_the_test_case_12_how_many_need_attention_with_the_worst_icon", async () => {
    const servers = [server("ceyx-a", "d4"), server("ceyx-b", "e5"), server("ceyx-c", "d4")];
    draw(healthOf({ configurations_differ: true, servers, read_only: true }));
    expect(await summary("2 things need attention")).toEqual(["triangle-exclamation-point"]);
    cleanup();
    const storage = {
      state: "unreachable",
      last_proof_at: "2026-12-18T09:59:50Z",
      clock_offset_seconds: 1,
    };
    draw(healthOf({ storage }));
    expect(await summary("1 thing needs attention")).toEqual(["circle-exclamation-point"]);
  });
});

describe("reading Health (NAV-15.8, NAV-15.9)", () => {
  test("nav_15_8_it_is_read_when_it_opens_and_by_refresh_only", async () => {
    const library = draw(healthOf(), 1440, (made) => made.held.add("/admin/health"));
    expect(screen.getAllByRole("article")).toHaveLength(7);
    expect(screen.queryByText("Reachable")).toBeNull();
    library.release();
    await card("Storage");
    expect(library.sent("GET", "/admin/health")).toHaveLength(1);
    library.installation.health = healthOf({ feeds_lag_seconds: 9 });
    await fireEvent.click(screen.getByRole("button", { name: "Refresh" }));
    expect(await screen.findByText("9 seconds")).toBeTruthy();
    expect(library.sent("GET", "/admin/health")).toHaveLength(2);
  });

  test("nav_15_9_a_read_that_fails_is_the_error_state_with_retry", async () => {
    const library = draw(healthOf(), 1440, (made) =>
      made.refuse(
        () => true,
        () => "network",
        1,
      ),
    );
    await fireEvent.click(await screen.findByRole("button", { name: "Retry" }));
    await waitFor(() => expect(library.sent("GET", "/admin/health")).toHaveLength(2));
    expect(await card("Storage")).toBeTruthy();
  });
});

// @vitest-environment jsdom
// The area Activity of Administration (NAV-15.6, NAV-15.9, ADM-3.11): everyone's records with
// "who", the filters, the filter by person that People opens, verifying the log and downloading it.
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, describe, expect, test, vi } from "vitest";

import {
  Administration,
  OwnActivity,
  type AdministrationPorts,
  type Area,
} from "../../src/administration";
import { daysOf } from "../../src/administration/activity/range_acts";
import { hrefOf } from "../../src/router";
import { person, personId, verificationOf } from "./administration";
import { chooseIn } from "../base_components/select";
import { Library, PERSON, errorAnswer, type Sent } from "./library";
import { TestPorts, english } from "./ports.svelte";

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

/** The record `index` of `actor`, doing `act`. */
function record(index: number, actor: Sent, act: string, more: Sent = {}): Sent {
  return {
    contract: "ceyx.activity_record",
    contract_version: "1.0.0",
    record_id: `0194c3d2-1a2b-7c3d-8e4f-${String(index).padStart(12, "0")}`,
    at: "2026-12-18T08:00:00Z",
    actor,
    door: "browser",
    act,
    outcome: "done",
    previous: `sha256:${"c1".repeat(32)}`,
    request_id: "0194c3d2-1a2b-7c3d-8e4f-5a6b7c8d9e02",
    ...more,
  };
}

/** The actor `subject`. */
function by(subject: string): Sent {
  return { kind: "person", person: personId(subject) };
}

/** A library whose log holds what a person, a forgotten one, an operator and a server did. */
function log(): Library {
  const library = new Library([]);
  library.installation.people = [person("ana", "a1", { name: "Ana Ruiz" })];
  library.records = [
    record(1, by("ana"), "rename", { object: { kind: "dashboard", id: "d_budget" } }),
    record(2, by("gone"), "sign_out"),
    record(3, { kind: "operator", command: "storage check" }, "sign_in", {
      door: "command",
    }),
    record(4, { kind: "system", server: "0194c3d2-1a2b-7c3d-8e4f-5a6b7c8d9e03" }, "delete", {
      door: "server",
    }),
  ];
  return library;
}

/** What the areas are drawn with, over `test`. */
function portsOf(test: TestPorts): AdministrationPorts {
  return {
    ...test.ports,
    areas: ["people", "activity"],
    areaHref: (each) => hrefOf({ screen: "administration", area: each }),
    now: () => Date.UTC(2026, 11, 18, 10),
  };
}

/** Draws the area `area` of Administration over `library`, `width` px wide. */
function draw(library: Library, area: Area = "activity", width = 1440) {
  globalThis.innerWidth = width;
  const test = new TestPorts(library);
  const ports = portsOf(test);
  const drawn = render(Administration, { props: { ports, area } });
  return { test, show: (next: Area) => drawn.rerender({ ports, area: next }) };
}

/** The text of the row that holds `text`. */
function rowOf(text: string): string {
  const table = within(screen.getByRole("table"));
  return table.getByText(text).closest("[role='row']")?.textContent ?? "";
}

/** Chooses `option` in the Select `label`. */
async function choose(label: string, option: string): Promise<void> {
  const select = screen.getByRole("combobox", { name: new RegExp(label, "u") });
  await chooseIn(select, option);
}

/** Whether the list holds a record whose act is `text`. */
function listed(text: string): boolean {
  const table = screen.queryByRole("table");
  return table !== null && within(table).queryAllByText(text).length > 0;
}

describe("the log of everyone (NAV-15.6, ADM-3.11)", () => {
  test("nav_15_6_adm_3_11_when_who_act_on_outcome_and_from_with_who_acted", async () => {
    const library = log();
    draw(library);
    await screen.findByText("Former member");
    expect(screen.getAllByRole("columnheader").map((each) => each.textContent?.trim())).toEqual([
      "When",
      "Who",
      "Act",
      "On",
      "Outcome",
      "From",
    ]);
    expect(rowOf("Dashboard d_budget")).toContain("Ana Ruiz");
    expect(rowOf("Signed out")).toContain("Former member");
    expect(rowOf("Command storage check")).toContain("Signed in");
    expect(rowOf("Moved to the trash bin")).toContain("Server");
    expect(library.sent("GET", "/activity")[0]?.query.has("person")).toBe(false);
    expect(library.sent("GET", "/admin/people")).toHaveLength(1);
  });

  test("nav_15_6_the_filters_read_the_list_again", async () => {
    const library = log();
    draw(library);
    await screen.findByText("Former member");
    await fireEvent.click(screen.getByRole("radio", { name: "Refused" }));
    expect(await screen.findByText(english("activity.empty"))).toBeTruthy();
    await fireEvent.click(screen.getByRole("radio", { name: "All" }));
    Object.defineProperty(HTMLElement.prototype, "scrollTo", {
      configurable: true,
      value: () => undefined,
    });
    for (const [label, option, name, value] of [
      ["Act", "Renamed", "act", "rename"],
      ["Period", "Last 7 days", "from", "2026-12-1"],
    ] as const) {
      await choose(label, option);
      await waitFor(() =>
        expect(library.sent("GET", "/activity").at(-1)?.query.get(name)).toContain(value),
      );
    }
  });

  test("nav_15_6_load_more_adds_the_next_page_and_says_it", async () => {
    const library = log();
    library.records = Array.from({ length: 51 }, (_, index) => record(index, by("ana"), "sign_in"));
    const { test } = draw(library);
    await fireEvent.click(await screen.findByRole("button", { name: "Load 50 more" }));
    await waitFor(() => expect(test.said).toEqual(["1 more loaded"]));
  });

  test("uxq_1_2_at_390_px_the_act_waits_for_the_name_before_it_which_would_move_it", async () => {
    const library = log();
    library.held.add("/admin/people");
    draw(library, "activity", 390);
    const act = await screen.findByText("Renamed");
    const line = act.parentElement;
    expect(line?.className).toContain("awaited");
    expect(screen.queryByText("Ana Ruiz")).toBeNull();
    library.release();
    await screen.findByText("Ana Ruiz");
    await waitFor(() => expect(line?.className).not.toContain("awaited"));
  });

  test("nav_15_9_a_failed_list_retries_and_at_390_px_a_row_is_when_who_and_the_act", async () => {
    const library = log();
    library.refuse(
      (request) => request.path === "/activity",
      () => "network",
      1,
    );
    draw(library, "activity", 390);
    await fireEvent.click(await screen.findByRole("button", { name: "Retry" }));
    await screen.findByText("Ana Ruiz");
    expect(screen.getAllByRole("columnheader")).toHaveLength(1);
    expect(rowOf("Ana Ruiz")).toContain("Renamed");
  });
});

describe("an act that was not done, where the moment stands alone (NAV-15.9)", () => {
  /** The words of each row that shows its moment, with those of its Chips apart. */
  function chips(): (string | undefined)[] {
    return [...document.querySelectorAll("[role='row'][aria-rowindex]")].map((row) =>
      row.querySelector(".ceyx-chip")?.textContent?.trim(),
    );
  }

  /** Three records of `actor`: one done, one refused and one failed. */
  function outcomes(actor = by("ana")): Library {
    const library = log();
    library.records = ["done", "refused", "failed"].map((outcome, index) => ({
      ...record(index, actor, "rename"),
      outcome,
      ...(outcome === "done" ? {} : { error: "CYX_LIB_NOT_ALLOWED" }),
    }));
    return library;
  }

  test("nav_15_9_in_activity_its_chip_stands_beside_the_moment_and_a_done_one_has_none", async () => {
    draw(outcomes(), "activity", 390);
    await screen.findAllByText("Ana Ruiz");
    expect(chips()).toEqual([undefined, "Refused", "Failed"]);
  });

  test("nav_15_9_so_it_does_in_the_activity_of_oneself", async () => {
    globalThis.innerWidth = 390;
    const ports = portsOf(new TestPorts(outcomes({ kind: "person", person: PERSON })));
    render(OwnActivity, { props: { ports } });
    await screen.findAllByText("Renamed");
    expect(chips()).toEqual([undefined, "Refused", "Failed"]);
  });
});

describe("the activity of one person (NAV-15.4, NAV-15.6)", () => {
  test("nav_15_6_the_test_case_5_see_activity_shows_only_their_records_until_cleared", async () => {
    const library = log();
    const { test, show } = draw(library, "people");
    const people = await screen.findByRole("table", { name: "People" });
    await fireEvent.click(
      await within(people).findByRole("button", { name: "Actions for Ana Ruiz" }),
    );
    await fireEvent.click(await screen.findByRole("menuitem", { name: "See activity" }));
    await waitFor(() => expect(test.opened).toEqual(["/admin/activity"]));
    await show("activity");
    const line = await screen.findByText("Activity of Ana Ruiz");
    await waitFor(() => {
      expect(document.activeElement).toBe(line);
    });
    await waitFor(() => expect(listed("Renamed")).toBe(true));
    expect(listed("Signed out")).toBe(false);
    expect(library.sent("GET", "/activity")[0]?.query.get("person")).toBe(
      "https://identity.example.invalid ana",
    );
    await fireEvent.click(screen.getByRole("button", { name: "Show everyone" }));
    await waitFor(() => expect(listed("Signed out")).toBe(true));
    expect(screen.queryByText("Activity of Ana Ruiz")).toBeNull();
    expect(document.activeElement).not.toBe(document.body);
  });
});

describe("verifying and downloading the range (NAV-15.6, CON-67.6, CON-67.7)", () => {
  test("nav_15_6_the_days_of_a_range_are_dates_of_the_device_both_included", () => {
    const now = Date.UTC(2026, 11, 18, 2);
    expect(daysOf("today", now, "UTC")).toEqual({ from: "2026-12-18", to: "2026-12-18" });
    expect(daysOf("7_days", now, "America/Bogota")).toEqual({
      from: "2026-12-11",
      to: "2026-12-17",
    });
    expect(daysOf("31_days", now, "UTC")).toEqual({ from: "2026-11-18", to: "2026-12-18" });
  });

  test("nav_15_6_a_whole_log_is_a_positive_notice_of_the_days_shown", async () => {
    const library = log();
    const { test } = draw(library);
    await fireEvent.click(await screen.findByRole("button", { name: "Verify the log" }));
    await waitFor(() => expect(test.notices).toHaveLength(1));
    expect(test.notices[0]).toMatchObject({ tone: "positive", message: "admin.activity.whole" });
    const [sent] = library.sent("POST", "/admin/activity/verify");
    expect([sent?.query.get("from"), sent?.query.get("to")]).toEqual(["2026-12-18", "2026-12-18"]);
  });

  test("nav_15_6_the_test_case_6_an_altered_record_is_a_negative_notice_with_its_day", async () => {
    const library = log();
    library.installation.verification = verificationOf({
      outcome: "broken",
      first_problem: {
        day: "2026-12-15",
        chain: "activity/2026-12-15/c_0003",
        what: "altered_record",
      },
    });
    const { test } = draw(library);
    await fireEvent.click(await screen.findByRole("button", { name: "Verify the log" }));
    await waitFor(() => expect(test.notices).toHaveLength(1));
    const [notice] = test.notices;
    expect(notice?.tone).toBe("negative");
    expect(notice === undefined ? "" : english(notice.message)).toBe(
      "The activity log is not whole: a record was altered on 12/15/2026.",
    );
  });

  test("nav_15_6_download_hands_the_file_of_the_days_and_a_refusal_is_a_notice", async () => {
    const library = log();
    const { test } = draw(library);
    const saved: string[] = [];
    vi.stubGlobal(
      "URL",
      Object.assign(URL, { createObjectURL: () => "blob:log", revokeObjectURL: () => undefined }),
    );
    const click = vi.spyOn(HTMLAnchorElement.prototype, "click").mockImplementation(function (
      this: HTMLAnchorElement,
    ) {
      saved.push(`${this.href} ${this.download}`);
    });
    await fireEvent.click(await screen.findByRole("button", { name: "Download" }));
    await waitFor(() =>
      expect(saved).toEqual(["blob:log ceyx-activity-2026-12-18-2026-12-18.ndjson"]),
    );
    click.mockRestore();
    library.refuse(
      (request) => request.path.startsWith("/admin/activity"),
      () => errorAnswer("CYX_ADM_NOT_ADMINISTRATOR", "not_allowed", 403),
    );
    await fireEvent.click(screen.getByRole("button", { name: "Download" }));
    await waitFor(() => expect(test.notices).toHaveLength(1));
    await fireEvent.click(screen.getByRole("button", { name: "Verify the log" }));
    await waitFor(() => expect(test.notices).toHaveLength(2));
    for (const notice of test.notices) {
      expect(notice.tone).toBe("negative");
      expect(english(notice.message)).toBe("Only an administrator can do this.");
    }
  });
});

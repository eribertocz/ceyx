// @vitest-environment jsdom
// Administration of 0.3.0 (NAV-15, ADM-1.3, ADM-1.4, ADM-3.5, ADM-3.8): the addresses of the
// areas, their frame, the area Folders with see before doing, the area Library, one's own
// activity with its ranges, the states and the phone.
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, describe, expect, test } from "vitest";

import "../base_components/resize_observer";
import {
  AREAS,
  Administration,
  OwnActivity,
  areasHeld,
  firstArea,
  rangeOf,
  shownArea,
  type AdministrationPorts,
  type Area,
} from "../../src/administration";
import { hrefOf } from "../../src/router";
import { Library, PERSON, entry, folder } from "./library";
import { TestPorts, english } from "./ports.svelte";

afterEach(() => {
  cleanup();
});

/** The ports of Administration over `library`, with the areas `areas`. */
function administrationPorts(test: TestPorts, areas: readonly string[]): AdministrationPorts {
  return {
    ...test.ports,
    areas,
    areaHref: (area: Area) => hrefOf({ screen: "administration", area }),
    now: () => Date.UTC(2026, 11, 18, 10),
  };
}

/** A library of every shared folder, and entries, two in the trash bin of everyone. */
function everything(): Library {
  const admin = [
    "view",
    "favorites",
    "folders",
    "create",
    "organize",
    "delete",
    "grant",
    "library_admin",
  ];
  return new Library(
    [
      folder("f_company", "Company", admin, { grants: [], effective: [] }),
      folder("f_sales", "Sales", admin, {
        parent: "f_company",
        grants: [{ group: "sales", level: "edit" }],
        effective: [],
      }),
    ],
    [
      entry("d_budget", "Budget review", "f_sales", admin),
      entry("d_plan", "Plan", "f_company", admin),
      entry("d_old", "Old plan", "f_sales", admin, {
        trash: { since: "2026-12-10T09:00:00Z", until: "2027-01-09T09:00:00Z", from: "f_sales" },
      }),
    ],
  );
}

/** Draws the area `area` of Administration, `width` px wide. */
function drawArea(library: Library, area: Area, areas: readonly string[] = AREAS, width = 1440) {
  globalThis.innerWidth = width;
  const test = new TestPorts(library);
  render(Administration, { props: { ports: administrationPorts(test, areas), area } });
  return test;
}

describe("the addresses of the areas (NAV-15.1)", () => {
  test("nav_15_1_the_test_case_1_admin_opens_the_first_area_the_person_may_see", () => {
    expect(firstArea(["people"])).toBe("people");
    expect(firstArea(["health", "library"])).toBe("library");
    expect(firstArea([])).toBeUndefined();
    expect(areasHeld(["health", "folders", "library"])).toEqual(["folders", "library", "health"]);
  });

  test("nav_15_1_the_test_case_2_an_area_the_capabilities_do_not_hold_is_not_shown", () => {
    expect(shownArea("people", [])).toBeUndefined();
    expect(shownArea("people", ["people"])).toBe("people");
    expect(shownArea("models", ["people"])).toBeUndefined();
  });
});

describe("the frame of the areas (NAV-15.2, ADM-1.4)", () => {
  test("nav_15_2_nav_21_9_the_areas_are_links_over_the_content_at_every_width", async () => {
    const test = drawArea(everything(), "library", ["folders", "library"]);
    expect(screen.getByRole("heading", { level: 1 }).textContent?.trim()).toBe("Administration");
    const areas = screen.getByRole("navigation", { name: "Areas of administration" });
    expect(
      within(areas)
        .getAllByRole("link")
        .map((link) => [link.textContent?.trim(), link.getAttribute("href")]),
    ).toEqual([
      ["Folders", "/admin/folders"],
      ["Library", "/admin/library"],
    ]);
    expect(screen.getByRole("heading", { level: 2 }).textContent?.trim()).toBe("Library");
    expect(within(areas).getByRole("link", { name: "Library" }).getAttribute("aria-current")).toBe(
      "page",
    );
    expect(
      within(areas).getByRole("link", { name: "Folders" }).getAttribute("aria-current"),
    ).toBeNull();
    cleanup();
    drawArea(everything(), "library", ["folders", "library"], 390);
    const narrow = screen.getByRole("navigation", { name: "Areas of administration" });
    expect(within(narrow).getAllByRole("link")).toHaveLength(2);
    expect(within(narrow).queryByRole("combobox")).toBeNull();
    expect(test.opened).toEqual([]);
  });

  test("adm_1_4_the_areas_of_0_3_0_hold_nothing_of_the_configuration", () => {
    drawArea(everything(), "folders");
    const areas = screen.getByRole("navigation", { name: "Areas of administration" });
    expect(
      within(areas)
        .getAllByRole("link")
        .map((link) => link.textContent?.trim()),
    ).toEqual(["Folders", "People", "Library", "Activity", "Health"]);
    expect(document.body.textContent).not.toMatch(/issuer|logo|storage key/i);
  });
});

describe("the area Folders (NAV-15.3, ADM-3.5, ADM-1.3)", () => {
  test("nav_15_3_nav_21_10_a_folder_opens_in_place_with_name_kind_and_last_published", async () => {
    const test = drawArea(everything(), "folders");
    await fireEvent.click(await screen.findByRole("button", { name: "Sales" }));
    await screen.findByText("Budget review");
    const table = screen.getByRole("table", { name: "Contents of Sales" });
    expect(
      within(table)
        .getAllByRole("columnheader")
        .map((each) => each.textContent?.trim()),
    ).toEqual(["Name", "Kind", "Last published"]);
    expect(test.opened).toEqual([]);
    const back = screen.getByRole("button", { name: "Company" });
    expect(document.activeElement).toBe(back);
    await fireEvent.click(back);
    expect(screen.getByRole("heading", { level: 2 }).textContent).toBe("Company");
    await fireEvent.click(screen.getByRole("button", { name: "Folders" }));
    const row = await screen.findByRole("button", { name: "Company" });
    await waitFor(() => expect(document.activeElement).toBe(row));
  });

  test("adm_1_3_a_change_of_grants_shows_what_it_would_change_first", async () => {
    const library = everything();
    library.preview = {
      contract: "ceyx.access_preview",
      contract_version: "1.0.0",
      act: "set_grants",
      changes: [{ group: "sales", folder: "f_sales", before: "edit", after: "manage" }],
    };
    drawArea(library, "folders");
    await fireEvent.click(await screen.findByRole("button", { name: "Actions for Sales" }));
    await fireEvent.click(
      await screen.findByRole("menuitem", { name: "Who can view, edit and manage" }),
    );
    const dialog = await screen.findByRole("dialog");
    await fireEvent.click(within(dialog).getByRole("button", { name: "Remove the group sales" }));
    await waitFor(() => expect(dialog.textContent).toContain("1 group changes level"));
    expect(dialog.textContent).toContain("Can edit to Can manage");
    expect(library.sent("POST", "/folders/f_sales/acts")).toHaveLength(1);
    expect(library.sent("POST", "/folders/f_sales/acts")[0]?.body["try"]).toBe(true);
  });
});

describe("the area Library (NAV-15.5, ADM-3.8)", () => {
  test("nav_15_5_every_entry_with_its_folder_and_open_its_folder", async () => {
    const library = everything();
    drawArea(library, "library");
    await screen.findByText("Budget review");
    const table = screen.getByRole("table", { name: "Every entry" });
    expect(
      within(table)
        .getAllByRole("columnheader")
        .map((each) => each.textContent?.trim()),
    ).toEqual(["Name", "Kind", "Folder", "Last published"]);
    await waitFor(() =>
      expect(
        within(table).getByText("Budget review").closest("[role='row']")?.textContent,
      ).toContain("Sales"),
    );
    await fireEvent.click(within(table).getByRole("button", { name: "Actions for Budget review" }));
    const open = await screen.findByRole("menuitem", { name: "Open its folder" });
    expect(open.getAttribute("href")).toBe("/folders/f_sales");
    expect(library.sent("GET", "/entries")[0]?.query.has("folder")).toBe(false);
  });

  test("nav_15_5_the_trash_bin_of_everyone_and_recover", async () => {
    const library = everything();
    const test = drawArea(library, "library");
    await screen.findByText("Budget review");
    await fireEvent.click(screen.getByRole("radio", { name: "Trash bin of everyone" }));
    await screen.findByText("Old plan");
    await fireEvent.click(screen.getByRole("button", { name: "Actions for Old plan" }));
    await fireEvent.click(await screen.findByRole("menuitem", { name: "Recover" }));
    await waitFor(() => expect(test.notices[0]?.tone).toBe("positive"));
    expect(library.sent("POST", "/entries/d_old/acts")[0]?.body["request"]).toBe("recover");
    expect(await screen.findByText(english("admin.library.trash.empty"))).toBeTruthy();
  });

  test("nav_15_9_an_empty_library_says_so_and_at_390_px_a_row_is_its_name_with_its_kind", async () => {
    drawArea(new Library([folder("f_company", "Company", ["view"])]), "library");
    expect(await screen.findByText(english("admin.library.empty"))).toBeTruthy();
    cleanup();
    drawArea(everything(), "library", AREAS, 390);
    const name = await screen.findByText("Budget review");
    const table = screen.getByRole("table");
    expect(within(table).getAllByRole("columnheader")).toHaveLength(1);
    expect(name.closest("[role='row']")?.textContent).toContain("Dashboard");
  });

  test("nav_15_9_a_failed_list_is_the_error_state_with_retry", async () => {
    const library = everything();
    library.refuse(
      (request) => request.path === "/entries",
      () => "network",
      1,
    );
    drawArea(library, "library");
    await fireEvent.click(await screen.findByRole("button", { name: "Retry" }));
    expect(await screen.findByText("Budget review")).toBeTruthy();
  });
});

describe("one's own activity (NAV-15.7)", () => {
  test("nav_15_7_the_ranges_count_days_in_the_time_zone_of_the_device", () => {
    const now = Date.UTC(2026, 11, 18, 10);
    expect(rangeOf("today", now, "UTC")).toEqual({
      from: "2026-12-18T00:00:00Z",
      to: "2026-12-19T00:00:00Z",
    });
    expect(rangeOf("7_days", now, "UTC").from).toBe("2026-12-12T00:00:00Z");
    expect(rangeOf("31_days", now, "UTC").from).toBe("2026-11-18T00:00:00Z");
    expect(rangeOf("today", now, "America/Bogota")).toEqual({
      from: "2026-12-18T05:00:00Z",
      to: "2026-12-19T05:00:00Z",
    });
    expect(rangeOf("today", Date.UTC(2026, 11, 18, 2), "America/Bogota").from).toBe(
      "2026-12-17T05:00:00Z",
    );
    expect(rangeOf("today", Date.UTC(2026, 2, 29, 12), "Europe/Madrid")).toEqual({
      from: "2026-03-28T23:00:00Z",
      to: "2026-03-29T22:00:00Z",
    });
  });

  test("nav_15_7_nav_21_13_the_test_case_7_the_request_holds_person_no_who_no_verify_no_download", async () => {
    const library = everything();
    library.records = [
      {
        contract: "ceyx.activity_record",
        contract_version: "1.0.0",
        record_id: "0194c3d2-1a2b-7c3d-8e4f-5a6b7c8d9e01",
        at: "2026-12-18T08:00:00Z",
        actor: { kind: "person", person: PERSON },
        door: "browser",
        act: "rename",
        object: { kind: "dashboard", id: "d_budget" },
        outcome: "done",
        previous: `sha256:${"c1".repeat(32)}`,
        request_id: "0194c3d2-1a2b-7c3d-8e4f-5a6b7c8d9e02",
      },
    ];
    globalThis.innerWidth = 1440;
    const test = new TestPorts(library);
    render(OwnActivity, { props: { ports: administrationPorts(test, []) } });
    expect(screen.getByRole("heading", { level: 1 }).textContent?.trim()).toBe("Your activity");
    await screen.findByText("Dashboard d_budget");
    const row = screen.getByText("Dashboard d_budget").closest("[role='row']");
    expect(row?.textContent).toContain("Renamed");
    expect(row?.textContent).toContain("Done");
    expect(row?.textContent).toContain("Browser");
    const headers = within(screen.getByRole("table"))
      .getAllByRole("columnheader")
      .map((each) => each.textContent?.trim());
    expect(headers).toEqual(["When", "Act", "On", "Outcome", "From"]);
    expect(screen.queryByRole("button", { name: "Verify the log" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Download" })).toBeNull();
    const sent = library.sent("GET", "/activity")[0]?.query;
    expect(sent?.get("person")).toBe(`${PERSON.issuer} ${PERSON.subject}`);
    expect(screen.getByText("Only what you did")).toBeTruthy();
    expect(sent?.get("to")).not.toBeNull();
  });

  test("nav_15_7_a_filter_reads_again_and_nothing_in_the_period_says_so", async () => {
    const library = everything();
    globalThis.innerWidth = 1440;
    const test = new TestPorts(library);
    render(OwnActivity, { props: { ports: administrationPorts(test, []) } });
    expect(await screen.findByText(english("activity.empty"))).toBeTruthy();
    await fireEvent.click(screen.getByRole("radio", { name: "Refused" }));
    await waitFor(() =>
      expect(library.sent("GET", "/activity").at(-1)?.query.get("outcome")).toBe("refused"),
    );
  });
});

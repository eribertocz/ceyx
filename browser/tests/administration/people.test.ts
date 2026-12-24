// @vitest-environment jsdom
// The area People of Administration (NAV-15.4, NAV-15.9, ADM-3.7) and the personal folders of the
// area Folders (NAV-15.3, ADM-3.5): the list, its menu, the sessions of a person, forgetting a
// person, the personal folders and their reassignment.
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, describe, expect, test } from "vitest";

import "../base_components/resize_observer";
import { Administration, type AdministrationPorts, type Area } from "../../src/administration";
import { KnownPeople } from "../../src/administration/people/known.svelte";
import { whenPersonAct } from "../../src/administration/people/menu";
import { focusBeside, focusRow } from "../../src/administration/people/focus";
import { matchesSearch, personText } from "../../src/administration/people/person";
import { PersonSessions } from "../../src/administration/people/sessions.svelte";
import { elementsOutsideTheCatalog, elementsWithoutAName } from "../../src/base_components";
import { hrefOf } from "../../src/router";
import { ServerCalls } from "../../src/server_client/calls/index";
import { person, personId, personalFolder, sequence, session } from "./administration";
import { Library, PERSON, errorAnswer, folder } from "./library";
import { TestPorts, english } from "./ports.svelte";

afterEach(() => {
  cleanup();
});

const AREAS = ["folders", "people", "library", "activity", "health"];

/** A library of an invented company of three people, two of them with a personal folder. */
function company(): Library {
  const library = new Library([
    folder("p_ana", "Ana Ruiz", ["view"], { owner: personId("ana") }),
    folder("p_luis", "Luis Peña", ["view"], { owner: personId("luis") }),
    folder("f_sales", "Sales", ["view"]),
    folder("p_own", "Mariana Rojas", ["view"]),
  ]);
  const { installation } = library;
  installation.people = [
    person("ana", "a1", {
      name: "Ana Ruiz",
      email: "ana@example.invalid",
      role: "author",
      groups: ["sales", "finance", "north"],
      sessions_alive: 2,
      last_sign_in: "2026-12-01",
    }),
    person("luis", "b2", {
      name: "Luis Peña",
      email: "luis@example.invalid",
      last_sign_in: "2026-12-18",
    }),
    person("nameless", "c3", { email: "third@example.invalid", role: "reader" }),
    person("bare", "d5"),
  ];
  installation.personalFolders = [
    personalFolder("p_ana", "ana", "a1", {
      name: "Ana Ruiz",
      last_used: "2026-06-03",
      unused: true,
    }),
    personalFolder("p_bare", "bare", "d5"),
  ];
  installation.sessions.set(sequence("a1"), [
    session("computer", "11", true),
    session("phone", "22"),
    session("unknown", "33"),
  ]);
  return library;
}

/** Draws the area `area` of Administration over `library`, `width` px wide. */
function draw(library: Library, area: Area = "people", width = 1440, areas = AREAS) {
  globalThis.innerWidth = width;
  const test = new TestPorts(library);
  const ports: AdministrationPorts = {
    ...test.ports,
    areas,
    areaHref: (each) => hrefOf({ screen: "administration", area: each }),
    now: () => Date.UTC(2026, 11, 18, 10),
  };
  const drawn = render(Administration, { props: { ports, area } });
  return { test, ports, show: (next: Area) => drawn.rerender({ ports, area: next }) };
}

/** The list named `name`, once it holds `text`. */
async function listWith(name: string, text: string): Promise<HTMLElement> {
  const table = await screen.findByRole("table", { name });
  await within(table).findByText(text);
  return table;
}

/** Chooses `item` in the menu of `name` in the list `list`. */
async function choose(list: string, name: string, item: string): Promise<void> {
  const table = await screen.findByRole("table", { name: list });
  await fireEvent.click(await within(table).findByRole("button", { name: `Actions for ${name}` }));
  await fireEvent.click(await screen.findByRole("menuitem", { name: item }));
}

/** The text of the row of `text` in `table`. */
function rowOf(table: HTMLElement, text: string): string {
  return within(table).getByText(text).closest("[role='row']")?.textContent ?? "";
}

/** The text of each column header of `table`. */
function headersOf(table: HTMLElement): (string | undefined)[] {
  return within(table)
    .getAllByRole("columnheader")
    .map((each) => each.textContent?.trim());
}

describe("the list of people (NAV-15.4, ADM-3.7)", () => {
  test("nav_15_4_adm_3_7_name_with_the_e_mail_role_groups_last_sign_in_and_sessions", async () => {
    const library = company();
    draw(library);
    const table = await listWith("People", "Ana Ruiz");
    expect(headersOf(table)).toEqual(["Name", "Role", "Groups", "Last sign-in", "Sessions"]);
    const ana = rowOf(table, "Ana Ruiz");
    for (const text of [
      "ana@example.invalid",
      "Author",
      "sales, finance, and north",
      "12/01/2026",
      "2",
    ]) {
      expect(ana).toContain(text);
    }
    expect(rowOf(table, "Luis Peña")).toContain("Not signed in");
    expect(rowOf(table, "third@example.invalid")).toContain("Reader");
    expect(within(table).getByText("bare")).toBeTruthy();
    expect(library.sent("GET", "/admin/people")[0]?.query.get("order")).toBe("name");
    const [area] = Array.from(document.querySelectorAll("section .ceyx-part"));
    expect(area === undefined ? ["no area"] : elementsOutsideTheCatalog(area)).toEqual([]);
    expect(elementsWithoutAName(document.body)).toEqual([]);
  });

  test("nav_15_4_the_headers_sort_by_name_and_by_last_sign_in", async () => {
    const library = company();
    draw(library);
    const table = await listWith("People", "Ana Ruiz");
    await fireEvent.click(within(table).getByRole("button", { name: "Last sign-in" }));
    await waitFor(() =>
      expect(library.sent("GET", "/admin/people").at(-1)?.query.get("order")).toBe("last_sign_in"),
    );
    const sorted = await listWith("People", "Ana Ruiz");
    expect(within(sorted).getAllByRole("row")[1]?.textContent).toContain("Luis Peña");
    expect(
      within(sorted).getByRole("columnheader", { name: "Last sign-in" }).getAttribute("aria-sort"),
    ).toBe("descending");
    const before = library.sent("GET", "/admin/people").length;
    await fireEvent.click(within(sorted).getByRole("button", { name: "Last sign-in" }));
    expect(library.sent("GET", "/admin/people")).toHaveLength(before);
    await fireEvent.click(within(sorted).getByRole("button", { name: "Name" }));
    await waitFor(() =>
      expect(library.sent("GET", "/admin/people").at(-1)?.query.get("order")).toBe("name"),
    );
  });

  test("nav_15_4_load_more_adds_the_next_page_of_each_list_and_says_it", async () => {
    const library = company();
    const digits = (index: number) => index.toString(16).padStart(2, "0");
    library.installation.people = Array.from({ length: 53 }, (_, index) =>
      person(`p${String(index)}`, digits(index), { name: `Person ${String(index)}` }),
    );
    library.installation.personalFolders = Array.from({ length: 52 }, (_, index) =>
      personalFolder(`p_${String(index)}`, `p${String(index)}`, digits(index)),
    );
    const { test } = draw(library);
    await listWith("People", "Person 0");
    const more = () => screen.getAllByRole("button", { name: "Load 50 more" });
    // The two lists are read apart, and either may come first.
    await waitFor(() => expect(more()).toHaveLength(2));
    const [people, folders] = more();
    await fireEvent.click(people as HTMLElement);
    await waitFor(() => expect(test.said).toEqual(["3 more loaded"]));
    await fireEvent.click(folders as HTMLElement);
    await waitFor(() => expect(test.said).toEqual(["3 more loaded", "2 more loaded"]));
    expect(screen.queryByRole("button", { name: "Load 50 more" })).toBeNull();
  });

  test("nav_15_9_no_one_and_no_personal_folder_say_so_and_a_failed_list_retries", async () => {
    draw(new Library([]));
    expect(await screen.findByText(english("admin.people.empty"))).toBeTruthy();
    expect(await screen.findByText(english("admin.people.personal_folders.empty"))).toBeTruthy();
    cleanup();
    const library = company();
    library.refuse(
      (request) => request.path.startsWith("/admin/p"),
      () => errorAnswer("CYX_ADM_NOT_ADMINISTRATOR", "not_allowed", 403),
      2,
    );
    draw(library);
    await waitFor(() => expect(screen.getAllByRole("button", { name: "Retry" })).toHaveLength(2));
    expect(screen.getAllByText("Only an administrator can do this.")).toHaveLength(2);
    for (const retry of screen.getAllByRole("button", { name: "Retry" })) {
      await fireEvent.click(retry);
    }
    await listWith("People", "Ana Ruiz");
    await listWith("Personal folders", "Ana Ruiz");
  });

  test("nav_15_9_at_390_px_a_row_is_its_first_column_with_the_second_under_it", async () => {
    draw(company(), "people", 390);
    const table = await listWith("People", "Ana Ruiz");
    expect(headersOf(table)).toEqual(["Name"]);
    expect(rowOf(table, "Ana Ruiz")).toContain("Author");
    expect(rowOf(table, "Ana Ruiz")).not.toContain("ana@example.invalid");
    const folders = await listWith("Personal folders", "Ana Ruiz");
    expect(headersOf(folders)).toEqual(["Owner"]);
    expect(rowOf(folders, "Ana Ruiz")).toContain("06/03/2026");
    expect(rowOf(folders, "Ana Ruiz")).toContain("Unused");
  });
});

describe("the sessions of a person (NAV-15.4, ADM-3.7, SGN-4.6)", () => {
  test("nav_15_4_the_sessions_as_in_preferences_each_ended_but_the_current_one", async () => {
    const library = company();
    draw(library);
    await choose("People", "Ana Ruiz", "See sessions");
    const dialog = await screen.findByRole("dialog", { name: "See sessions" });
    await within(dialog).findByText("Phone");
    expect(within(dialog).getByText("This device")).toBeTruthy();
    const ends = within(dialog).getAllByRole("button", { name: "End session" });
    expect(ends).toHaveLength(2);
    ends[0]?.focus();
    await fireEvent.click(ends[0] as HTMLElement);
    expect(await within(dialog).findByText("Session ended")).toBeTruthy();
    expect(library.sent("DELETE", "/admin/people/")[0]?.path).toBe(
      `/admin/people/${sequence("a1")}/sessions/${"22".repeat(32)}`,
    );
    expect(document.activeElement?.textContent).toContain("End session");
    const reads = library.sent("GET", "/admin/people").length;
    await fireEvent.click(within(dialog).getAllByRole("button", { name: "Close" })[0] ?? dialog);
    await waitFor(() => expect(library.sent("GET", "/admin/people").length).toBeGreaterThan(reads));
    await waitFor(() =>
      expect(document.activeElement?.getAttribute("aria-label")).toBe("Actions for Ana Ruiz"),
    );
  });

  test("nav_15_4_a_session_not_ended_stays_with_the_reason_at_390_px", async () => {
    const library = company();
    library.refuse(
      (request) => request.method === "DELETE",
      () => "network",
      1,
    );
    draw(library, "people", 390);
    await choose("People", "Ana Ruiz", "See sessions");
    const dialog = await screen.findByRole("dialog");
    const [end] = await within(dialog).findAllByRole("button", { name: "End session" });
    await fireEvent.click(end as HTMLElement);
    expect(await within(dialog).findByText(english("connection.lost"))).toBeTruthy();
    expect(within(dialog).getAllByRole("button", { name: "End session" })).toHaveLength(2);
    const reads = library.sent("GET", "/admin/people").length;
    await fireEvent.click(within(dialog).getAllByRole("button", { name: "Close" })[0] ?? dialog);
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(library.sent("GET", "/admin/people")).toHaveLength(reads);
  });

  test("nav_15_9_no_session_says_no_results_and_a_failed_list_retries", async () => {
    const library = company();
    library.refuse(
      (request) => request.path.endsWith("/sessions"),
      () => "network",
      1,
    );
    draw(library);
    await choose("People", "Luis Peña", "See sessions");
    const dialog = await screen.findByRole("dialog");
    await fireEvent.click(await within(dialog).findByRole("button", { name: "Retry" }));
    expect(await within(dialog).findByText("No results")).toBeTruthy();
  });

  test("nav_15_4_a_person_whose_name_is_not_one_is_never_asked_about", async () => {
    const library = company();
    const sessions = new PersonSessions(new ServerCalls(library.ports()), undefined);
    await sessions.load();
    expect(sessions.failure?.cause).toBe("common.error");
    expect(library.received).toEqual([]);
  });
});

describe("forgetting a person (NAV-15.4, ADM-3.7, CON-19.3)", () => {
  test("nav_15_4_the_test_case_4_escape_leaves_the_alertdialog_and_only_forget_sends", async () => {
    const library = company();
    draw(library);
    await choose("People", "Ana Ruiz", "Forget this person");
    const dialog = await screen.findByRole("alertdialog", { name: "Forget this person" });
    expect(dialog.textContent).toContain("Ana Ruiz will be erased");
    await fireEvent.keyDown(dialog, { key: "Escape" });
    expect(screen.getByRole("alertdialog")).toBeTruthy();
    expect(library.sent("POST", "/admin/people")).toEqual([]);
    await fireEvent.click(within(dialog).getByRole("button", { name: "Forget Ana Ruiz" }));
    await waitFor(() => expect(screen.queryByRole("alertdialog")).toBeNull());
    expect(library.sent("POST", "/admin/people").map((each) => each.path)).toEqual([
      `/admin/people/${sequence("a1")}/forget`,
    ]);
    const table = await listWith("People", "Luis Peña");
    expect(within(table).queryByText("Ana Ruiz")).toBeNull();
    await waitFor(() => expect(document.activeElement?.tagName).toBe("H2"));
  });

  test("nav_15_4_a_refusal_stays_in_the_dialog_and_cancel_sends_nothing", async () => {
    const library = company();
    library.refuse(
      (request) => request.path.endsWith("/forget"),
      () => errorAnswer("CYX_ADM_NOT_ADMINISTRATOR", "not_allowed", 403),
      1,
    );
    draw(library);
    await choose("People", "Ana Ruiz", "Forget this person");
    const dialog = await screen.findByRole("alertdialog");
    await fireEvent.click(within(dialog).getByRole("button", { name: "Forget Ana Ruiz" }));
    expect(await within(dialog).findByText("Only an administrator can do this.")).toBeTruthy();
    await fireEvent.click(within(dialog).getByRole("button", { name: "Cancel" }));
    await waitFor(() => expect(screen.queryByRole("alertdialog")).toBeNull());
    await waitFor(() =>
      expect(document.activeElement?.getAttribute("aria-label")).toBe("Actions for Ana Ruiz"),
    );
  });

  test("dsg_12_6_the_test_case_27_forgetting_takes_away_starts_on_cancel_and_is_answered", async () => {
    const library = company();
    draw(library);
    await choose("People", "Ana Ruiz", "Forget this person");
    const dialog = await screen.findByRole("alertdialog");
    const confirm = within(dialog).getByRole("button", { name: "Forget Ana Ruiz" });
    expect(confirm.dataset["emphasis"]).toBe("negative");
    expect(dialog.querySelector("[data-first-focus]")?.textContent?.trim()).toBe("Cancel");
    await fireEvent.click(within(dialog).getByRole("button", { name: "Cancel" }));
    await waitFor(() => expect(screen.queryByRole("alertdialog")).toBeNull());
    expect(library.received.some((request) => request.path.endsWith("/forget"))).toBe(false);
  });
});

describe("the personal folders (NAV-15.4, ADM-3.7, ROL-8.3)", () => {
  test("nav_15_4_owner_last_used_and_the_mark_of_the_unused_in_the_order_of_the_answer", async () => {
    draw(company());
    const table = await listWith("Personal folders", "Ana Ruiz");
    expect(headersOf(table)).toEqual(["Owner", "Last used"]);
    expect(rowOf(table, "Ana Ruiz")).toContain("Unused");
    expect(rowOf(table, "bare")).not.toContain("Unused");
  });

  test("nav_15_4_reassigning_a_folder_to_the_person_searched_and_chosen", async () => {
    const library = company();
    draw(library);
    await choose("Personal folders", "Ana Ruiz", "Reassign");
    const dialog = await screen.findByRole("dialog", { name: "Reassign the folder of Ana Ruiz" });
    await within(dialog).findByRole("checkbox", { name: "Luis Peña" });
    expect(within(dialog).queryByRole("checkbox", { name: "Ana Ruiz" })).toBeNull();
    expect(within(dialog).getByRole("button", { name: "Reassign" })).toHaveProperty(
      "disabled",
      true,
    );
    const field = within(dialog).getByRole("searchbox", { name: "Search people" });
    field.focus();
    await fireEvent.input(field, { target: { value: "PENA" } });
    await fireEvent.keyDown(field, { key: "Enter" });
    await waitFor(() => expect(within(dialog).getAllByRole("checkbox")).toHaveLength(1));
    await fireEvent.click(within(dialog).getByRole("checkbox", { name: "Luis Peña" }));
    expect(
      within(dialog).getByText("Luis Peña").closest("[role='row']")?.getAttribute("aria-current"),
    ).toBe("true");
    await fireEvent.click(within(dialog).getByRole("checkbox", { name: "Luis Peña" }));
    expect(within(dialog).getByRole("button", { name: "Reassign" })).toBeTruthy();
    await fireEvent.click(within(dialog).getByRole("checkbox", { name: "Luis Peña" }));
    await fireEvent.keyDown(field, { key: "Escape" });
    await waitFor(() => expect(within(dialog).getAllByRole("checkbox")).toHaveLength(3));
    await fireEvent.click(within(dialog).getByRole("button", { name: "Reassign to Luis Peña" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    const [act] = library.sent("POST", "/folders/p_ana/acts");
    expect(act?.body["request"]).toBe("reassign_personal_folder");
    expect(act?.body["owner"]).toEqual(personId("luis"));
    expect(act?.body["on"]).toBe(`sha256:${"a1".repeat(32)}`);
  });

  test("nav_15_4_a_search_reads_the_pages_left_and_with_no_match_says_no_results", async () => {
    const library = company();
    library.installation.people = Array.from({ length: 120 }, (_, index) =>
      person(`p${String(index)}`, index.toString(16).padStart(2, "0"), {
        name: `Person ${String(index)}`,
      }),
    );
    draw(library);
    await choose("Personal folders", "Ana Ruiz", "Reassign");
    const dialog = await screen.findByRole("dialog");
    await fireEvent.click(await within(dialog).findByRole("button", { name: "Load 50 more" }));
    await within(dialog).findByRole("button", { name: "Load 50 more" });
    const field = within(dialog).getByRole("searchbox");
    await fireEvent.input(field, { target: { value: "person 119" } });
    await fireEvent.keyDown(field, { key: "Enter" });
    expect(await within(dialog).findByRole("checkbox", { name: "Person 119" })).toBeTruthy();
    await fireEvent.input(field, { target: { value: "no one" } });
    await fireEvent.keyDown(field, { key: "Enter" });
    expect(await within(dialog).findByText("No results")).toBeTruthy();
    field.blur();
    await fireEvent.keyDown(dialog, { key: "Escape" });
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  });

  test("nav_15_9_the_people_that_cannot_be_read_retry_and_a_folder_not_found_says_why", async () => {
    const library = company();
    draw(library);
    await listWith("People", "Ana Ruiz");
    library.refuse(
      (request) => request.path === "/admin/people",
      () => "network",
      1,
    );
    await choose("Personal folders", "bare", "Reassign");
    const dialog = await screen.findByRole("dialog");
    await fireEvent.click(await within(dialog).findByRole("button", { name: "Retry" }));
    await fireEvent.click(await within(dialog).findByRole("checkbox", { name: "Ana Ruiz" }));
    await fireEvent.click(within(dialog).getByRole("button", { name: "Reassign to Ana Ruiz" }));
    expect(await within(dialog).findByText(english("error.lib_not_found.title"))).toBeTruthy();
    expect(library.sent("POST", "/folders")).toEqual([]);
    await fireEvent.click(within(dialog).getByRole("button", { name: "Cancel" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  });
});

/** The names of the folders of the area Folders, in their order, once `name` is one of them. */
async function foldersShown(name: string): Promise<(string | undefined)[]> {
  await screen.findByRole("button", { name });
  return [...document.querySelectorAll("[data-item]")].map((each) =>
    each.querySelector("button")?.textContent?.trim(),
  );
}

describe("the personal folders of the area Folders (NAV-15.3, ADM-3.5)", () => {
  test("nav_15_3_nav_21_10_adm_3_5_the_list_holds_the_personal_folders_of_everyone_after_the_shared", async () => {
    const library = company();
    const { test } = draw(library, "folders");
    expect(await foldersShown("Ana Ruiz")).toEqual([
      "Mariana Rojas",
      "Sales",
      "Ana Ruiz",
      "Luis Peña",
    ]);
    await fireEvent.click(screen.getByRole("button", { name: "Ana Ruiz" }));
    await waitFor(() =>
      expect(library.sent("GET", "/entries").at(-1)?.query.get("folder")).toBe("p_ana"),
    );
    expect(test.ports.self).toEqual(PERSON);
  });
});

describe("a folder created at the top in Administration (NAV-15.3, ADM-3.5)", () => {
  test("nav_15_3_a_folder_created_at_the_top_is_in_the_tree_before_the_folders_of_others", async () => {
    draw(company(), "folders");
    await foldersShown("Sales");
    await fireEvent.click(screen.getByRole("button", { name: "New folder" }));
    const dialog = await screen.findByRole("dialog");
    await fireEvent.input(within(dialog).getByRole("textbox"), { target: { value: "Plans" } });
    await fireEvent.click(within(dialog).getByRole("button", { name: "Create the folder" }));
    expect(await foldersShown("Plans")).toEqual([
      "Mariana Rojas",
      "Sales",
      "Plans",
      "Ana Ruiz",
      "Luis Peña",
    ]);
  });
});

describe("the tree of Administration that cannot be read (NAV-15.3, NAV-15.9)", () => {
  test("nav_15_3_the_personal_folders_that_cannot_be_read_are_the_error_state_with_retry", async () => {
    const library = company();
    library.refuse(
      (request) => request.path === "/admin/personal_folders",
      () => "network",
      1,
    );
    draw(library, "folders");
    await fireEvent.click(await screen.findByRole("button", { name: "Retry" }));
    expect(await screen.findByRole("button", { name: "Ana Ruiz" })).toBeTruthy();
  });
});

describe("the logic of People (NAV-15.4, NAV-15.6)", () => {
  test("nav_15_4_a_person_is_named_by_their_name_their_e_mail_or_their_subject", () => {
    const id = personId("ana");
    expect(personText({ id, name: "Ana", email: "a@b.invalid" })).toBe("Ana");
    expect(personText({ id, email: "a@b.invalid" })).toBe("a@b.invalid");
    expect(personText({ id })).toBe("ana");
    expect(matchesSearch({ id, name: "Ángel", email: "x@b.invalid" }, " angel ")).toBe(true);
    expect(matchesSearch({ id, name: "Ángel", email: "x@b.invalid" }, "X@B")).toBe(true);
    expect(matchesSearch({ id, name: "Ángel" }, "luis")).toBe(false);
  });

  test("nav_15_4_the_menu_offers_the_activity_only_with_its_area", async () => {
    draw(company(), "people", 1440, ["people"]);
    const table = await listWith("People", "Ana Ruiz");
    await fireEvent.click(within(table).getByRole("button", { name: "Actions for Ana Ruiz" }));
    expect(
      (await screen.findAllByRole("menuitem")).map((each) => each.textContent?.trim()),
    ).toEqual(["See sessions", "Forget this person"]);
    const acts: string[] = [];
    whenPersonAct("another", (act) => acts.push(act));
    expect(acts).toEqual([]);
  });

  test("nav_15_4_without_an_area_the_focus_is_left_where_it_is", () => {
    const before = document.activeElement;
    focusRow(undefined, "person a1");
    expect(focusBeside(null)).toBeNull();
    expect(document.activeElement).toBe(before);
  });

  test("nav_15_6_a_second_search_keeps_the_people_of_the_first_until_it_ends", async () => {
    const library = company();
    library.installation.people = Array.from({ length: 120 }, (_, index) =>
      person(`p${String(index)}`, index.toString(16).padStart(2, "0"), {
        name: `Person ${String(index)}`,
      }),
    );
    const known = new KnownPeople(new ServerCalls(library.ports()));
    await Promise.all([known.find([personId("p110")]), known.find([personId("p3")])]);
    expect(known.of(personId("p3"))).toEqual({ kind: "named", name: "Person 3" });
    expect(known.of(personId("p110"))).toEqual({ kind: "named", name: "Person 110" });
  });

  test("nav_15_6_a_person_is_former_only_once_every_page_was_read", async () => {
    const library = company();
    library.installation.people = Array.from({ length: 60 }, (_, index) =>
      person(`p${String(index)}`, index.toString(16).padStart(2, "0"), {
        name: `Person ${String(index)}`,
      }),
    );
    const known = new KnownPeople(new ServerCalls(library.ports()));
    await known.find([personId("p3")]);
    expect(library.received).toHaveLength(1);
    expect(known.of(personId("p3"))).toEqual({ kind: "named", name: "Person 3" });
    expect(known.of(personId("gone"))).toEqual({ kind: "unknown" });
    library.refuse(
      () => true,
      () => "network",
      1,
    );
    await known.find([personId("gone")]);
    expect(known.of(personId("gone"))).toEqual({ kind: "unknown" });
    await Promise.all([known.find([personId("gone")]), known.find([personId("p55")])]);
    expect(known.of(personId("p55"))).toEqual({ kind: "named", name: "Person 55" });
    expect(known.of(personId("gone"))).toEqual({ kind: "former" });
    known.forget(personId("p3"));
    expect(known.of(personId("p3"))).toEqual({ kind: "former" });
    known.restart();
    expect(known.of(personId("p3"))).toEqual({ kind: "unknown" });
  });
});

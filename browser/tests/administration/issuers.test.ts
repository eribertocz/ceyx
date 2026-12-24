// @vitest-environment jsdom
// Whose person each one is, in Administration, where people sign in with several identity
// providers (REL-6.2): the host of theirs under the name, wherever a person is listed or opened,
// and a row of Health for each provider; with one, nothing of it.
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, describe, expect, test } from "vitest";

import "../base_components/resize_observer";
import { Administration, type AdministrationPorts, type Area } from "../../src/administration";
import { hostOf } from "../../src/administration/folders/issuer";
import { hrefOf } from "../../src/router";
import { healthOf, person, personId, personalFolder, sequence, session } from "./administration";
import { Library, folder } from "./library";
import { TestPorts } from "./ports.svelte";

const PARTNER = { issuer: "https://login.partner.example.invalid:8443/tenant", subject: "ana" };
const PARTNER_HOST = "login.partner.example.invalid:8443";
const HOST = hostOf(personId("ana"));

afterEach(() => {
  cleanup();
});

/** Two people of one name and one `sub`, each of another company, with a personal folder. */
function company(): Library {
  const library = new Library([
    folder("p_ana", "Ana Ruiz", ["view"], { owner: personId("ana") }),
    folder("p_other", "Ana Ruiz", ["view"], { owner: PARTNER }),
  ]);
  const { installation } = library;
  const named = { name: "Ana Ruiz", email: "ana@example.invalid" };
  installation.people = [
    person("ana", "a1", named),
    person("ana", "b2", { ...named, id: PARTNER }),
    person("luis", "c3", { name: "Luis Peña" }),
  ];
  installation.personalFolders = [
    personalFolder("p_ana", "ana", "a1", { name: "Ana Ruiz" }),
    personalFolder("p_other", "ana", "b2", {
      owner: { person: sequence("b2"), id: PARTNER, name: "Ana Ruiz" },
    }),
  ];
  installation.sessions.set(sequence("b2"), [session("computer", "11")]);
  return library;
}

/** Draws `area` over `library`, `width` px wide, with several providers when `several`. */
function draw(library: Library, area: Area, several = true, width = 1440): void {
  globalThis.innerWidth = width;
  const ports: AdministrationPorts = {
    ...new TestPorts(library).ports,
    severalIssuers: several,
    areas: ["folders", "people", "health"],
    areaHref: (each) => hrefOf({ screen: "administration", area: each }),
    now: () => Date.UTC(2026, 11, 18, 10),
  };
  render(Administration, { props: { ports, area } });
}

/** The hosts shown inside `place`, in order. */
function hosts(place: HTMLElement = document.body): (string | undefined)[] {
  return [...place.querySelectorAll('[data-part="issuer"]')].map((each) =>
    each.textContent?.trim(),
  );
}

/** Opens the menu of the second row of the list `list` and chooses `act`. */
async function choose(list: string, act: string): Promise<HTMLElement> {
  const rows = await waitFor(() => {
    const found = within(screen.getByRole("table", { name: list })).getAllByRole("button", {
      name: /Ana Ruiz/u,
    });
    expect(found).toHaveLength(2);
    return found;
  });
  await fireEvent.click(rows[1] as HTMLElement);
  await fireEvent.click(await screen.findByRole("menuitem", { name: act }));
  return waitFor(() => {
    const dialog = document.querySelector<HTMLElement>('[role="dialog"], [role="alertdialog"]');
    expect(dialog).not.toBeNull();
    return dialog as HTMLElement;
  });
}

describe("the host of the person's identity provider (REL-6.2)", () => {
  test.each([1440, 390])("rel_6_2_people_and_their_folders_at_%s_px", async (width) => {
    draw(company(), "people", true, width);
    await waitFor(() => {
      expect(hosts()).toEqual([HOST, PARTNER_HOST, HOST, HOST, PARTNER_HOST]);
    });
  });

  test("rel_6_2_the_folders_of_administration_say_it_of_their_owner", async () => {
    draw(company(), "folders");
    await waitFor(() => expect(hosts()).toEqual([HOST, PARTNER_HOST]));
  });

  test("rel_6_2_each_dialog_that_opens_a_person_says_it", async () => {
    draw(company(), "people");
    const sessions = await choose("People", "See sessions");
    expect(sessions.textContent).toContain("Ana Ruiz");
    expect(hosts(sessions)).toEqual([PARTNER_HOST]);
    await fireEvent.click(
      within(sessions).getAllByRole("button", { name: "Close" })[0] as HTMLElement,
    );
    const forget = await choose("People", "Forget this person");
    expect(hosts(forget)).toEqual([PARTNER_HOST]);
    await fireEvent.click(within(forget).getByRole("button", { name: "Cancel" }));
    const reassign = await choose("Personal folders", "Reassign");
    expect(hosts(reassign)).toEqual([PARTNER_HOST]);
    const ana = await within(reassign).findByRole("checkbox", { name: "Ana Ruiz" });
    const described = document.getElementById(ana.getAttribute("aria-describedby") ?? "");
    expect(described?.textContent).toBe(`ana@example.invalid · ${HOST}`);
    expect(within(reassign).getByRole("checkbox", { name: "Luis Peña" })).toBeDefined();
  });

  test("rel_6_2_with_one_provider_nothing_of_it_is_shown", async () => {
    draw(company(), "people", false);
    await waitFor(() => expect(screen.getAllByText("Luis Peña")).toHaveLength(1));
    expect(hosts()).toEqual([]);
    expect(hosts(await choose("People", "See sessions"))).toEqual([]);
  });

  test("rel_6_2_an_issuer_that_is_no_address_is_shown_whole", () => {
    expect(hostOf({ issuer: "the company", subject: "ana" })).toBe("the company");
  });
});

describe("the identity providers in Health (REL-6.2, REL-5.8)", () => {
  /** Health with the providers of `states`, in order. */
  function health(states: readonly string[]) {
    return healthOf({
      identity_providers: states.map((state, index) => ({
        id: `i${String(index)}`,
        name: `Company ${String(index)}`,
        state,
        checked_at: "2026-12-18T09:59:30Z",
      })),
    });
  }

  test("rel_6_2_health_has_one_row_for_each_with_its_name_and_its_state", async () => {
    const library = new Library([]);
    library.installation.health = health(["reachable", "unreachable", "unreachable"]);
    draw(library, "health");
    await screen.findByText("Company 0");
    const card = screen.getByRole("article", { name: "Identity provider" });
    const rows = within(card).getAllByRole("listitem");
    expect(rows.map((row) => row.querySelector(".ceyx-strong")?.textContent)).toEqual([
      "Company 0",
      "Company 1",
      "Company 2",
    ]);
    expect(within(rows[0] as HTMLElement).getByText("Reachable")).toBeDefined();
    expect(within(rows[1] as HTMLElement).getByText("Unreachable")).toBeDefined();
    expect(within(card).getAllByText(/^(Reachable|Unreachable)$/u)).toHaveLength(3);
    expect(screen.getByText("2 things need attention")).toBeDefined();
  });

  test("rel_6_2_with_one_health_stays_as_it_is", async () => {
    const library = new Library([]);
    library.installation.health = health(["reachable"]);
    draw(library, "health");
    await screen.findByText("Reachable");
    expect(screen.queryByText("Company 0")).toBeNull();
    expect(screen.getByText("Everything works")).toBeDefined();
  });
});

describe("the room of a row for the lines it holds (UXQ-1.5, DSG-11.2)", () => {
  /** How many lines each list of the area leaves room for. */
  function lines(): string[] {
    return [...document.querySelectorAll<HTMLElement>(".ceyx-list")].map((list) =>
      list.style.getPropertyValue("--lines"),
    );
  }

  test.each([
    [1440, true, ["3", "2"]],
    [390, true, ["3", "3"]],
    [320, true, ["3", "4"]],
    [320, false, ["2", "3"]],
    [1440, false, ["2", "2"]],
  ] as const)("uxq_1_5_people_at_%s_px_with_several_%s", async (width, several, expected) => {
    draw(company(), "people", several, width);
    await waitFor(() => expect(lines()).toEqual(expected));
  });

  test.each([
    [1440, "2"],
    [390, "3"],
  ] as const)("uxq_1_5_every_folder_at_%s_px", async (width, expected) => {
    draw(company(), "folders", true, width);
    await waitFor(() => expect(lines()).toEqual([expected]));
  });
});

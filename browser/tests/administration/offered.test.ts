// @vitest-environment jsdom
// What another person changed in the open folder, offered and shown (NAV-21.17), in Folders and in
// Folders of Administration: the test cases 16 to 20 that a test in jsdom can show.
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";

import "../base_components/resize_observer";
import FolderView from "../../src/administration/folders/FolderView.svelte";
import FoldersArea from "../../src/administration/folders/FoldersArea.svelte";
import { VisitView } from "../../src/administration/folders/visit.svelte";
import { READ_EVERY } from "../../src/administration/folders/watch";
import { KnownPeople } from "../../src/administration/people/known.svelte";
import { NOTICE_DELAY } from "../../src/base_components";
import { ServerCalls } from "../../src/server_client/calls/index";
import { Library, entry, folder, identity, notFound } from "./library";
import { TestPorts, english, id } from "./ports.svelte";

/** What the person may do everywhere in the invented library. */
const MAY = ["view", "favorites", "folders", "create", "organize", "delete"];

let library: Library;
let ports: TestPorts;
let visit: VisitView;

beforeEach(() => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  globalThis.innerWidth = 800;
  library = new Library(
    [folder("f_sales", "Sales", MAY), folder("f_north", "North", MAY, { parent: "f_sales" })],
    [entry("d_budget", "Budget", "f_sales", MAY), entry("d_cash", "Cash", "f_sales", MAY)],
  );
  ports = new TestPorts(library);
  visit = new VisitView();
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

/** Draws Folders with Sales open, once its list, which holds `first`, is shown. */
async function drawSales(first = "Budget"): Promise<void> {
  const called = await new ServerCalls(library.ports()).library().folder(id("f_sales"), "act");
  if (called.kind !== "document") {
    throw new Error("no folder");
  }
  render(FolderView, { props: { ports: ports.ports, folder: called.value, visit } });
  await screen.findByText(first);
}

/** Another person adds the dashboard `name`, with the identifier `added`, to Sales. */
function add(added: string, name: string): void {
  library.entries = [...library.entries, entry(added, name, "f_sales", MAY)].sort((one, other) =>
    String(one["name"]).localeCompare(String(other["name"])),
  );
}

/** Another person names the entry `renamed` as `name`. */
function rename(renamed: string, name: string): void {
  library.entries = library.entries.map((each) =>
    each["id"] === renamed ? { ...each, name, identity: identity("c7") } : each,
  );
}

/** The stream names Sales, and its reading is done. */
async function changed(): Promise<void> {
  ports.news.tell(id("f_sales"));
  await vi.advanceTimersByTimeAsync(0);
}

/** The line of the offer, in English; none when nothing is offered. */
function offered(): string | undefined {
  return ports.offered === undefined ? undefined : english(ports.offered.message);
}

/** The rows drawn, each as its name and its chip. */
function rows(): string[] {
  return [...screen.getByRole("table").querySelectorAll("[data-key] .ceyx-named")].map((name) =>
    [...name.children].map((part) => part.textContent.trim()).join(" · "),
  );
}

/** The names of the rows with the color of a selected one. */
function tinted(): string[] {
  return [...document.querySelectorAll(".ceyx-tints[data-tinted] .ceyx-named > :first-child")].map(
    (name) => name.textContent.trim(),
  );
}

/** Another person adds "Annual plan" and renames Cash, and it is offered. */
async function offerTwo(): Promise<void> {
  add("d_plan", "Annual plan");
  rename("d_cash", "Cash flow");
  await changed();
  await waitFor(() => {
    expect(offered()).toBe("2 changes in this folder");
  });
}

describe("the changes of another person in Folders (NAV-21.17)", () => {
  test("nav_21_17_the_test_case_16_they_are_offered_and_nothing_moves", async () => {
    await drawSales();
    const focused = screen.getByRole("heading", { level: 1 });
    await waitFor(() => {
      expect(document.activeElement).toBe(focused);
    });
    const before = rows();
    await offerTwo();
    expect(ports.offered?.names).toEqual(["Annual plan", "Cash flow"]);
    expect(rows()).toEqual(before);
    expect(document.activeElement).toBe(focused);
  });

  test("nav_21_17_the_test_case_17_shown_they_stand_out_for_a_while", async () => {
    await drawSales();
    await offerTwo();
    ports.offered?.onTake();
    await waitFor(() => {
      expect(rows()).toEqual(["North", "Annual plan · New", "Budget", "Cash flow · Changed"]);
    });
    expect(offered()).toBeUndefined();
    expect(tinted()).toEqual(["Annual plan", "Cash flow"]);
    await waitFor(() => {
      expect(document.activeElement?.textContent.trim()).toBe("Annual plan");
    });
    await vi.advanceTimersByTimeAsync(NOTICE_DELAY);
    expect(tinted()).toEqual([]);
    expect(rows()).toContain("Annual plan · New");
  });

  test("nav_21_17_none_in_sight_the_first_one_is_brought_into_it", async () => {
    await drawSales();
    await offerTwo();
    const below = new DOMRect(0, globalThis.innerHeight, 100, 40);
    const place = vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue(below);
    ports.offered?.onTake();
    await waitFor(() => {
      expect(document.activeElement?.textContent.trim()).toBe("Annual plan");
    });
    place.mockRestore();
  });

  test("nav_21_17_the_test_case_17_shown_as_cards_they_stand_out_too", async () => {
    visit.view = "cards";
    await drawSales();
    await offerTwo();
    ports.offered?.onTake();
    const card = await screen.findByRole("article", { name: "Annual plan" });
    expect(within(card).getByText("New")).toBeTruthy();
    expect(tinted()).toEqual(["Annual plan", "Cash flow"]);
    await waitFor(() => {
      expect(document.activeElement?.textContent.trim()).toBe("Annual plan");
    });
  });

  test("nav_21_17_when_items_only_left_the_focus_goes_to_the_heading", async () => {
    await drawSales();
    library.entries = library.entries.filter((each) => each["id"] !== "d_budget");
    await changed();
    await waitFor(() => {
      expect(offered()).toBe("1 change in this folder");
    });
    ports.offered?.onTake();
    await waitFor(() => {
      expect(rows()).toEqual(["North", "Cash"]);
      expect(document.activeElement).toBe(screen.getByRole("heading", { level: 1 }));
    });
  });

  test("nav_21_17_a_folder_added_is_in_the_list_and_in_what_is_known", async () => {
    await drawSales();
    library.folders = [...library.folders, folder("f_west", "West", MAY, { parent: "f_sales" })];
    await changed();
    await waitFor(() => {
      expect(offered()).toBe("1 change in this folder");
    });
    ports.offered?.onTake();
    await waitFor(() => {
      expect(rows()).toEqual(["North", "West · New", "Budget", "Cash"]);
    });
  });

  test("nav_21_17_the_test_case_18_an_own_rename_makes_no_offer", async () => {
    await drawSales();
    await fireEvent.click(screen.getByRole("button", { name: "Actions for Cash" }));
    await fireEvent.click(await screen.findByRole("menuitem", { name: english("item.rename") }));
    const dialog = await screen.findByRole("dialog");
    // The event of an act may come while the act is under way.
    await changed();
    await fireEvent.input(within(dialog).getByRole("textbox"), { target: { value: "Mine" } });
    await fireEvent.click(
      within(dialog).getByRole("button", { name: english("dialog.rename.confirm") }),
    );
    await changed();
    await screen.findByText("Mine");
    await vi.advanceTimersByTimeAsync(READ_EVERY * 2);
    await changed();
    expect(offered()).toBeUndefined();
  });

  test("nav_21_17_a_sort_takes_the_offer_in_and_looks_for_what_is_left", async () => {
    await drawSales();
    await offerTwo();
    await fireEvent.click(screen.getByRole("button", { name: english("folders.last_published") }));
    await waitFor(() => {
      expect(rows()).toContain("Annual plan");
      expect(offered()).toBeUndefined();
    });
    await vi.advanceTimersByTimeAsync(READ_EVERY);
    expect(offered()).toBeUndefined();
  });

  test("nav_21_17_load_more_after_the_offer_has_the_whole_part_read_again", async () => {
    library.entries = Array.from({ length: 120 }, (_, number) => {
      const place = String(number).padStart(3, "0");
      return entry(`d_${place}`, `Plan ${place}`, "f_sales", MAY);
    });
    await drawSales("Plan 000");
    rename("d_002", "Plan 002 of 2027");
    await changed();
    await waitFor(() => {
      expect(offered()).toBe("1 change in this folder");
    });
    await fireEvent.click(screen.getByRole("button", { name: /^Load 50 more/u }));
    const shown = (): string | null => screen.getByRole("table").getAttribute("aria-rowcount");
    const before = shown();
    await waitFor(() => {
      expect(shown()).not.toBe(before);
    });
    ports.offered?.onTake();
    await screen.findByText("Plan 002 of 2027");
    const limits = library.sent("GET", "/entries").map(({ query }) => query.get("limit"));
    expect(limits).toEqual(["50", "50", "50", "100"]);
    expect(Number(shown()) - Number(before)).toBe(50);
  });

  test("nav_21_17_the_test_case_19_closed_it_comes_back_with_another_change", async () => {
    await drawSales();
    await offerTwo();
    ports.offered?.onClose();
    expect(offered()).toBeUndefined();
    await vi.advanceTimersByTimeAsync(READ_EVERY);
    await changed();
    expect(offered()).toBeUndefined();
    await vi.advanceTimersByTimeAsync(READ_EVERY);
    rename("d_budget", "Budget of the year");
    await changed();
    await waitFor(() => {
      expect(offered()).toBe("3 changes in this folder");
    });
  });

  test("nav_21_17_the_test_case_20_a_folder_deleted_shows_what_its_address_answers", async () => {
    await drawSales();
    library.refusals.push(({ method }) => (method === "GET" ? notFound() : undefined));
    await changed();
    await waitFor(() => {
      expect(offered()).toBe("This folder changed");
    });
    expect(ports.offered?.names).toEqual([]);
    ports.offered?.onTake();
    await waitFor(() => {
      expect(ports.opened).toEqual(["again"]);
    });
  });

  test("nav_21_17_after_a_resync_any_folder_is_read_again", async () => {
    await drawSales();
    add("d_plan", "Annual plan");
    ports.news.tell(id("f_north"));
    await vi.advanceTimersByTimeAsync(READ_EVERY);
    expect(offered()).toBeUndefined();
    ports.news.tell(undefined);
    await waitFor(() => {
      expect(offered()).toBe("1 change in this folder");
    });
  });

  test("nav_21_17_another_folder_takes_the_offer_away", async () => {
    await drawSales();
    await offerTwo();
    cleanup();
    expect(offered()).toBeUndefined();
  });
});

describe("the changes of another person in Folders of Administration (NAV-21.17)", () => {
  /** Draws the area, under the heading of its frame, with Sales open. */
  async function drawArea(): Promise<void> {
    const known = new KnownPeople(ports.ports.calls);
    render(FoldersArea, { props: { ports: ports.ports, known } });
    await fireEvent.click(await screen.findByRole("button", { name: "Sales" }));
    await screen.findByText("Budget");
  }

  test("nav_21_17_there_too_the_focus_goes_to_the_heading_when_items_only_left", async () => {
    await drawArea();
    library.entries = library.entries.filter((each) => each["id"] !== "d_budget");
    await changed();
    await waitFor(() => {
      expect(offered()).toBe("1 change in this folder");
    });
    ports.offered?.onTake();
    await waitFor(() => {
      expect(rows()).toEqual(["North", "Cash"]);
      expect(document.activeElement?.id).toBe("area-heading");
    });
  });

  test("nav_21_17_there_too_a_folder_that_cannot_be_read_is_asked_for_again", async () => {
    await drawArea();
    library.refuse(({ method }) => method === "GET", notFound, 2);
    await changed();
    await waitFor(() => {
      expect(offered()).toBe("This folder changed");
    });
    add("d_plan", "Annual plan");
    ports.offered?.onTake();
    await waitFor(() => {
      expect(rows()).toEqual(["North", "Annual plan", "Budget", "Cash"]);
    });
  });

  test("nav_21_17_they_are_offered_in_the_open_folder_and_shown", async () => {
    await drawArea();
    await offerTwo();
    ports.offered?.onTake();
    await waitFor(() => {
      expect(rows()).toEqual(["North", "Annual plan · New", "Budget", "Cash flow · Changed"]);
      expect(document.activeElement?.textContent.trim()).toBe("Annual plan");
    });
  });
});

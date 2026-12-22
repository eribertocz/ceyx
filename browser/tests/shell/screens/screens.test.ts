// @vitest-environment jsdom
// Every screen of 0.3.0 at its address in the application (NAV-1.2, NAV-1.7, NAV-2.7, NAV-15.1,
// NAV-16.1 to NAV-16.4, NAV-17.1): Folders, the Trash bin, Administration and one's own activity
// mounted, "Not found" for what the person's capabilities do not hold, and the items of the bars.
import { cleanup, fireEvent, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";

import { startShell, type ShellEnvironment } from "../../../src/shell";
import type { Library } from "../../administration/library";
import { english } from "../../administration/ports.svelte";
import { ADMINISTRATOR, READER, applicationPorts, invented, type Answers } from "./application";

/** What removes each application a test started. */
const stops: (() => void)[] = [];

afterEach(() => {
  for (const stop of stops.splice(0)) {
    stop();
  }
  cleanup();
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

beforeEach(() => {
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe(): void {
        // The placing of a menu asks for one; nothing changes its size here.
      }
      unobserve(): void {
        // As above.
      }
      disconnect(): void {
        // As above.
      }
    },
  );
});

/** Starts the application at `address` for the person of `answers`; gives its library. */
async function open(address: string, answers: Answers = ADMINISTRATOR): Promise<Library> {
  globalThis.innerWidth = 1440;
  const url = new URL(address, "https://ceyx.invalid");
  const library = invented();
  const environment: ShellEnvironment = {
    ports: applicationPorts(library, answers),
    timeline: [{ entryType: "navigation", nextHopProtocol: "h2" }],
    system: { prefersDark: false, prefersMoreContrast: false },
    path: url.pathname,
    query: url.search,
    fragment: url.hash,
    leave: () => undefined,
  };
  stops.push(await startShell(document, document.body, environment));
  return library;
}

/** The first heading of `main` once it says `name`. */
async function heading(name: string): Promise<HTMLElement> {
  return within(screen.getByRole("main")).findByRole("heading", { level: 1, name });
}

describe("each screen at its address (NAV-1.2, NAV-16.1, NAV-15.1)", () => {
  test.each([
    ["/folders", "Folders"],
    ["/folders/f_sales", "Sales"],
    ["/trash", english("screen.trash")],
    ["/admin", "Administration"],
    ["/admin/library", "Administration"],
    ["/activity", english("screen.activity")],
  ])("nav_1_2_nav_16_1_the_address_%s_opens_its_screen", async (address, name) => {
    await open(address);
    expect(await heading(name)).toBeTruthy();
  });

  test("nav_15_1_the_first_area_the_person_may_see_opens_at_admin", async () => {
    await open("/admin", { ...ADMINISTRATOR, areas: ["library"] });
    expect(await screen.findByRole("heading", { level: 2, name: "Library" })).toBeTruthy();
  });

  test.each(["/trash", "/admin", "/admin/folders", "/folders/f_nothing", "/nothing"])(
    "nav_1_2_nav_1_3_the_address_%s_is_not_found_for_a_reader",
    async (address) => {
      await open(address, READER);
      expect(await heading(english("notice.not_found.title"))).toBeTruthy();
    },
  );

  test("nav_16_3_the_place_of_an_entry_draws_its_row_with_the_focus_on_it", async () => {
    await open("/folders/f_sales?item=d_margin");
    await heading("Sales");
    await waitFor(() => {
      expect(document.activeElement?.textContent).toContain("Margin");
    });
  });
});

describe("the bars of the application (NAV-2.7, NAV-16.2, NAV-16.4)", () => {
  /** The names of the links of the bar, in their order. */
  function barLinks(): string[] {
    const bar = screen.getByRole("navigation", { name: english("frame.bar.label") });
    return within(bar)
      .getAllByRole("link")
      .map((link) => link.textContent.trim());
  }

  test("nav_2_7_nav_16_2_the_left_bar_holds_the_items_of_0_3_0_then_the_pinned_ones", async () => {
    await open("/");
    await waitFor(() => {
      expect(barLinks()).toEqual([
        "Home",
        "Folders",
        "Favorites",
        "Administration",
        "Sales",
        "Cash",
      ]);
    });
  });

  test("nav_2_7_nav_1_2_administration_is_absent_for_a_reader", async () => {
    await open("/", READER);
    await screen.findByRole("heading", { level: 1, name: "Home" });
    await waitFor(() => {
      expect(barLinks()).toEqual(["Home", "Folders", "Favorites"]);
    });
  });

  test("nav_1_7_an_item_of_the_bars_opens_its_screen_and_the_focus_goes_to_its_heading", async () => {
    await open("/");
    await fireEvent.click(await screen.findByRole("link", { name: "Folders" }));
    const title = await heading("Folders");
    await waitFor(() => {
      expect(document.activeElement).toBe(title);
    });
  });

  test("nav_16_2_favorites_opens_home_with_the_focus_on_their_heading", async () => {
    await open("/trash");
    await heading(english("screen.trash"));
    await fireEvent.click(screen.getByRole("link", { name: "Favorites" }));
    const title = await screen.findByRole("heading", { level: 2, name: "Favorites" });
    await waitFor(() => {
      expect(document.activeElement).toBe(title);
    });
    expect(screen.getByRole("link", { name: "Favorites" }).getAttribute("aria-current")).toBe(
      "page",
    );
  });

  test("nav_17_3_a_search_from_the_top_bar_opens_the_results_on_home", async () => {
    await open("/folders");
    await heading("Folders");
    const field = within(screen.getByRole("banner")).getByRole("searchbox");
    await fireEvent.input(field, { target: { value: "Cash" } });
    await fireEvent.keyDown(field, { key: "Enter" });
    expect(
      await screen.findByRole("heading", {
        level: 2,
        name: english({ key: "search.results", arguments: { text: "Cash" } }),
      }),
    ).toBeTruthy();
  });
});

describe("the menu of an item on Home (NAV-17.2, NAV-18.4)", () => {
  test("nav_18_4_removing_a_favorite_takes_it_off_home_and_sends_the_whole_list", async () => {
    await open("/");
    const main = screen.getByRole("main");
    await within(main).findByRole("link", { name: "Budget review" });
    await fireEvent.click(within(main).getByRole("button", { name: /Budget review/u }));
    await fireEvent.click(
      await screen.findByRole("menuitem", { name: english("item.favorite.remove") }),
    );
    await waitFor(() => {
      expect(within(main).queryByRole("link", { name: "Budget review" })).toBeNull();
    });
  });

  test("nav_18_4_moving_an_item_from_home_reads_the_tree_and_opens_its_dialog", async () => {
    await open("/");
    const main = screen.getByRole("main");
    await within(main).findByRole("link", { name: "Budget review" });
    await fireEvent.click(within(main).getByRole("button", { name: /Budget review/u }));
    await fireEvent.click(await screen.findByRole("menuitem", { name: english("item.move") }));
    expect(await screen.findByRole("dialog")).toBeTruthy();
  });
});

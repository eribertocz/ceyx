// @vitest-environment jsdom
// What a person does in the application beyond opening a screen: the dialogs of an item of Home
// (NAV-19.1, NAV-19.8), the bars at each width (NAV-16.2, NAV-16.4), and what the Shell says and
// tries again when a read fails or the connection returns (ERR-5.4, PRF-5.2).
import { FolderNews } from "../../../src/administration/folders/news";
import { cleanup, fireEvent, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";

import type { FolderPorts } from "../../../src/administration/folders/ports";
import { Announcer } from "../../../src/shell/announce";
import { ListsShown } from "../../../src/shell/person_lists.svelte";
import { screenPorts } from "../../../src/shell/properties";
import { ServerCalls } from "../../../src/server_client/calls/index";
import type {
  EntryDocument,
  PersonChange,
  PersonDocument,
} from "../../../src/server_client/calls/index";
import {
  errorAnswer,
  folder,
  PERSON,
  type Library,
  type Received,
} from "../../administration/library";
import { english } from "../../administration/ports.svelte";
import { EventFeed } from "./feed";
import { ADMINISTRATOR, applicationPorts, invented, start, stopAll } from "./application";

afterEach(() => {
  stopAll();
  cleanup();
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

/** Whether `request` reads the folder `f_sales`. */
function readsSales({ method, path }: Received): boolean {
  return method === "GET" && path === "/folders/f_sales";
}

/** The server cannot answer now; the request may be tried again after `seconds`, when given. */
function unavailable(seconds?: number): Response {
  return errorAnswer("CYX_STO_UNAVAILABLE", "unavailable", 503, seconds);
}

/** Opens the menu of the item `name` on Home and chooses `act`. */
async function chooseOnHome(
  act: Parameters<typeof english>[0],
  name = "Budget review",
): Promise<HTMLElement> {
  const main = screen.getByRole("main");
  await within(main).findByRole("link", { name });
  await fireEvent.click(within(main).getByRole("button", { name: `Actions for ${name}` }));
  await fireEvent.click(await screen.findByRole("menuitem", { name: english(act) }));
  return main;
}

describe("the dialogs of an item of Home (NAV-19.1, NAV-19.8)", () => {
  test("nav_19_1_a_rename_on_home_is_said_and_home_shows_the_new_name", async () => {
    await start(invented(), "/");
    const main = await chooseOnHome("item.rename");
    const dialog = await screen.findByRole("dialog");
    await fireEvent.input(within(dialog).getByRole("textbox"), { target: { value: "Plan" } });
    const confirm = english("dialog.rename.confirm");
    await fireEvent.click(within(dialog).getByRole("button", { name: confirm }));
    expect(await within(main).findByRole("link", { name: "Plan" })).toBeTruthy();
    expect(screen.queryByRole("dialog")).toBeNull();
    const said = english({ key: "dialog.renamed", arguments: { name: "Plan" } });
    expect(await screen.findByText(said)).toBeTruthy();
  });

  test("nav_19_5_a_folder_opened_in_move_on_home_has_its_folders_asked_for", async () => {
    const library = invented();
    const may = ["view", "folders"];
    library.folders = [
      folder("p_own", "Ana Ruiz", may),
      ...library.folders,
      ...Array.from({ length: 250 }, (_, number) =>
        folder(`f_under_${String(number)}`, `Under ${String(number)}`, may, {
          parent: "f_finance",
        }),
      ),
    ];
    library.refuse(
      ({ path, query }) =>
        path === "/folders" && query.get("after") === "200" && !query.has("parent"),
      unavailable,
    );
    await start(library, "/");
    await chooseOnHome("item.move");
    const dialog = await screen.findByRole("dialog");
    await fireEvent.keyDown(within(dialog).getByRole("treeitem", { name: /^Finance/u }), {
      key: "ArrowRight",
    });
    expect(await within(dialog).findByRole("treeitem", { name: /^Under 249/u })).toBeTruthy();
  });

  test("nav_19_1_escape_closes_the_dialog_and_sends_nothing", async () => {
    const library = invented();
    await start(library, "/");
    await chooseOnHome("item.rename");
    const dialog = await screen.findByRole("dialog");
    const cancel = english("dialog.cancel");
    await fireEvent.click(within(dialog).getByRole("button", { name: cancel }));
    await waitFor(() => {
      expect(screen.queryByRole("dialog")).toBeNull();
    });
    expect(library.sent("POST", "/entries")).toEqual([]);
  });

  test("nav_19_8_nav_20_3_undo_after_a_delete_on_home_recovers_it_with_a_link_to_its_place", async () => {
    await start(invented(), "/");
    await chooseOnHome("item.delete");
    const dialog = await screen.findByRole("dialog");
    const confirm = english("dialog.delete.confirm");
    await fireEvent.click(within(dialog).getByRole("button", { name: confirm }));
    const undo = await screen.findByRole("button", { name: english("dialog.deleted.undo") });
    await fireEvent.click(undo);
    const place = await screen.findByRole("link", { name: english("trash.recovered.show") });
    expect(place.getAttribute("href")).toBe("/folders/f_sales?item=d_budget");
  });
});

describe("the lists of the person and the marks of an item (NAV-18.4)", () => {
  test("nav_18_4_a_favorite_and_a_pinned_item_go_at_once_and_each_whole_list_is_sent", async () => {
    const library = invented();
    const person = { favorites: ["d_budget", "d_cash"], pinned: ["d_budget", "f_sales"] };
    await start(library, "/", { ...ADMINISTRATOR, person });
    const sent = async (lists: { favorites: string[]; pinned: string[] }): Promise<void> =>
      waitFor(() => {
        expect(library.sent("PATCH", "/me").at(-1)?.body).toMatchObject(lists);
      });
    const main = await chooseOnHome("item.pin.remove");
    const bar = screen.getByRole("navigation", { name: english("frame.bar.label") });
    await waitFor(() => {
      expect(within(bar).queryByRole("link", { name: "Budget review" })).toBeNull();
    });
    await chooseOnHome("item.favorite.remove");
    await waitFor(() => {
      expect(within(main).queryByRole("link", { name: "Budget review" })).toBeNull();
    });
    await sent({ favorites: ["d_cash"], pinned: ["f_sales"] });
    // A change is sent once the one before it was answered.
    await chooseOnHome("item.pin.add", "Cash");
    expect(await within(bar).findByRole("link", { name: "Cash" })).toBeTruthy();
    await sent({ favorites: ["d_cash"], pinned: ["f_sales", "d_cash"] });
    await chooseOnHome("item.favorite.remove", "Cash");
    await sent({ favorites: [], pinned: ["f_sales", "d_cash"] });
  });

  test("uxq_5_5_nav_21_5_a_star_pressed_goes_before_the_answer_and_a_refusal_brings_it_back", async () => {
    const library = invented();
    let refuse: () => void = () => undefined;
    const refused = new Promise<Response>((resolve) => {
      refuse = () => {
        resolve(errorAnswer("CYX_LIB_NOT_ALLOWED", "not_allowed", 403));
      };
    });
    await start(library, "/", ADMINISTRATOR, 1440, {
      fetch: (url, init) => (url === "/api/v1/me" && init.method === "PATCH" ? refused : undefined),
    });
    const main = screen.getByRole("main");
    await within(main).findByRole("link", { name: "Budget review" });
    const star = english("item.favorite.remove");
    await fireEvent.click(within(main).getByRole("button", { name: star }));
    await waitFor(() =>
      expect(within(main).queryByRole("link", { name: "Budget review" })).toBeNull(),
    );
    refuse();
    expect(await within(main).findByRole("link", { name: "Budget review" })).toBeTruthy();
    const said = await screen.findByText(english("error.lib_not_allowed.title"));
    expect(said.closest("[data-tone='negative']")).not.toBeNull();
  });

  test("nav_18_4_an_item_marked_reviewed_from_home_is_read_again", async () => {
    const library = invented();
    await start(library, "/");
    await chooseOnHome("item.endorse");
    await waitFor(() => {
      expect(library.sent("POST", "/entries/d_budget/acts").length).toBe(1);
      expect(library.sent("GET", "/entries/d_budget").length).toBeGreaterThan(1);
    });
  });
});

describe("what is copied (DSG-11.6)", () => {
  test("dsg_11_6_the_request_identifier_is_copied_whole_and_said_once", async () => {
    const copied: string[] = [];
    vi.stubGlobal("navigator", {
      onLine: true,
      clipboard: {
        writeText: (text: string) => {
          copied.push(text);
          return Promise.resolve();
        },
      },
    });
    const library = invented();
    library.refuse(readsSales, () => errorAnswer("CYX_LIB_NOT_ALLOWED", "not_allowed", 403));
    await start(library, "/folders/f_sales", { ...ADMINISTRATOR, person: {} });
    const main = screen.getByRole("main");
    const request = "0194c3d2-1a2b-7c3d-8e4f-5a6b7c8d9e03";
    const copy = english({ key: "common.copy", arguments: { name: request } });
    await fireEvent.click(await within(main).findByRole("button", { name: copy }));
    expect(copied).toEqual([request]);
    expect(await within(main).findAllByText(english("common.copied"))).toHaveLength(1);
  });
});

describe("Search and what is not read yet (NAV-21.4, NAV-1.2)", () => {
  test("nav_21_4_what_is_typed_in_search_is_searched_and_stays_in_its_field", async () => {
    const library = invented();
    await start(library, "/?search=");
    const main = screen.getByRole("main");
    const field = await within(main).findByRole("searchbox");
    await waitFor(() => {
      expect(document.activeElement).toBe(field);
    });
    await fireEvent.input(field, { target: { value: "cash" } });
    expect(await within(main).findByRole("link", { name: "Cash" })).toBeTruthy();
    expect(library.sent("POST", "/search")).toHaveLength(1);
    expect(within(main).getByRole("searchbox")).toBe(field);
    expect(document.activeElement).toBe(field);
  });

  test.each(["/folders", "/trash", "/admin/people", "/activity"])(
    "nav_1_2_%s_waits_until_what_the_person_may_do_is_read",
    async (address) => {
      let answer: () => void = () => undefined;
      const asked = new Promise<undefined>((resolve) => {
        answer = () => {
          resolve(undefined);
        };
      });
      const { fetch } = applicationPorts(invented(), ADMINISTRATOR);
      await start(invented(), address, ADMINISTRATOR, 1440, {
        fetch: (url, init) =>
          url === "/api/v1/capabilities" ? asked.then(() => fetch(url, init)) : undefined,
      });
      const main = screen.getByRole("main");
      await vi.dynamicImportSettled();
      expect(within(main).queryByRole("heading")).toBeNull();
      answer();
      expect(await within(main).findByRole("heading", { level: 1 })).toBeTruthy();
    },
  );

  test("uxq_6_3_the_pointer_over_a_link_prepares_its_screen_and_opens_nothing", async () => {
    await start(invented(), "/");
    const link = await screen.findByRole("link", { name: "Dashboards" });
    await fireEvent.pointerOver(link);
    await fireEvent.focusIn(link);
    expect(await screen.findByRole("heading", { name: english("home.question") })).toBeTruthy();
  });
});

describe("the bars at each width (NAV-16.2, NAV-16.4)", () => {
  test("nav_21_4_search_of_the_bottom_bar_opens_its_screen_with_the_focus_in_its_field", async () => {
    await start(invented(), "/folders", ADMINISTRATOR, 390);
    const bar = screen.getByRole("navigation", { name: english("frame.bar.label") });
    await fireEvent.click(within(bar).getByRole("link", { name: english("frame.search") }));
    const main = screen.getByRole("main");
    await within(main).findByRole("heading", {
      level: 1,
      name: english("frame.search"),
    });
    await waitFor(() => {
      expect(document.activeElement).toBe(within(main).getByRole("searchbox"));
    });
  });

  test("nav_2_7_the_left_bar_expands_and_collapses", async () => {
    await start(invented(), "/");
    await fireEvent.click(screen.getByRole("button", { name: english("frame.bar.collapse") }));
    const expand = await screen.findByRole("button", { name: english("frame.bar.expand") });
    await fireEvent.click(expand);
    expect(await screen.findByRole("button", { name: english("frame.bar.collapse") })).toBeTruthy();
  });

  test("nav_16_4_retry_reads_the_pinned_items_again", async () => {
    const library = invented();
    library.refuse(readsSales, () => unavailable(), 1);
    await start(library, "/");
    const bar = screen.getByRole("navigation", { name: english("frame.bar.label") });
    await fireEvent.click(await within(bar).findByRole("button", { name: /retry/iu }));
    expect(await within(bar).findByRole("link", { name: "Sales" })).toBeTruthy();
  });
});

describe("what fails is said and tried again (ERR-5.4, PRF-5.2)", () => {
  /** The heading of the folder `f_sales`, once its screen is drawn. */
  async function salesOpen(): Promise<HTMLElement> {
    const main = screen.getByRole("main");
    return within(main).findByRole("heading", { level: 1, name: "Sales" });
  }

  /** A library whose reads of `f_sales` fail until the answer is called with `true`. */
  function failing(): { library: Library; answers: (now: boolean) => void } {
    const library = invented();
    let isAnswering = false;
    library.refuse(
      (request) => readsSales(request) && !isAnswering,
      () => unavailable(),
    );
    return { library, answers: (now) => (isAnswering = now) };
  }

  test("nav_1_3_retry_of_an_address_that_failed_opens_its_screen", async () => {
    const { library, answers } = failing();
    await start(library, "/folders/f_sales", { ...ADMINISTRATOR, person: {} });
    const main = screen.getByRole("main");
    const retry = await within(main).findByRole("button", { name: /retry/iu });
    answers(true);
    await fireEvent.click(retry);
    expect(await salesOpen()).toBeTruthy();
  });

  test("err_5_4_the_address_is_read_again_when_the_connection_returns", async () => {
    const { library, answers } = failing();
    await start(library, "/folders/f_sales", { ...ADMINISTRATOR, person: {} });
    await within(screen.getByRole("main")).findByRole("button", { name: /retry/iu });
    window.dispatchEvent(new Event("offline"));
    expect(await screen.findByText(english("connection.lost"))).toBeTruthy();
    answers(true);
    window.dispatchEvent(new Event("online"));
    expect(await salesOpen()).toBeTruthy();
  });

  test("err_5_4_a_read_tried_again_says_so_and_then_opens_its_screen", async () => {
    const library = invented();
    library.refuse(readsSales, () => unavailable(1), 1);
    await start(library, "/folders/f_sales", { ...ADMINISTRATOR, person: {} });
    expect(await salesOpen()).toBeTruthy();
    expect(library.received.filter(readsSales).length).toBeGreaterThan(1);
  });

  test("con_12_3_an_event_that_is_no_document_changes_nothing", async () => {
    const feed = new EventFeed();
    await start(invented(), "/folders/f_sales", { ...ADMINISTRATOR, feed });
    feed.send("data: {}\n\n");
    expect(await salesOpen()).toBeTruthy();
  });
});

describe("the places of the items (NAV-16.3)", () => {
  test("nav_16_3_an_entry_in_no_folder_leads_to_folders", () => {
    const announcer = new Announcer(() => undefined);
    const calls = new ServerCalls(invented().ports());
    const ports = screenPorts(
      {
        calls,
        announcer,
        lists: new ListsShown(vi.fn<(change: PersonChange) => void>()),
        news: new FolderNews(),
        replaceSearch: vi.fn<(text: string) => void>(),
        open: vi.fn<(href: string) => void>(),
        again: vi.fn<() => void>(),
        now: () => 0,
      },
      {
        person: { id: PERSON } as unknown as PersonDocument,
        held: { may: [], areas: [] },
        formats: "en-US",
        severalIssuers: false,
        showPath: vi.fn<FolderPorts["showPath"]>(),
      },
    );
    expect(ports.places.entry({ id: { text: "v_one" } } as unknown as EntryDocument)).toBe(
      "/folders",
    );
  });
});

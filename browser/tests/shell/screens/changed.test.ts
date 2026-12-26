// @vitest-environment jsdom
// What another person changed, in the whole application (NAV-21.17, CON-14.13): the event of the
// stream, the offer over the screen, said once, behind a notice, and gone with its folder.
import { cleanup, fireEvent, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, test } from "vitest";

import "../../base_components/resize_observer";
import { type Library, entry } from "../../administration/library";
import { ADMINISTRATOR, invented, start, stopAll } from "./application";
import { EventFeed } from "./feed";

/** What "Sales" offers once another dashboard is in it. */
const OFFERED = "1 change in this folder";

let library: Library;
let feed: EventFeed;

beforeEach(async () => {
  library = invented();
  feed = new EventFeed();
  await start(library, "/folders/f_sales", { ...ADMINISTRATOR, feed });
  await within(screen.getByRole("main")).findByText("Margin");
});

afterEach(() => {
  stopAll();
  cleanup();
});

/** Another person adds "Net income" to Sales, `say` says it, and the offer comes. */
async function offered(say = () => feed.changed("f_sales")): Promise<HTMLElement> {
  library.entries.push(entry("d_net", "Net income", "f_sales", ["view"]));
  say();
  return waitFor(() => {
    const offer = document.querySelector<HTMLElement>('[data-component="offer"]');
    if (offer === null) {
      throw new Error("no offer");
    }
    return offer;
  });
}

describe("the offer of what another person changed (NAV-21.17)", () => {
  test("nav_21_17_it_comes_with_the_event_is_said_once_and_shows_the_change", async () => {
    const offer = await offered();
    expect(within(offer).getByText(OFFERED)).toBeTruthy();
    expect(within(offer).getByText("Net income")).toBeTruthy();
    const region = document.querySelector('[aria-live="polite"]');
    expect(region?.textContent).toContain(OFFERED);
    expect(region?.textContent).not.toContain("Net income");
    expect(offer.closest("[aria-live]")).toBeNull();
    expect(offer.contains(document.activeElement)).toBe(false);
    await fireEvent.click(within(offer).getByRole("button", { name: "Show" }));
    expect(await screen.findByText("Net income")).toBeTruthy();
    expect(document.querySelector('[data-component="offer"]')).toBeNull();
  });

  test("nav_21_17_the_test_case_19_a_notice_takes_its_place_while_it_is_shown", async () => {
    await offered();
    const main = screen.getByRole("main");
    await fireEvent.click(within(main).getByRole("button", { name: "Actions for Margin" }));
    await fireEvent.click(await screen.findByRole("menuitem", { name: "Add to favorites" }));
    await waitFor(() => {
      expect(document.querySelector('[data-part="act"]')).not.toBeNull();
      expect(document.querySelector('[data-component="offer"]')).toBeNull();
    });
    const notice = document.querySelector<HTMLElement>('[data-part="act"]');
    await fireEvent.click(within(notice ?? main).getByRole("button", { name: "Close" }));
    await waitFor(() => {
      expect(document.querySelector('[data-component="offer"]')).not.toBeNull();
    });
  });

  test("con_14_9_events_lost_have_the_open_folder_read_again", async () => {
    const offer = await offered(() => {
      feed.lost();
    });
    expect(within(offer).getByText(OFFERED)).toBeTruthy();
  });

  test("nav_21_17_escape_in_it_closes_it", async () => {
    const offer = await offered();
    await fireEvent.keyDown(within(offer).getByRole("button", { name: "Show" }), { key: "Escape" });
    await waitFor(() => {
      expect(document.querySelector('[data-component="offer"]')).toBeNull();
    });
  });
});

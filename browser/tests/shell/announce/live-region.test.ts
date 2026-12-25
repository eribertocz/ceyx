// @vitest-environment jsdom
// The live region of a screen, drawn (NAV-6.9): one polite live region and no alert; a notice in
// it that stays at least 10 s and never takes the focus (navigation test case 37); the focus moved
// to the heading of the new screen and the change said once (NAV-6.2); an error said once, in
// place (ERR-5.6, errors test case 10); one notice while the connection is lost and requests tried
// again when it returns (ERR-5.4, errors test case 22); and what an act did, shown for a while
// (NAV-21.6).
import { cleanup, fireEvent, render, within } from "@testing-library/svelte";
import { flushSync } from "svelte";
import { afterEach, describe, expect, test, vi } from "vitest";

import { NOTICE_DELAY } from "../../../src/base_components";
import {
  Announcer,
  LiveRegion,
  focusHeadingOf,
  watchConnection,
} from "../../../src/shell/announce";
import { catalogOf, formatText, type TextKey } from "../../../src/texts";

afterEach(() => {
  cleanup();
  document.body.replaceChildren();
  vi.useRealTimers();
});

/** The English text of `key`. */
function english(key: TextKey): string {
  const outcome = formatText(catalogOf("en"), key, {});
  return outcome.ok ? outcome.text : key;
}

/** The live region drawn for `announcer`, with the element that holds it. */
function drawRegion(announcer: Announcer): HTMLElement {
  const { container } = render(LiveRegion, { props: { announcer } });
  return container;
}

/** The one polite live region inside `container`. */
function regionIn(container: HTMLElement): HTMLElement {
  const regions = container.querySelectorAll<HTMLElement>('[aria-live="polite"]');
  expect(regions).toHaveLength(1);
  const [region] = regions;
  if (region === undefined) {
    throw new Error("no live region");
  }
  return region;
}

/** A screen with its heading and a button, put in the body. */
function screenWith(heading: string): HTMLElement {
  const screen = document.createElement("section");
  const title = document.createElement("h1");
  title.textContent = heading;
  const button = document.createElement("button");
  button.textContent = "Act";
  screen.append(title, button);
  document.body.append(screen);
  return screen;
}

describe("the live region of a screen (NAV-6.9, navigation test case 37)", () => {
  test("nav_6_9_each_screen_has_one_polite_live_region_and_no_alert", () => {
    const container = drawRegion(new Announcer(() => undefined));
    expect(regionIn(container).getAttribute("aria-live")).toBe("polite");
    expect(container.querySelector('[role="alert"]')).toBeNull();
  });

  test("nav_6_9_a_notice_stays_at_least_10_s_and_the_focus_does_not_move", () => {
    vi.useFakeTimers();
    const announcer = new Announcer(() => undefined);
    const container = drawRegion(announcer);
    const button = within(screenWith("Home")).getByRole("button");
    button.focus();
    flushSync(() => announcer.connection("lost"));
    vi.advanceTimersByTime(10_000);
    flushSync();
    expect(within(regionIn(container)).getByText(english("connection.lost"))).toBeDefined();
    expect(document.activeElement).toBe(button);
  });

  test("nav_6_9_a_notice_goes_when_it_is_dismissed", async () => {
    const announcer = new Announcer(() => undefined);
    const container = drawRegion(announcer);
    flushSync(() => announcer.connection("lost"));
    await fireEvent.click(within(container).getByRole("button", { name: english("common.close") }));
    expect(within(container).queryByText(english("connection.lost"))).toBeNull();
  });
});

describe("after a navigation (NAV-6.2)", () => {
  test("nav_6_2_the_focus_moves_to_the_heading_of_the_new_screen", () => {
    const screen = screenWith("Preferences");
    expect(focusHeadingOf(screen)).toBe("Preferences");
    expect(document.activeElement).toBe(within(screen).getByRole("heading"));
  });

  test("nav_6_2_the_change_is_announced_once_through_the_live_region", () => {
    const announcer = new Announcer(() => undefined);
    const container = drawRegion(announcer);
    flushSync(() => announcer.navigated(screenWith("Preferences")));
    expect(within(regionIn(container)).getAllByText("Preferences")).toHaveLength(1);
    expect(document.activeElement?.textContent).toBe("Preferences");
  });

  test("nav_6_2_a_heading_that_is_not_focusable_becomes_focusable_by_script_only", () => {
    const screen = screenWith("Home");
    focusHeadingOf(screen);
    expect(within(screen).getByRole("heading").getAttribute("tabindex")).toBe("-1");
  });

  test("nav_6_2_a_heading_that_is_focusable_keeps_its_place_in_the_order", () => {
    const screen = screenWith("Home");
    const heading = within(screen).getByRole("heading");
    heading.setAttribute("tabindex", "0");
    focusHeadingOf(screen);
    expect(heading.getAttribute("tabindex")).toBe("0");
    expect(document.activeElement).toBe(heading);
  });

  test("nav_6_2_a_screen_without_a_heading_moves_no_focus_and_says_nothing", () => {
    const announcer = new Announcer(() => undefined);
    const container = drawRegion(announcer);
    const screen = document.createElement("section");
    document.body.append(screen);
    flushSync(() => announcer.navigated(screen));
    expect(document.activeElement).toBe(document.body);
    expect(regionIn(container).textContent?.trim()).toBe("");
  });
});

describe("errors announced (ERR-5.6, errors test case 10)", () => {
  test("err_5_6_an_error_is_announced_once_in_place_without_moving_the_focus", () => {
    const announcer = new Announcer(() => undefined);
    const container = drawRegion(announcer);
    const button = within(screenWith("Home")).getByRole("button");
    button.focus();
    flushSync(() => announcer.error("request-1", "error.act_unavailable.title"));
    flushSync(() => announcer.error("request-1", "error.act_unavailable.title"));
    const title = english("error.act_unavailable.title");
    expect(within(regionIn(container)).getAllByText(title)).toHaveLength(1);
    expect(document.activeElement).toBe(button);
  });

  test("err_5_6_an_error_that_changes_the_whole_screen_moves_the_focus_to_its_heading", () => {
    const announcer = new Announcer(() => undefined);
    const container = drawRegion(announcer);
    const screen = screenWith("Not available");
    flushSync(() => announcer.screenError(screen, "request-2", "error.act_unavailable.title"));
    expect(document.activeElement).toBe(within(screen).getByRole("heading"));
    const title = english("error.act_unavailable.title");
    expect(within(regionIn(container)).getAllByText(title)).toHaveLength(1);
  });
});

describe("the connection lost (ERR-5.4, errors test case 22)", () => {
  test("err_5_4_one_notice_while_lost_and_requests_tried_again_when_it_returns", () => {
    const retry = vi.fn<() => void>();
    const announcer = new Announcer(retry);
    const container = drawRegion(announcer);
    const stop = watchConnection(window, true, (event) => announcer.connection(event));
    flushSync(() => {
      window.dispatchEvent(new Event("offline"));
      window.dispatchEvent(new Event("offline"));
    });
    expect(within(container).getAllByText(english("connection.lost"))).toHaveLength(1);
    expect(retry).not.toHaveBeenCalled();
    flushSync(() => window.dispatchEvent(new Event("online")));
    expect(retry).toHaveBeenCalledTimes(1);
    expect(within(container).queryByText(english("connection.lost"))).toBeNull();
    expect(within(container).getAllByText(english("connection.back"))).toHaveLength(1);
    stop();
    flushSync(() => window.dispatchEvent(new Event("offline")));
    expect(within(container).queryByText(english("connection.lost"))).toBeNull();
  });

  test("err_5_4_a_screen_opened_offline_shows_the_notice_at_once", () => {
    const announcer = new Announcer(() => undefined);
    const container = drawRegion(announcer);
    const stop = watchConnection(window, false, (event) => announcer.connection(event));
    flushSync();
    expect(within(container).getAllByText(english("connection.lost"))).toHaveLength(1);
    stop();
  });
});

describe("what an act says and the notice with its action (NAV-18.4, NAV-19.8, NAV-20.3)", () => {
  test("nav_18_4_say_puts_a_text_of_the_catalog_in_the_polite_region_once", () => {
    const announcer = new Announcer(() => undefined);
    const region = regionIn(drawRegion(announcer));
    announcer.say({ key: "item.favorite.added", arguments: { name: "Budget review" } });
    flushSync();
    expect(region.textContent).toContain("Budget review added to favorites.");
    expect(region.querySelectorAll(".ceyx-hidden")).toHaveLength(1);
  });

  test("nav_17_3_say_puts_words_already_written_in_the_polite_region", () => {
    const announcer = new Announcer(() => undefined);
    const region = regionIn(drawRegion(announcer));
    announcer.say({ kind: "heading", heading: "3 more loaded" });
    flushSync();
    expect(region.textContent).toContain("3 more loaded");
  });

  test("nav_19_8_a_notice_with_a_button_does_its_act_when_pressed", async () => {
    const announcer = new Announcer(() => undefined);
    const region = regionIn(drawRegion(announcer));
    const pressed: string[] = [];
    announcer.notice({
      identity: "deleted d_1",
      tone: "positive",
      message: { key: "dialog.deleted", arguments: { name: "Budget review" } },
      action: { kind: "button", text: "dialog.deleted.undo", onPress: () => pressed.push("undo") },
    });
    flushSync();
    const undo = within(region).getByRole("button", { name: english("dialog.deleted.undo") });
    await fireEvent.click(undo);
    expect(pressed).toEqual(["undo"]);
    expect(document.activeElement).not.toBe(undo);
  });

  test("nav_20_3_a_notice_with_a_link_leads_to_its_place", () => {
    const announcer = new Announcer(() => undefined);
    const region = regionIn(drawRegion(announcer));
    announcer.notice({
      identity: "recovered d_1",
      tone: "positive",
      message: { key: "trash.recovered", arguments: { name: "Budget review" } },
      action: { kind: "link", text: "trash.recovered.show", href: "/folders/f_1?item=d_1" },
    });
    flushSync();
    const link = within(region).getByRole("link", { name: english("trash.recovered.show") });
    expect(link.getAttribute("href")).toBe("/folders/f_1?item=d_1");
  });
});

describe("what was done is also seen (NAV-21.6, navigation-depth test case 7)", () => {
  /** What the act `name` did, in `tone`. */
  function act(name: string, tone: "positive" | "negative" = "positive") {
    return {
      identity: `act ${name}`,
      tone,
      message: { key: "dialog.deleted", arguments: { name } },
    } as const;
  }

  /** The region of `announcer` with its clock held, and the notice of the last act in it. */
  function drawn(announcer: Announcer) {
    vi.useFakeTimers();
    const region = regionIn(drawRegion(announcer));
    return { region, notice: () => region.querySelector<HTMLElement>('[data-part="act"]') };
  }

  test("nav_21_6_a_notice_leaves_after_its_delay_and_the_focus_never_went_to_it", () => {
    const announcer = new Announcer(() => undefined);
    const { notice } = drawn(announcer);
    flushSync(() => announcer.notice(act("Budget")));
    expect(notice()?.textContent).toContain("Budget");
    expect(document.activeElement).toBe(document.body);
    vi.advanceTimersByTime(NOTICE_DELAY - 1);
    flushSync();
    expect(notice()).not.toBeNull();
    vi.advanceTimersByTime(1);
    flushSync();
    expect(notice()).toBeNull();
  });

  test("nav_21_6_the_test_case_7_it_stays_while_the_pointer_or_the_focus_is_in_it", async () => {
    const announcer = new Announcer(() => undefined);
    const { notice } = drawn(announcer);
    flushSync(() => announcer.notice(act("Budget")));
    for (const [arrives, leaves] of [
      [fireEvent.pointerEnter, fireEvent.pointerLeave],
      [fireEvent.focusIn, fireEvent.focusOut],
    ] as const) {
      await arrives(notice() ?? document.body);
      vi.advanceTimersByTime(20_000);
      flushSync();
      expect(notice()).not.toBeNull();
      await leaves(notice() ?? document.body);
    }
    vi.advanceTimersByTime(NOTICE_DELAY);
    flushSync();
    expect(notice()).toBeNull();
  });

  test("nav_21_6_the_next_one_takes_its_place_and_is_said_once", () => {
    const announcer = new Announcer(() => undefined);
    const { region } = drawn(announcer);
    flushSync(() => announcer.notice(act("Budget")));
    flushSync(() => announcer.notice(act("Cash")));
    expect(region.querySelectorAll('[data-part="act"]')).toHaveLength(1);
    expect(region.textContent).not.toContain("Budget");
    expect(region.textContent?.split("Cash")).toHaveLength(2);
  });

  test("nav_21_6_a_refusal_stays_until_it_is_dismissed", async () => {
    const announcer = new Announcer(() => undefined);
    const { region, notice } = drawn(announcer);
    flushSync(() => announcer.notice(act("Budget", "negative")));
    vi.advanceTimersByTime(NOTICE_DELAY * 3);
    flushSync();
    expect(notice()).not.toBeNull();
    await fireEvent.click(within(region).getByRole("button", { name: english("common.close") }));
    expect(notice()).toBeNull();
  });
});

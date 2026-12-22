// The logic of the live region of a screen, read from its files, so that no component is loaded
// here: what it says after a navigation (NAV-6.2), an error said once (ERR-5.6), the one notice of
// a lost connection and the retry when it returns (ERR-5.4), and notices that stay until they are
// dismissed (NAV-6.9).
import { describe, expect, test } from "vitest";

import { connectionChanged } from "../../../src/shell/announce/connection";
import {
  EMPTY_REGION,
  dismissNotice,
  say,
  sayError,
  showNotice,
  type RegionContent,
} from "../../../src/shell/announce/region";

/** The content after the connection is lost, from an empty region. */
function lostContent(): RegionContent {
  return connectionChanged("connected", EMPTY_REGION, "lost").content;
}

describe("what the live region says (NAV-6.2, NAV-6.9)", () => {
  test("nav_6_2_a_navigation_is_said_once_with_the_words_of_the_new_heading", () => {
    const content = say(EMPTY_REGION, { kind: "heading", heading: "Preferences" });
    expect(content.spoken).toEqual({
      sequence: 1,
      words: { kind: "heading", heading: "Preferences" },
    });
  });

  test("nav_6_2_two_navigations_to_the_same_screen_are_two_announcements", () => {
    const words = { kind: "heading", heading: "Home" } as const;
    const content = say(say(EMPTY_REGION, words), words);
    expect(content.spoken).toEqual({ sequence: 2, words });
  });

  test("nav_6_9_a_notice_stays_until_it_is_dismissed", () => {
    const shown = showNotice(EMPTY_REGION, {
      identity: "connection",
      tone: "warning",
      message: "connection.lost",
    });
    const later = say(shown, { kind: "heading", heading: "Home" });
    expect(later.notices).toEqual(shown.notices);
    expect(dismissNotice(later, "connection").notices).toEqual([]);
  });

  test("nav_6_9_the_same_notice_shown_again_is_not_said_again", () => {
    const notice = { identity: "connection", tone: "warning", message: "connection.lost" } as const;
    const shown = showNotice(EMPTY_REGION, notice);
    expect(showNotice(shown, notice)).toBe(shown);
  });
  test("nav_6_9_a_new_message_about_the_same_thing_replaces_the_notice_in_its_place", () => {
    const first = { identity: "connection", tone: "warning", message: "connection.lost" } as const;
    const other = { identity: "other", tone: "warning", message: "connection.lost" } as const;
    const second = { ...first, message: "connection.back" } as const;
    const content = showNotice(showNotice(showNotice(EMPTY_REGION, first), other), second);
    expect(content.notices).toEqual([second, other]);
  });
});

describe("errors announced once, in place (ERR-5.6, errors test case 10)", () => {
  test("err_5_6_an_error_is_said_with_its_title", () => {
    const content = sayError(EMPTY_REGION, "request-1", "error.act_unavailable.title");
    expect(content.spoken).toEqual({
      sequence: 1,
      words: { kind: "text", text: "error.act_unavailable.title" },
    });
  });

  test("err_5_6_the_same_error_is_said_once", () => {
    const once = sayError(EMPTY_REGION, "request-1", "error.act_unavailable.title");
    expect(sayError(once, "request-1", "error.act_unavailable.title")).toBe(once);
  });

  test("err_5_6_another_error_is_said_too", () => {
    const once = sayError(EMPTY_REGION, "request-1", "error.act_unavailable.title");
    expect(sayError(once, "request-2", "error.act_unavailable.title").spoken?.sequence).toBe(2);
  });
});

describe("the connection lost (ERR-5.4, errors test case 22)", () => {
  test("err_5_4_a_lost_connection_shows_one_notice_and_asks_no_retry", () => {
    const change = connectionChanged("connected", EMPTY_REGION, "lost");
    expect(change.status).toBe("lost");
    expect(change.retry).toBe(false);
    expect(change.content.notices).toEqual([
      { identity: "connection", tone: "warning", message: "connection.lost" },
    ]);
  });

  test("err_5_4_losing_it_again_while_lost_keeps_the_one_notice", () => {
    const content = lostContent();
    const change = connectionChanged("lost", content, "lost");
    expect(change).toEqual({ status: "lost", content, retry: false });
  });

  test("err_5_4_when_it_returns_the_notice_says_so_and_requests_are_tried_again", () => {
    const change = connectionChanged("lost", lostContent(), "returned");
    expect(change.status).toBe("connected");
    expect(change.retry).toBe(true);
    expect(change.content.notices).toEqual([
      { identity: "connection", tone: "positive", message: "connection.back" },
    ]);
  });

  test("err_5_4_a_return_after_the_notice_was_dismissed_still_tries_again", () => {
    const dismissed = dismissNotice(lostContent(), "connection");
    const change = connectionChanged("lost", dismissed, "returned");
    expect(change.retry).toBe(true);
    expect(change.content.notices).toHaveLength(1);
  });

  test("err_5_4_a_return_while_connected_changes_nothing", () => {
    expect(connectionChanged("connected", EMPTY_REGION, "returned")).toEqual({
      status: "connected",
      content: EMPTY_REGION,
      retry: false,
    });
  });
});

describe("a notice with its action (NAV-19.8, NAV-20.3)", () => {
  test("nav_19_8_the_same_notice_with_another_action_replaces_the_one_shown", () => {
    const undo = { kind: "button", text: "dialog.deleted.undo", onPress: () => undefined } as const;
    const notice = {
      identity: "deleted",
      tone: "positive",
      message: "dialog.deleted.undo",
      action: undo,
    } as const;
    const first = showNotice(EMPTY_REGION, notice);
    const same = showNotice(first, { ...notice });
    expect(same).toBe(first);
    const other = showNotice(first, {
      identity: "deleted",
      tone: "positive",
      message: "dialog.deleted.undo",
      action: { kind: "link", text: "trash.recovered.show", href: "/trash" },
    });
    expect(other.notices).toHaveLength(1);
    expect(other.notices[0]?.action?.kind).toBe("link");
  });
});

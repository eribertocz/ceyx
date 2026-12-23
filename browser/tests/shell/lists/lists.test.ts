// The person's favorites and pinned items as the screens show them (UXQ-5.5, NAV-21.5, CON-19.5): a
// change is shown at once and sent, the record that holds it ends it, and a refusal brings back the
// list of the record without touching the other.
import { describe, expect, test } from "vitest";

import type { PersonChange, PersonDocument } from "../../../src/server_client/calls/index";
import { ListsShown } from "../../../src/shell/person_lists.svelte";
import { id } from "../../administration/ports.svelte";

/** The record of a person with `favorites` and `pinned`. */
function record(favorites?: readonly string[], pinned?: readonly string[]): PersonDocument {
  return {
    ...(favorites === undefined ? {} : { favorites: favorites.map(id) }),
    ...(pinned === undefined ? {} : { pinned: pinned.map(id) }),
  } as unknown as PersonDocument;
}

/** The lists of `person` as they are shown, with the changes sent. */
function lists(person: PersonDocument) {
  const sent: PersonChange[] = [];
  const shown = new ListsShown((change) => sent.push(change));
  shown.held(person);
  const names = (): Readonly<Record<"favorites" | "pinned", readonly string[]>> => ({
    favorites: shown.now.favorites.map((each) => each.text),
    pinned: shown.now.pinned.map((each) => each.text),
  });
  return { shown, sent, names };
}

describe("the lists of the person (UXQ-5.5, NAV-21.5)", () => {
  test("uxq_5_5_a_change_is_shown_at_once_and_sent", () => {
    const { shown, sent, names } = lists(record(["d_one"]));
    shown.change({ favorites: [id("d_one"), id("d_two")] });
    expect(names()).toEqual({ favorites: ["d_one", "d_two"], pinned: [] });
    expect(sent).toHaveLength(1);
  });

  test("uxq_5_5_a_record_older_than_the_change_does_not_undo_it_and_the_one_that_holds_it_ends_it", () => {
    const { shown, names } = lists(record(["d_one"], ["f_one"]));
    shown.change({ favorites: [] });
    shown.change({ pinned: [id("f_two")] });
    shown.held(record(["d_one"], ["f_one"]));
    expect(names()).toEqual({ favorites: [], pinned: ["f_two"] });
    shown.held(record(["d_one"], ["f_two"]));
    expect(names()).toEqual({ favorites: [], pinned: ["f_two"] });
    shown.held(record([], ["f_one"]));
    expect(names()).toEqual({ favorites: [], pinned: ["f_one"] });
  });

  test("nav_21_5_a_refusal_brings_back_the_list_it_changed_and_only_that_one", () => {
    const { shown, names } = lists(record(["d_one"], ["f_one"]));
    const favorites = { favorites: [id("d_two")] };
    const pinned = { pinned: [id("f_two")] };
    shown.change(favorites);
    shown.change(pinned);
    expect(shown.refused(favorites)).toBe(true);
    expect(names()).toEqual({ favorites: ["d_one"], pinned: ["f_two"] });
    shown.change(favorites);
    expect(shown.refused(pinned)).toBe(true);
    expect(names()).toEqual({ favorites: ["d_two"], pinned: ["f_one"] });
    expect(shown.refused(favorites)).toBe(true);
    expect(names()).toEqual({ favorites: ["d_one"], pinned: ["f_one"] });
  });

  test("nav_14_4_the_refusal_of_a_preference_is_not_one_of_the_lists", () => {
    const { shown } = lists(record());
    expect(shown.refused({ preferences: { theme: "dark" } })).toBe(false);
  });
});

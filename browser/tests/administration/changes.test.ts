// What another person changed in the open folder (NAV-21.17): the difference between what is shown
// and what was read again, and when a folder is read, offered, offered again and not.
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";

import { changesBetween } from "../../src/administration/folders/changes";
import { type LibraryItem, entryItem } from "../../src/administration/folders/items";
import {
  FolderWatch,
  type Offered,
  READ_EVERY,
  type ReadPart,
} from "../../src/administration/folders/watch";
import { type EntryDocument, ServerCalls } from "../../src/server_client/calls/index";
import { Library, entry, folder, identity } from "./library";
import { id } from "./ports.svelte";

/** The entries of one folder, each named by its letter. */
let entries: ReadonlyMap<string, EntryDocument> = new Map();

/** The items of `letters`, in that order; a capital letter is the item changed, as `d` is `D`. */
function items(letters: string): LibraryItem[] {
  return [...letters].map((letter) => {
    const document = entries.get(`d_${letter.toLowerCase()}`);
    if (document === undefined) {
      throw new Error(`no entry ${letter}`);
    }
    const isChanged = letter !== letter.toLowerCase();
    return entryItem(isChanged ? { ...document, identity: identity("b2") } : document);
  });
}

beforeEach(async () => {
  const sent = [..."abcdefgh"].map((letter) => entry(`d_${letter}`, letter, "f_one", ["view"]));
  const library = new Library([folder("f_one", "One", ["view"])], sent);
  const called = await new ServerCalls(library.ports())
    .library()
    .entries({ folder: id("f_one") }, "act");
  entries =
    called.kind === "document"
      ? new Map(called.value.items.map((each) => [each.id.text, each]))
      : new Map();
});

describe("what changed in the folder (NAV-21.17)", () => {
  /** The count, and the items with their change, of `read` against `shown`. */
  function between(shown: string, read: string, hasMore = false) {
    const changes = changesBetween(items(shown), items(read), hasMore);
    const named = [...changes.items].map(([key, change]) => `${key.at(-1) ?? ""} ${change}`);
    return [changes.count, ...named];
  }

  test("nav_21_17_an_item_added_one_changed_and_one_removed_are_counted", () => {
    expect(between("abc", "abc")).toEqual([0]);
    expect(between("abc", "abdc")).toEqual([1, "d added"]);
    expect(between("abc", "aBc")).toEqual([1, "b edited"]);
    expect(between("abc", "ac")).toEqual([1]);
    expect(between("abc", "Ade")).toEqual([5, "a edited", "d added", "e added"]);
    expect(between("", "a")).toEqual([1, "a added"]);
  });

  test("nav_21_17_their_names_go_in_the_order_of_the_folder_and_those_removed_come_last", () => {
    const { names } = changesBetween(items("abcd"), items("eBch"), false);
    expect(names).toEqual(["e", "b", "h", "a", "d"]);
  });

  test("nav_21_17_another_place_of_an_item_that_is_the_same_is_no_change", () => {
    expect(between("abc", "cab")).toEqual([0]);
  });

  test("nav_21_17_what_is_after_the_last_item_shown_is_not_on_the_screen", () => {
    expect(between("abc", "abcde", true)).toEqual([0]);
    expect(between("abc", "abcde")).toEqual([2, "d added", "e added"]);
  });

  test("nav_21_17_an_item_a_new_one_pushed_out_of_the_part_read_was_not_removed", () => {
    expect(between("abc", "dab", true)).toEqual([1, "d added"]);
    expect(between("abc", "ab", true)).toEqual([1]);
  });
});

describe("the watch of the open folder (NAV-21.17)", () => {
  let shown = "abc";
  let read: string | undefined = "abc";
  let reads = 0;
  let offers: (Offered | undefined)[] = [];
  let watch: FolderWatch<ReadPart>;

  beforeEach(() => {
    vi.useFakeTimers();
    [shown, read, reads, offers] = ["abc", "abc", 0, []];
    watch = new FolderWatch({
      shown: () => items(shown),
      read: () => {
        reads += 1;
        return Promise.resolve(
          read === undefined ? undefined : { items: items(read), hasMore: false },
        );
      },
      offer: (offered) => offers.push(offered),
    });
  });

  afterEach(() => {
    watch.stop();
    vi.useRealTimers();
  });

  /** An event names the folder, whose items are now `letters`; its reading is done. */
  async function changed(letters: string | undefined): Promise<void> {
    read = letters;
    watch.changed();
    await vi.advanceTimersByTimeAsync(0);
  }

  /** The counts offered so far; 0 for an offer taken away, and none for one without a count. */
  function counts(): (number | "unread")[] {
    return offers.map((offered) => {
      if (offered === undefined) {
        return 0;
      }
      return offered.kind === "read" ? offered.changes.count : "unread";
    });
  }

  test("nav_21_17_a_difference_is_offered_and_no_difference_is_not", async () => {
    await changed("abc");
    expect(counts()).toEqual([]);
    await vi.advanceTimersByTimeAsync(READ_EVERY);
    await changed("aBcd");
    expect(counts()).toEqual([2]);
  });

  test("nav_21_17_the_test_case_18_30_changes_in_5_s_are_one_more_reading_and_one_offer", async () => {
    await changed("abcd");
    for (let change = 0; change < 30; change += 1) {
      await changed("abcde");
    }
    expect(reads).toBe(1);
    await vi.advanceTimersByTimeAsync(READ_EVERY);
    expect(reads).toBe(2);
    await vi.advanceTimersByTimeAsync(READ_EVERY * 3);
    expect(reads).toBe(2);
    expect(counts()).toEqual([1, 2]);
  });

  test("nav_21_17_the_test_case_19_closed_it_comes_back_only_with_another_change", async () => {
    await changed("aBc");
    watch.close();
    await vi.advanceTimersByTimeAsync(READ_EVERY);
    await changed("aBc");
    expect(counts()).toEqual([1, 0]);
    await vi.advanceTimersByTimeAsync(READ_EVERY);
    await changed("aBcd");
    expect(counts()).toEqual([1, 0, 2]);
  });

  test("nav_21_17_the_test_case_20_a_reading_refused_is_offered_without_a_count", async () => {
    await changed(undefined);
    expect(counts()).toEqual(["unread"]);
    expect(watch.take()).toBeUndefined();
    await vi.advanceTimersByTimeAsync(READ_EVERY);
    await changed(undefined);
    expect(counts()).toEqual(["unread", 0, "unread"]);
  });

  test("nav_21_17_taken_it_gives_what_was_read_once", async () => {
    await changed("aBcd");
    const taken = watch.take();
    expect(taken?.part.items).toHaveLength(4);
    expect(taken?.changes.count).toBe(2);
    expect(counts()).toEqual([2, 0]);
    expect(watch.take()).toBeUndefined();
  });

  test("nav_21_17_an_act_of_the_person_takes_away_what_was_offered", async () => {
    await changed("abcd");
    shown = "abcd";
    watch.renewed();
    expect(counts()).toEqual([1, 0]);
    await vi.advanceTimersByTimeAsync(READ_EVERY);
    await changed("abcd");
    expect(counts()).toEqual([1, 0]);
  });

  test("nav_21_17_a_folder_left_is_not_read", async () => {
    await changed("abcd");
    await changed("abcde");
    watch.stop();
    await vi.advanceTimersByTimeAsync(READ_EVERY * 2);
    expect(reads).toBe(1);
  });

  test("nav_21_17_a_folder_left_while_it_is_read_offers_nothing", async () => {
    read = "abcd";
    watch.changed();
    watch.stop();
    await vi.advanceTimersByTimeAsync(READ_EVERY * 2);
    expect(counts()).toEqual([]);
  });
});

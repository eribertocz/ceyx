// @vitest-environment jsdom
// The screens as chunks (UXQ-6.3): each loaded once, when it first opens, and prepared when a
// pointer or the focus reaches a link that leads to it.
import { afterEach, describe, expect, test, vi } from "vitest";

import { ScreenChunks } from "../../../src/shell/screens/loading.svelte";

afterEach(() => {
  document.body.replaceChildren();
  vi.restoreAllMocks();
});

/** A link to `href` with a word in it, which is what the pointer reaches. */
function wordOfLink(href: string): HTMLElement {
  const link = document.createElement("a");
  link.href = href;
  const word = document.createElement("span");
  link.append(word);
  document.body.append(link);
  return word;
}

describe("the chunks of the screens (UXQ-6.3)", () => {
  test("uxq_6_3_a_screen_is_asked_for_once", async () => {
    const chunks = new ScreenChunks();
    expect(chunks.of("search")).toBeUndefined();
    const first = chunks.load("search");
    await chunks.load("search");
    expect(chunks.of("search")).toBeUndefined();
    await first;
    const state = chunks.of("search");
    expect(state?.kind).toBe("ready");
    await chunks.load("search");
    expect(chunks.of("search")).toBe(state);
  });

  test("uxq_6_3_a_link_the_pointer_or_the_focus_reaches_prepares_its_screen", () => {
    const chunks = new ScreenChunks();
    const load = vi.spyOn(chunks, "load");
    chunks.prepare(wordOfLink("/admin/people"), location.origin);
    chunks.prepare(wordOfLink("/?search="), location.origin);
    expect(load.mock.calls).toEqual([["administration"], ["search"]]);
  });

  test("uxq_6_3_nothing_is_prepared_for_no_link_another_site_or_an_address_of_no_screen", () => {
    const chunks = new ScreenChunks();
    const load = vi.spyOn(chunks, "load");
    chunks.prepare(null, location.origin);
    chunks.prepare(document.body, location.origin);
    chunks.prepare(wordOfLink("https://help.example.invalid/"), location.origin);
    chunks.prepare(wordOfLink("/nothing"), location.origin);
    expect(load).not.toHaveBeenCalled();
  });
});

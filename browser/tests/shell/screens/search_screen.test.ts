// @vitest-environment jsdom
// Search as a screen of the frame (NAV-21.4): what is being typed stays when something else of the
// context changes, and is put over only when the search text of the address does.
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { tick } from "svelte";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";

import { ServerCalls } from "../../../src/server_client/calls/index";
import SearchScreen from "../../../src/shell/screens/SearchScreen.svelte";
import type { ScreenContext } from "../../../src/shell/screens/context";
import { Library } from "../../administration/library";

beforeEach(() => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

const calls = new ServerCalls(new Library([], []).ports());

/** A new context at the address of `text`, with only what Search reads. */
function contextAt(text: string): ScreenContext {
  const signedIn = {
    calls,
    announcer: { say: () => undefined },
    open: () => undefined,
    replaceSearch: () => undefined,
    lists: { now: { favorites: [] } },
  };
  return { signedIn, installation: undefined, formats: "en-US", text } as unknown as ScreenContext;
}

describe("the field while a person types (NAV-21.4)", () => {
  test("nav_21_4_a_new_context_with_the_same_text_never_takes_a_letter", async () => {
    const { rerender } = render(SearchScreen, { props: { context: contextAt("st") } });
    const field = screen.getByRole("searchbox");
    expect(field).toHaveProperty("value", "st");
    await fireEvent.input(field, { target: { value: "sto" } });
    await rerender({ context: contextAt("st") });
    await tick();
    expect(field).toHaveProperty("value", "sto");
  });

  test("nav_21_4_a_new_text_of_the_address_is_put_in_the_field", async () => {
    const { rerender } = render(SearchScreen, { props: { context: contextAt("st") } });
    const field = screen.getByRole("searchbox");
    await fireEvent.input(field, { target: { value: "sto" } });
    await rerender({ context: contextAt("margin") });
    await tick();
    expect(field).toHaveProperty("value", "margin");
  });
});

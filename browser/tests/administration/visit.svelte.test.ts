// @vitest-environment jsdom
// What Folders keeps for the visit outlives the screen that first asked for it (NAV-18.1): the tree of
// the library, asked for on Home, is the one Folders draws.
import { flushSync } from "svelte";
import { expect, test, vi } from "vitest";

import type { LibraryTree } from "../../src/administration/folders/library_tree.svelte";
import { VisitView } from "../../src/administration/folders/visit.svelte";
import { Library, folder } from "./library";
import { TestPorts } from "./ports.svelte";

test("nav_18_1_the_tree_goes_on_after_the_screen_that_asked_for_it_is_gone", async () => {
  const { ports } = new TestPorts(new Library([folder("f_sales", "Sales", ["view"])]));
  const visit = new VisitView();
  const drawn: (string[] | undefined)[] = [];
  /** A screen that draws the tree of the visit, and what takes the screen away. */
  const draw = (tree: LibraryTree): (() => void) =>
    $effect.root(() => {
      $effect(() => {
        drawn.push(tree.drawn?.roots.map(({ name }) => name));
      });
    });
  let leave = (): void => undefined;
  const away = $effect.root(() => {
    leave = draw(visit.folders(ports));
  });
  flushSync();
  leave();
  away();
  const stop = draw(visit.folders(ports));
  flushSync();
  await visit.folders(ports).open(undefined, true);
  await vi.waitFor(() => {
    expect(drawn.at(-1)).toEqual(["Sales"]);
  });
  stop();
});

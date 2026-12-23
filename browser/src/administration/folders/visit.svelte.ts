/**
 * What Folders keeps for the visit and nowhere else (NAV-12.3, NAV-18.2): whether the items are
 * drawn as a list, the default, or as cards, and the tree last read, so that opening another
 * folder does not take it away. It lives in the memory of the window, so that a reload shows the
 * list again, and choosing it adds no step to the history (NAV-16.1).
 */
import type { TreeState } from "./listing.svelte";

/** How the items of a folder are drawn, for the visit. */
export class VisitView {
  /** A list or cards. */
  view: "list" | "cards" = $state("list");
  /** The tree last read. */
  tree: TreeState = $state.raw({ kind: "loading" });
}

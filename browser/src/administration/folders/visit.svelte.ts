/**
 * What Folders keeps for the visit and nowhere else (NAV-12.3, NAV-18.2): whether the items are
 * drawn as a list, the default, or as cards. It lives in the memory of the window, so that a
 * reload shows the list again, and choosing it adds no step to the history (NAV-16.1).
 */

/** How the items of a folder are drawn, for the visit. */
export class VisitView {
  /** A list or cards. */
  view: "list" | "cards" = $state("list");
}

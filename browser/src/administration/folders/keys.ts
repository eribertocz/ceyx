/**
 * The keys of the rows of a list of items (NAV-18.4): Shift+F10 and the Menu key on a row open its
 * menu, as a click on its Menu button does.
 */

/** Whether `event` asks for the menu of its row: Shift+F10 or the Menu key. */
export function asksForMenu(event: Pick<KeyboardEvent, "key" | "shiftKey">): boolean {
  return event.key === "ContextMenu" || (event.key === "F10" && event.shiftKey);
}

/** The Menu button of the row of `event`'s target, when the key asks for its menu. */
export function rowMenuButton(event: KeyboardEvent): HTMLElement | undefined {
  if (!asksForMenu(event) || !(event.target instanceof Element)) {
    return undefined;
  }
  const row = event.target.closest("[role='row']");
  return row?.querySelector<HTMLElement>("[aria-haspopup='menu']") ?? undefined;
}

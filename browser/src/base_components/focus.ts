/**
 * The return of the focus when a dialog closes (DSG-10.3, DSG-5.8): the element that had the focus
 * when the dialog opened is kept, and given the focus again as soon as the dialog is gone, without
 * waiting on the timing of a browser. When that element cannot take the focus by then, as the
 * content of a menu that closed, the focus goes to the element the dialog first took it from. A menu
 * on its way out still can, and would lose it a moment later: it is given nothing, and the focus,
 * which its button has by then, stays there when the dialog never took it.
 */

/** A menu that closed and is still in the page until its movement ends. */
const CLOSING_MENU = "[role='menu'][data-state='closed']";

/** What a dialog keeps of its opener, and gives back when it is gone. */
export class FocusReturn {
  #opener: HTMLElement | undefined;
  #takenFrom: HTMLElement | undefined;

  /** Keeps `active`, the element that has the focus as the dialog opens; nothing for another. */
  keep(active: Element | null): void {
    this.#opener = active instanceof HTMLElement ? active : undefined;
    this.#takenFrom = undefined;
  }

  /** Hears that the dialog took the focus from `previous`; only the first one is kept. */
  taken(previous: EventTarget | null): void {
    if (this.#takenFrom === undefined && previous instanceof HTMLElement) {
      this.#takenFrom = previous;
    }
  }

  /**
   * Gives the focus back to the opener, or else to the element the focus was taken from: the first
   * of them in the page that takes it. Forgets both.
   */
  giveBack(): void {
    const candidates = [this.#opener, this.#takenFrom];
    this.#opener = undefined;
    this.#takenFrom = undefined;
    candidates.some((candidate) => {
      if (candidate?.isConnected !== true || candidate.closest(CLOSING_MENU) !== null) {
        return false;
      }
      candidate.focus();
      return candidate.ownerDocument.activeElement === candidate;
    });
  }
}

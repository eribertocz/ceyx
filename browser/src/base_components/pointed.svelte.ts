/**
 * Which row of a list has the one surface that says where the person is (REL-6.1): the one last
 * pointed at or focused. The pointer that leaves gives it back to the row with the focus, and the
 * focus that leaves to the row under the pointer.
 */

/** Where the pointer is in the window, in CSS px. */
export type Spot = Pick<PointerEvent, "clientX" | "clientY">;

/** The row pointed at and the row with the focus, by their keys, and the last of the two to come. */
export class PointedRow {
  #pointed: string | undefined = $state();
  #focused: string | undefined = $state();
  #isByFocus = $state(false);
  #spot: Spot | undefined;

  /** The key of the row that has the surface, when one does. */
  readonly key: string | undefined = $derived(
    this.#isByFocus ? (this.#focused ?? this.#pointed) : (this.#pointed ?? this.#focused),
  );

  /** The pointer is on the row `key` at `spot`. */
  enter(key: string, spot: Spot): void {
    // A list that scrolls to its focus passes under a pointer at rest, which points at nothing new.
    const isAtRest = this.#spot?.clientX === spot.clientX && this.#spot.clientY === spot.clientY;
    this.#pointed = key;
    this.#isByFocus = this.#focused !== undefined && isAtRest;
  }

  /** The pointer moved to `spot` over the list. */
  move(spot: Spot): void {
    this.#spot = { clientX: spot.clientX, clientY: spot.clientY };
  }

  /** The pointer left the list. */
  leave(): void {
    this.#pointed = undefined;
  }

  /** The row `key` has the focus. */
  focus(key: string): void {
    this.#focused = key;
    this.#isByFocus = true;
  }

  /** The focus left its row. */
  blur(): void {
    this.#focused = undefined;
  }
}

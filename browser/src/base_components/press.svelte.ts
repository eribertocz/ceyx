/**
 * The state Pressed of a control (DSG-6.3): `selection` behind it for `duration.touch` after it
 * is pressed, then its look before.
 */
import { TOUCH_DURATION } from "./timing";

/** Whether a control shows that it was just pressed, and the act that starts it. */
export class Pressed {
  /** Whether the control shows `selection` behind it. */
  shown = $state(false);

  #ending: ReturnType<typeof setTimeout> | undefined;

  /** Show the state for `duration.touch`, from now. */
  press(): void {
    clearTimeout(this.#ending);
    this.shown = true;
    this.#ending = setTimeout(() => {
      this.shown = false;
    }, TOUCH_DURATION);
  }
}

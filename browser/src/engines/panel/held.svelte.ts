/**
 * When the detail window of a figure shows (DSG-6.1, KPI-1.22): once the figure has held the pointer
 * or the focus for `delay.rest`, until Escape, a press, or neither holds it; by the rules of a tooltip.
 */
import { REST_DELAY } from "../../base_components/timing";
import {
  HIDDEN_TOOLTIP,
  isShown,
  nextPresence,
  startsRest,
  type TooltipEvent,
  type TooltipPresence,
} from "../../base_components/tooltip";

/** What holds a figure, for as long as the component that makes it lives. */
export class Held {
  #presence: TooltipPresence = $state.raw(HIDDEN_TOOLTIP);
  #rest: ReturnType<typeof setTimeout> | undefined;

  constructor() {
    $effect(() => () => {
      clearTimeout(this.#rest);
    });
    $effect(() => {
      if (!this.isShown) {
        return undefined;
      }
      // Escape closes the window alone, wherever the focus is (NAV-10.2).
      const onKey = (event: KeyboardEvent): void => {
        if (event.key === "Escape") {
          event.stopPropagation();
          this.on("escape");
        }
      };
      addEventListener("keydown", onKey, { capture: true });
      return () => {
        removeEventListener("keydown", onKey, { capture: true });
      };
    });
  }

  /** Whether the window shows. */
  get isShown(): boolean {
    return isShown(this.#presence);
  }

  /** What `event` does. */
  on(event: TooltipEvent): void {
    if (startsRest(this.#presence, event)) {
      clearTimeout(this.#rest);
      this.#rest = setTimeout(() => {
        this.on("rest");
      }, REST_DELAY);
    }
    this.#presence = nextPresence(this.#presence, event);
    if (this.#presence.holder === "none") {
      clearTimeout(this.#rest);
    }
  }
}

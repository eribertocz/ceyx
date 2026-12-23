/**
 * What an act would change, seen without asking (NAV-21.7): each choice sends the act with `try`
 * by itself, `delay.feedback` after the last change, and its answer is shown. An answer to an
 * earlier choice is dropped, so that what is on screen is always the answer to exactly what is
 * chosen, and the act itself waits for it.
 */
import { FEEDBACK_DELAY } from "../../base_components";
import type { Called } from "../../server_client/calls/index";
import { type Refusal, refusalOf } from "./failure";

/** The act of a dialog, tried for each choice. */
export class TriedAct<Answer> {
  /** The answer to exactly what is chosen; none before it arrives. */
  answer: Answer | undefined = $state.raw();
  /** Why what is chosen was refused, if it was. */
  refusal: Refusal | undefined = $state.raw();
  /** Whether an answer is waited for. */
  isWaiting = $state(false);

  readonly #fields: readonly string[];
  readonly #changed: () => Promise<void>;
  readonly #answered: (answer: Answer) => void;
  #waiting: ReturnType<typeof setTimeout> | undefined;
  #round = 0;

  /**
   * An act of a dialog whose fields are `fields`, whose item `changed` reads again when it changed
   * meanwhile, and whose answers `answered` hears.
   */
  constructor(
    fields: readonly string[],
    changed: () => Promise<void>,
    answered: (answer: Answer) => void,
  ) {
    this.#fields = fields;
    this.#changed = changed;
    this.#answered = answered;
  }

  /** Something else is chosen, which `act` tries; nothing is tried when it cannot be done. */
  choose(act: (() => Promise<Called<Answer>>) | undefined): void {
    this.stop();
    this.answer = undefined;
    this.refusal = undefined;
    this.isWaiting = act !== undefined;
    if (act !== undefined) {
      const round = this.#round;
      this.#waiting = setTimeout(() => void this.#try(act, round, "first"), FEEDBACK_DELAY);
    }
  }

  /** Nothing is waited for any more: the dialog closed, or something else is chosen. */
  stop(): void {
    clearTimeout(this.#waiting);
    this.#round += 1;
    this.isWaiting = false;
  }

  /** Tries `act`, and once more on the item read again when it had changed. */
  async #try(
    act: () => Promise<Called<Answer>>,
    round: number,
    attempt: "first" | "again",
  ): Promise<void> {
    const called = await act();
    if (round !== this.#round) {
      return;
    }
    if (called.kind === "document") {
      this.isWaiting = false;
      this.answer = called.value;
      this.#answered(called.value);
      return;
    }
    const refusal = refusalOf(called, this.#fields);
    if (refusal.changed && attempt === "first") {
      await this.#changed();
      if (round === this.#round) {
        await this.#try(act, round, "again");
      }
      return;
    }
    this.isWaiting = false;
    this.refusal = refusal;
  }
}

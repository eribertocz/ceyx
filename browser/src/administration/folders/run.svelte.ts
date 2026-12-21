/**
 * The sending of the act of a dialog (NAV-19.1): while the act is sent the Primary Button is in
 * its loading state and a second press does nothing; refused, the dialog stays open with the text
 * of the code under the field it names, else at its top; a refusal because the item changed
 * meanwhile reads the item again, so that the next try names its new `identity`. A write over the
 * limit is never sent again by itself (NAV-16.5).
 */
import type { Called } from "../../server_client/calls/index";
import { type Refusal, refusalOf } from "./failure";

/** The sending of the act of one dialog. */
export class ActRun {
  /** Whether the act is being sent. */
  sending = $state(false);
  /** The last refusal, until the act is sent again. */
  refusal: Refusal | undefined = $state();

  readonly #fields: readonly string[];
  readonly #changed: () => Promise<void>;

  /** A run of a dialog whose fields are `fields`, reading its item again with `changed`. */
  constructor(fields: readonly string[], changed: () => Promise<void> = () => Promise.resolve()) {
    this.#fields = fields;
    this.#changed = changed;
  }

  /** The text of the refusal under `field`, if it names it. */
  under(field: string): Refusal["text"] | undefined {
    return this.refusal?.field === field ? this.refusal.text : undefined;
  }

  /** The text of the refusal at the top of the dialog, when it names no field. */
  get atTop(): Refusal["text"] | undefined {
    return this.refusal !== undefined && this.refusal.field === undefined
      ? this.refusal.text
      : undefined;
  }

  /** Sends `act` once, unless it is being sent: its document, or none when it was refused. */
  async send<T>(act: () => Promise<Called<T>>): Promise<T | undefined> {
    if (this.sending) {
      return undefined;
    }
    this.sending = true;
    this.refusal = undefined;
    const called = await act();
    this.sending = false;
    if (called.kind === "document") {
      return called.value;
    }
    const refusal = refusalOf(called, this.#fields);
    this.refusal = refusal;
    if (refusal.changed) {
      await this.#changed();
    }
    return undefined;
  }

  /**
   * Sends the act of `value` once, as `send` does; nothing when there is no value, as when no file
   * or no folder is chosen.
   */
  async sendWith<V, T>(
    value: V | undefined,
    act: (value: V) => Promise<Called<T>>,
  ): Promise<T | undefined> {
    return value === undefined ? undefined : this.send(() => act(value));
  }

  /** Forgets the refusal, as a change of the field asks. */
  clear(): void {
    this.refusal = undefined;
  }
}

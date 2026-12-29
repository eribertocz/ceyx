/**
 * The eight states of a panel (DSH-6.11), the same for every type: a panel is in exactly one of
 * them, and each holds what it shows and nothing else.
 */

/** Why a panel could not be answered, or a part of it. */
export type PanelFailure =
  /** An answer of the server with a code of the registry (ERR-5.10). */
  | { readonly kind: "code"; readonly code: string; readonly requestId?: string }
  /** No answer came: there is no connection (DSH-6.4). */
  | { readonly kind: "no_connection" }
  /** The person cancelled the request (DSH-6.2). */
  | { readonly kind: "cancelled" };

/** A filter that applies to a panel, as a person reads it. */
export interface AppliedFilter {
  /** Its identifier in the dashboard. */
  readonly id: string;
  /** Its name. */
  readonly name: string;
  /** Its value, already written (DSG-4.5). */
  readonly value: string;
}

/** Why the figures of a panel are of an older moment (CON-10.7). */
export type NotCurrentReason = "publication_gone" | "model_changed" | "past_only";

/** The time a request has waited, in whole seconds, once `delay.long-wait` passed (DSH-6.1). */
interface Waiting {
  /** The seconds; none before `delay.long-wait`. */
  readonly waitedSeconds?: number;
}

/** The state of a panel whose figures are `Data`. */
export type PanelState<Data> =
  /** It has no result in this opening and one was asked. */
  | ({ readonly kind: "first_load" } & Waiting)
  /** A new result was asked while one is shown. */
  | ({ readonly kind: "updating"; readonly data: Data } & Waiting)
  | { readonly kind: "ready"; readonly data: Data }
  /** The query ran and found nothing. */
  | {
      readonly kind: "no_results";
      readonly filters: readonly AppliedFilter[];
      /** What the author wrote for it (`empty_text`, CON-3.9). */
      readonly text?: string;
    }
  /** A required filter has no value: nothing ran. */
  | {
      readonly kind: "waiting_for_filter";
      readonly filter: Pick<AppliedFilter, "id" | "name">;
    }
  /** Some of its queries answered and others did not. */
  | { readonly kind: "partial"; readonly data: Data }
  /** Its figures are of a moment that can no longer be asked. */
  | { readonly kind: "not_current"; readonly data: Data; readonly reason: NotCurrentReason }
  | { readonly kind: "error"; readonly failure: PanelFailure };

/** What a person does on a panel, by its state. */
export interface PanelActs {
  /** Asks again for what failed. */
  readonly onRetry: () => void;
  /** Cancels the request that waits. */
  readonly onCancel: () => void;
  /** Removes the filter `id`. */
  readonly onRemoveFilter: (id: string) => void;
  /** Opens the choice of the value of the filter `id`. */
  readonly onChoose: (id: string) => void;
  /** Updates the whole dashboard (DSH-7.4). */
  readonly onUpdate: () => void;
}

/** A part of a panel: what its query answered, or why it did not (KPI-1.18). */
export type Answered<Part> =
  | { readonly ok: true; readonly part: Part }
  | { readonly ok: false; readonly failure: PanelFailure };

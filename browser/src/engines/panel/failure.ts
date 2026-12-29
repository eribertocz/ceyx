/**
 * What a panel says of what failed (DSH-6.4, ERR-5.1, ERR-5.10): the title of its code and the one
 * sentence of what to do, never a query, a value or a technical trace (ERR-1.4).
 */
import type { PanelFailure } from "../../chart_format";
import { errorTextKeys, type ErrorTextKeys, type TextKey } from "../../texts";

/** What is said of a failure. */
export interface SaidFailure {
  /** What happened. */
  readonly title: TextKey;
  /** What to do; none when the title says it. */
  readonly action?: TextKey;
  /** The identifier of the request, for support. */
  readonly requestId?: string;
}

/** The texts of a code this version does not know, such as one of a later server. */
const UNKNOWN: ErrorTextKeys = { title: "error.internal.title", action: "error.internal.action" };

/** What is said of `failure`. */
export function saidOf(failure: PanelFailure): SaidFailure {
  switch (failure.kind) {
    case "no_connection":
      return { title: "connection.lost" };
    case "cancelled":
      return { title: "panel.cancelled" };
    case "code": {
      const texts = errorTextKeys(failure.code) ?? UNKNOWN;
      const { requestId } = failure;
      return { ...texts, ...(requestId === undefined ? {} : { requestId }) };
    }
  }
}

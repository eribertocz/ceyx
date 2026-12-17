/**
 * The connection between the browser and Ceyx (ADM-8.11): HTTP/2 is required. The browser knows
 * the protocol from the navigation of the document (`nextHopProtocol`); only `http/1.1` or
 * `http/1.0` is too old, and an empty or unknown value is not.
 */

/** Whether the connection serves Ceyx, or is too old for it. */
export type Connection = "current" | "too-old";

/** The protocols, as `nextHopProtocol` names them, that are too old. */
const TOO_OLD: ReadonlySet<string> = new Set(["http/1.1", "http/1.0"]);

/** The connection of a document whose navigation used `protocol`. */
export function connectionOf(protocol: string): Connection {
  return TOO_OLD.has(protocol) ? "too-old" : "current";
}

/** An entry of the performance timeline, as far as the protocol is concerned. */
export interface TimelineEntry {
  /** The kind of the entry: `navigation` for the navigation of the document. */
  readonly entryType: string;
  /** The protocol of the entry, when it is a navigation or a resource. */
  readonly nextHopProtocol?: string;
}

/** The protocol of the navigation of the document among `entries`, or the empty text. */
export function navigationProtocol(entries: readonly TimelineEntry[]): string {
  const navigation = entries.find((entry) => entry.entryType === "navigation");
  return navigation?.nextHopProtocol ?? "";
}

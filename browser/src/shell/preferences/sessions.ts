/**
 * The list of the person's sessions on the Preferences screen (NAV-14.5, SGN-4.6): one row per
 * session of `GET /me/sessions` (CON-44.1), in its order; the current one is marked and has no
 * button; any other can be ended (CON-44.3), and then reads "Session ended" in its place. A list
 * that cannot be read, or an end that fails, is shown as the error notice of the card.
 */
import type { Called, Ending, Session, SessionsDocument } from "../../server_client/calls/index";
import type { IconName } from "../../icons";
import type { TextKey } from "../../texts";
import { failureMessage } from "./editor";

/** What a row of the list is. */
export type RowState = "current" | "open" | "ending" | "ended";

/** A row of the list. */
export interface SessionRow {
  /** The session. */
  readonly session: Session;
  /** The key of the text of its device kind (SGN-4.15). */
  readonly device: TextKey;
  /** The icon of its device kind, none for a kind that is not known. */
  readonly icon: IconName | undefined;
  /** What it is now. */
  readonly state: RowState;
}

/** What the card of the sessions shows. */
export interface SessionsView {
  /** The rows, once the list is read. */
  readonly rows: readonly SessionRow[];
  /** The key of the text of its error notice, if any. */
  readonly failure: TextKey | undefined;
}

/** The key of the text of each device kind (SGN-4.15). */
const DEVICE_TEXTS: Readonly<Record<Session["device"], TextKey>> = {
  computer: "preferences.sessions.device.computer",
  tablet: "preferences.sessions.device.tablet",
  phone: "preferences.sessions.device.phone",
  unknown: "preferences.sessions.device.unknown",
};

/** The icon of each device kind, as the reference images show them; none for `unknown`. */
const DEVICE_ICONS: Readonly<Record<Session["device"], IconName | undefined>> = {
  computer: "monitor",
  tablet: "tablet",
  phone: "smartphone",
  unknown: undefined,
};

/** What the list reads and ends sessions with. */
export interface SessionsServer {
  /** Reads the person's sessions (CON-44.1). */
  readonly list: () => Promise<Called<SessionsDocument>>;
  /** Ends `session` (CON-44.3). */
  readonly end: (session: Session) => Promise<Ending>;
}

/** The view of the list `called` answers. */
export function sessionsViewOf(called: Called<SessionsDocument>): SessionsView {
  if (called.kind !== "document") {
    return { rows: [], failure: failureMessage(called) };
  }
  const rows = called.value.sessions.map((session): SessionRow => ({
    session,
    device: DEVICE_TEXTS[session.device],
    icon: DEVICE_ICONS[session.device],
    state: session.current ? "current" : "open",
  }));
  return { rows, failure: undefined };
}

/** `view` with the row of `handle` in `state`. */
function withRow(view: SessionsView, handle: string, state: RowState): SessionsView {
  return {
    ...view,
    rows: view.rows.map((row) => (row.session.handle === handle ? { ...row, state } : row)),
  };
}

/**
 * Ends the session of `row` through `server`, telling `show` each view from `current()`: the row
 * is ending while the request is out, then ended, or open again with the failure in the card.
 */
export async function endRow(
  server: SessionsServer,
  row: SessionRow,
  current: () => SessionsView,
  show: (view: SessionsView) => void,
): Promise<void> {
  if (row.state !== "open") {
    return;
  }
  const handle = row.session.handle;
  show({ ...withRow(current(), handle, "ending"), failure: undefined });
  const ending = await server.end(row.session);
  if (ending.kind === "document") {
    show(withRow(current(), handle, "ended"));
    return;
  }
  show({ ...withRow(current(), handle, "open"), failure: failureMessage(ending) });
}

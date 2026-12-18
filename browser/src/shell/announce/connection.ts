/**
 * The connection lost (ERR-5.4): one notice for the screen while it is lost, which says so when it
 * returns; and when it returns, the requests are tried again, by whoever made them (PRF-5).
 */
import { showNotice, type RegionContent } from "./region";

/** What happens to the connection: it is lost, or it returns. */
export type ConnectionEvent = "lost" | "returned";

/** Whether the screen is connected. */
export type ConnectionStatus = "connected" | "lost";

/** The identity of the one notice about the connection. */
export const CONNECTION_NOTICE = "connection";

/** What a connection event changes. */
export interface ConnectionChange {
  /** The status after it. */
  readonly status: ConnectionStatus;
  /** The content of the live region after it. */
  readonly content: RegionContent;
  /** Whether the requests are tried again now. */
  readonly retry: boolean;
}

/** What `event` changes on a screen whose connection is `status` and whose region holds `content`. */
export function connectionChanged(
  status: ConnectionStatus,
  content: RegionContent,
  event: ConnectionEvent,
): ConnectionChange {
  if (event === "lost" && status === "connected") {
    const lost = showNotice(content, {
      identity: CONNECTION_NOTICE,
      tone: "warning",
      message: "connection.lost",
    });
    return { status: "lost", content: lost, retry: false };
  }
  if (event === "returned" && status === "lost") {
    const back = showNotice(content, {
      identity: CONNECTION_NOTICE,
      tone: "positive",
      message: "connection.back",
    });
    return { status: "connected", content: back, retry: true };
  }
  return { status, content, retry: false };
}

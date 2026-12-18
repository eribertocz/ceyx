/**
 * The announcer of a screen: the state of its one polite live region (NAV-6.9) and what changes
 * it, a navigation (NAV-6.2), an error (ERR-5.6) and the connection (ERR-5.4).
 */
import type { Text } from "../../base_components";
import { connectionChanged, type ConnectionEvent, type ConnectionStatus } from "./connection";
import { focusHeadingOf } from "./focus";
import { EMPTY_REGION, dismissNotice, say, sayError, type RegionContent } from "./region";

/** The live region of one screen and what it is told. */
export class Announcer {
  /** What the live region holds. */
  content: RegionContent = $state(EMPTY_REGION);

  #status: ConnectionStatus = "connected";

  readonly #retry: () => void;

  /** An announcer whose screen tries its requests again with `retry` when the connection returns. */
  constructor(retry: () => void) {
    this.#retry = retry;
  }

  /** After a navigation to `screen`: the focus goes to its heading, which is said once (NAV-6.2). */
  navigated(screen: ParentNode): void {
    const heading = focusHeadingOf(screen);
    if (heading !== undefined) {
      this.content = say(this.content, { kind: "heading", heading });
    }
  }

  /** The error `identity` happened where the person is: its title is said once (ERR-5.6). */
  error(identity: string, title: Text): void {
    this.content = sayError(this.content, identity, title);
  }

  /**
   * The error `identity` replaced the whole screen with `screen`: the focus goes to its heading
   * and the error's title is said once (ERR-5.6).
   */
  screenError(screen: ParentNode, identity: string, title: Text): void {
    focusHeadingOf(screen);
    this.error(identity, title);
  }

  /** The connection was lost or returned; when it returns, the requests are tried again (ERR-5.4). */
  connection(event: ConnectionEvent): void {
    const change = connectionChanged(this.#status, this.content, event);
    this.#status = change.status;
    this.content = change.content;
    if (change.retry) {
      this.#retry();
    }
  }

  /** The person dismissed the notice `identity` (NAV-6.9). */
  dismiss(identity: string): void {
    this.content = dismissNotice(this.content, identity);
  }
}

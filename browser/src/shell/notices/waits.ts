/**
 * The two waits of Ceyx that its logo says (IDY-3.2): while it opens for the first time, and while
 * it leaves for the sign-in page. A new wait takes the place of the one before.
 */
import type { Ports } from "../../server_client";
import { catalogOf, type Language } from "../../texts";
import { showWait } from "./Waiting.svelte";
import { beginWait, type Wait, type Waited } from "./waiting";

/** Where a sign-in starts (CON-45.1): the page Ceyx leaves for. */
const SIGN_IN = "/signin";

/** What a wait takes from the start of the Shell. */
export interface WaitsOptions {
  /** Where the logo is put. */
  readonly target: HTMLElement;
  /** Resolves some milliseconds later. */
  readonly wait: Ports["wait"];
  /** Gives the page its look before the logo is shown, and says the language of its text. */
  readonly dressed: () => Language;
}

/** Whether `address` is the one a sign-in starts at. */
function isSignIn(address: string): boolean {
  return address === SIGN_IN || address.startsWith(`${SIGN_IN}?`);
}

/** The waits of one start of the Shell. */
export class Waits {
  readonly #options: WaitsOptions;
  #now: Wait | undefined;

  /** The waits of `options`; none has begun. */
  constructor(options: WaitsOptions) {
    this.#options = options;
  }

  /** Begins to wait until Ceyx is open. */
  open(): void {
    this.#begin("opening");
  }

  /** What was waited for is drawn. */
  arrived(): void {
    this.#now?.end();
  }

  /** Nothing is waited for any more. */
  stop(): void {
    removeEventListener("pageshow", this.#broughtBack);
    this.#now?.stop();
    this.#now = undefined;
  }

  /** The browser brought back the page it kept as it left. */
  readonly #broughtBack = (event: PageTransitionEvent): void => {
    if (event.persisted) {
      this.stop();
    }
  };

  /**
   * `leave`, which also begins to wait when it leaves for the sign-in page. When the browser brings
   * back the page it kept, nothing is waited for.
   */
  leaving(leave: (address: string) => void): (address: string) => void {
    return (address) => {
      if (isSignIn(address)) {
        this.#begin("leaving");
        addEventListener("pageshow", this.#broughtBack);
      }
      leave(address);
    };
  }

  /** Begins the wait for `waited`. */
  #begin(waited: Waited): void {
    this.stop();
    const { target, wait, dressed } = this.#options;
    this.#now = beginWait(wait, () => showWait(target, waited, catalogOf(dressed())));
  }
}

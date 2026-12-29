/**
 * The wait of Ceyx as it opens for the first time, which its logo says in the middle of the window
 * (IDY-3.2). That of the Sign-in screen as it leaves is the mark of its own hero.
 */
import type { Ports } from "../../server_client";
import { catalogOf, type Language } from "../../texts";
import { showWait } from "./Waiting.svelte";
import { beginWait, type Wait } from "./waiting";

/** What the wait takes from the start of the Shell. */
export interface OpeningOptions {
  /** Where the logo is put. */
  readonly target: HTMLElement;
  /** Resolves some milliseconds later. */
  readonly wait: Ports["wait"];
  /** Gives the page its look before the logo is shown, and says the language of its text. */
  readonly dressed: () => Language;
}

/** Begins to wait until Ceyx is open, which ends the wait. */
export function waitToOpen({ target, wait, dressed }: OpeningOptions): Wait {
  return beginWait(wait, () => showWait(target, catalogOf(dressed())));
}

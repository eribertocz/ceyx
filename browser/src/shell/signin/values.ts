/** What the Shell gives the Sign-in screen when the person is not signed in (NAV-1.8). */
import type { Ports } from "../../server_client";
import type { Language } from "../../texts";
import type { Issuer } from "./address";
import type { SignInNotice } from "./notice";

/** The language, the notice and the act of the Sign-in screen. */
export interface SignInValues {
  /** The language the screen opens in (NAV-6.5). */
  readonly language: Language;
  /** The notice of a failed sign-in, when the address carried one (CON-43.4). */
  readonly notice: SignInNotice | undefined;
  /** Resolves some milliseconds later: how long the screen has been leaving (IDY-3.3). */
  readonly wait: Ports["wait"];
  /**
   * What a button does: go to `GET /signin` with the current path (NAV-13.2), and with the identity
   * provider of the button when there are several (REL-6.1).
   */
  readonly onSignIn: (issuer?: Issuer) => void;
}

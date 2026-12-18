/** What the Shell gives the Sign-in screen when the person is not signed in (NAV-1.8). */
import type { Language } from "../../texts";
import type { SignInNotice } from "./notice";

/** The language, the notice and the act of the Sign-in screen. */
export interface SignInValues {
  /** The language the screen opens in (NAV-6.5). */
  readonly language: Language;
  /** The notice of a failed sign-in, when the address carried one (CON-43.4). */
  readonly notice: SignInNotice | undefined;
  /** What the button does: go to `GET /signin` with the current path (NAV-13.2). */
  readonly onSignIn: () => void;
}

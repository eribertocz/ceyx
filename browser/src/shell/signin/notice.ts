/**
 * The notice of a failed sign-in (CON-43.4, SGN-10.1): the page that answers a failed
 * `GET /signin` or `GET /signin/return` navigates to `/#signin?code=<code>&request=<id>`, and for
 * `CYX_SIGN_TOO_MANY_ATTEMPTS` also `&retry=<seconds>`. The application reads that fragment once
 * and shows, in the card of the Sign-in screen, "Too many attempts" for
 * `CYX_SIGN_TOO_MANY_ATTEMPTS`, "No role" for `CYX_SIGN_NO_ROLE` and "Could not sign in" for any
 * other code. A fragment of another form is ignored. The code itself is never shown (ERR-5.5).
 */

/** What the card shows after a failed sign-in. */
export type SignInNotice =
  | { readonly kind: "could-not-sign-in"; readonly request?: string }
  | { readonly kind: "too-many-attempts"; readonly seconds: number }
  | { readonly kind: "no-role" };

/** The fragment of a sign-in that named no identity provider, where several are (REL-5.4). */
const SIGN_IN_ASKED = "#signin";

/** The start of the fragment of a failed sign-in, `#` included. */
const FRAGMENT_START = "#signin?";

/** The code of too many sign-in starts (SGN-3.19). */
const TOO_MANY_ATTEMPTS = "CYX_SIGN_TOO_MANY_ATTEMPTS";

/** The code of a person in no configured group (SGN-3.8). */
const NO_ROLE = "CYX_SIGN_NO_ROLE";

/** The whole seconds of `retry`, or 0 when it is not a count of seconds. */
function secondsOf(retry: string | null): number {
  return retry !== null && /^\d{1,9}$/u.test(retry) ? Number(retry) : 0;
}

/** Whether `fragment` asks for the Sign-in screen, without any notice (REL-5.4). */
export function asksToSignIn(fragment: string): boolean {
  return fragment === SIGN_IN_ASKED;
}

/** The notice the fragment `fragment` of the address asks for, if it has the form of CON-43.4. */
export function noticeOfFragment(fragment: string): SignInNotice | undefined {
  if (!fragment.startsWith(FRAGMENT_START)) {
    return undefined;
  }
  const parameters = new URLSearchParams(fragment.slice(FRAGMENT_START.length));
  const code = parameters.get("code");
  if (code === null || code === "") {
    return undefined;
  }
  if (code === TOO_MANY_ATTEMPTS) {
    return { kind: "too-many-attempts", seconds: secondsOf(parameters.get("retry")) };
  }
  if (code === NO_ROLE) {
    return { kind: "no-role" };
  }
  const request = parameters.get("request");
  return request === null || request === ""
    ? { kind: "could-not-sign-in" }
    : { kind: "could-not-sign-in", request };
}

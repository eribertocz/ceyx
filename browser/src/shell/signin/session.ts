/**
 * Whether the start of the Shell draws the Sign-in screen (NAV-1.8, NAV-13): when the address
 * carries the fragment of a failed sign-in (CON-43.4), or the one of a sign-in that named no
 * identity provider where there are several (REL-5.4), read once and removed from the address,
 * and when `GET /me` answers that the person is not signed in (class `not_signed_in`). Any other
 * answer leaves the frame to be drawn. Without a session the language is the first of the
 * browser's languages that the interface has, else the installation's default (NAV-6.5).
 */
import type { Ports } from "../../server_client";
import type { InstallationDocument, ServerCalls } from "../../server_client/calls/index";
import { signInAddress } from "./address";
import { signInLanguage } from "./language";
import { asksToSignIn, noticeOfFragment } from "./notice";
import type { SignInValues } from "./values";

/** What the Sign-in screen takes from the browser. */
export interface SignInEnvironment {
  /** The browser's languages, in its order of preference. */
  readonly languages: readonly string[];
  /** The path of the address, the place to come back to after signing in. */
  readonly path: string;
  /** Goes to `address`, leaving the application. */
  readonly leave: (address: string) => void;
  /** Resolves some milliseconds later. */
  readonly wait: Ports["wait"];
  /** The fragment of the address, `#` included, which is removed from the address. */
  readonly takeFragment: () => string;
}

/** Whether `GET /me` answers that the person is not signed in. */
async function notSignedIn(calls: ServerCalls): Promise<boolean> {
  const record = calls.person({ changed: () => undefined, failed: () => undefined });
  const read = await record.read("auto");
  return read.kind === "error" && read.error.error.class === "not_signed_in";
}

/** The values of the Sign-in screen, or none when the person is signed in. */
export async function signInValuesOf(
  calls: ServerCalls,
  environment: SignInEnvironment,
  installation: InstallationDocument,
): Promise<SignInValues | undefined> {
  const fragment = environment.takeFragment();
  const notice = noticeOfFragment(fragment);
  const isAsked = notice !== undefined || asksToSignIn(fragment);
  if (!isAsked && !(await notSignedIn(calls))) {
    return undefined;
  }
  return {
    language: signInLanguage(environment.languages, installation.language),
    notice,
    wait: environment.wait,
    onSignIn: (issuer) => {
      environment.leave(signInAddress(environment.path, issuer));
    },
  };
}

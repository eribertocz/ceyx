/**
 * The Sign-in screen of the Shell (NAV-13): what a person sees before signing in, with the notice
 * of a failed sign-in in its card (CON-43.4, SGN-10.1) and the language of the page (NAV-6.5).
 */
export { signInAddress, type Issuer } from "./address";
export { signInLanguage } from "./language";
export { asksToSignIn, noticeOfFragment, type SignInNotice } from "./notice";
export { SWITCH_OPTIONS, titleOf } from "./screen";
export type { SignInValues } from "./values";
export { signInValuesOf, type SignInEnvironment } from "./session";

/**
 * Reads the chunk of the Sign-in screen, so that it is drawn in the same moment as its root; one
 * that cannot be read is the work of the root.
 */
export async function readySignIn(): Promise<void> {
  await import("./SignIn.svelte").catch(() => undefined);
}

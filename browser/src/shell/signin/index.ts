/**
 * The Sign-in screen of the Shell (NAV-13): what a person sees before signing in, with the notice
 * of a failed sign-in in its card (CON-43.4, SGN-10.1) and the language of the page (NAV-6.5).
 */
export { default as SignIn } from "./SignIn.svelte";
export { signInAddress } from "./address";
export { signInLanguage } from "./language";
export { noticeOfFragment, type SignInNotice } from "./notice";
export { SWITCH_OPTIONS, announcementOf } from "./screen";
export type { SignInValues } from "./values";
export { signInValuesOf, type SignInEnvironment } from "./session";

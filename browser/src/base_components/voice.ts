/**
 * The polite live region of the screen (NAV-6.9), for the components that say what they did, such
 * as "Copied" (DSG-11.6): the screen gives it once, above them. Without one nothing is said.
 */
import { getContext, setContext } from "svelte";

import type { Text } from "./texts";

/** Says a text in the polite live region of the screen. */
export type Voice = (said: Text) => void;

const VOICE = Symbol("voice");

/** Make `voice` what the components drawn inside the calling component speak with. */
export function provideVoice(voice: Voice): void {
  setContext(VOICE, voice);
}

/** What the calling component speaks with; nothing is said when no screen gave it. */
export function voiceInUse(): Voice {
  return getContext<Voice | undefined>(VOICE) ?? (() => undefined);
}

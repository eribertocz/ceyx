/**
 * What the Preferences screen is drawn from (NAV-14): the editor of the preferences, shared with
 * the Shell, which applies them to the document; the sessions of the person; the `formats`
 * locales the capabilities offer (CON-12); and the installation's locale, for a person who has
 * none yet.
 */
import type { PreferencesEditor } from "./editor";
import type { SessionsServer } from "./sessions";

/** What the Preferences screen is drawn from. */
export interface PreferencesSource {
  /** The preferences on screen and their saving. */
  readonly editor: PreferencesEditor;
  /** The person's sessions. */
  readonly sessions: SessionsServer;
  /** The `formats` locales offered, in their order; none when they cannot be read. */
  readonly locales: () => Promise<readonly string[]>;
  /** The installation's locale (CON-43.1). */
  readonly installationLocale: string;
}

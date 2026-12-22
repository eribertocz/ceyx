/** The properties of the root of the Shell (`Root.svelte`). */
import type { Theme } from "../design_layer";
import type { Shown } from "../router";
import type { InstallationDocument } from "../server_client/calls/index";
import type { Catalog } from "../texts";
import type { PreferencesSource } from "./preferences/source";
import type { ReloadOffer } from "./reload";
import type { Session } from "./session";
import type { SignInValues } from "./signin";

/** The properties of the root of the Shell. */
export interface RootProperties {
  /** The installation values (CON-43.1). */
  readonly installation: InstallationDocument;
  /** The protocol of the navigation of the document (ADM-8.11). */
  readonly protocol: string;
  /** The theme in use. */
  readonly theme: Theme;
  /** The path of the address. */
  readonly path: string;
  /** The query of the address, with its `?`; none when it has none. */
  readonly query?: string;
  /**
   * What the router read the address shows, once it was read (NAV-16.1); until then, and when
   * absent, the screen is the one the address names.
   */
  readonly shown?: Shown | undefined;
  /** The catalog of the interface language. */
  readonly catalog: Catalog;
  /** What "Sign out" does. */
  readonly onSignOut: () => void;
  /** What the Preferences screen is drawn from, once the person's record can be read. */
  readonly preferences?: PreferencesSource;
  /** The session part whose warning the root draws (SGN-4.7); none is drawn when absent. */
  readonly session?: Session;
  /** The reload offer the root draws when it is shown (ADM-11.2). */
  readonly reload?: ReloadOffer;
  /**
   * When given, the person is not signed in: the Sign-in screen is drawn in place of the frame,
   * with these values (NAV-1.8, NAV-13).
   */
  readonly signIn?: SignInValues;
}

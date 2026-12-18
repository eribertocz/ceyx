/** The properties of the root of the Shell (`Root.svelte`). */
import type { Theme } from "../design_layer";
import type { InstallationDocument } from "../server_client/calls/index";
import type { Catalog } from "../texts";
import type { PreferencesSource } from "./preferences/source";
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
  /** The catalog of the interface language. */
  readonly catalog: Catalog;
  /** What "Sign out" does. */
  readonly onSignOut: () => void;
  /** What the Preferences screen is drawn from, once the person's record can be read. */
  readonly preferences?: PreferencesSource;
  /** The session part whose warning the root draws (SGN-4.7); none is drawn when absent. */
  readonly session?: Session;
  /**
   * When given, the person is not signed in: the Sign-in screen is drawn in place of the frame,
   * with these values (NAV-1.8, NAV-13).
   */
  readonly signIn?: SignInValues;
}

/** The properties of the root of the Shell (`Root.svelte`). */
import type { Theme } from "../design_layer";
import type { InstallationDocument } from "../server_client/calls/index";
import type { Catalog } from "../texts";
import type { PreferencesSource } from "./preferences/source";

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
}

/**
 * The person signed in, as the start of the Shell reads them (CON-19.8): their record, read once
 * and written through it; their preferences, applied to the document at once (DSG-9.2, NAV-14.4);
 * and what they may do. A change the server refuses is told to what shows it: a preference to its
 * card (NAV-14.4), a favorite or a pinned item to the lists and to a notice (NAV-21.5).
 */
import type { SystemAppearance } from "../design_layer";
import type { Ports } from "../server_client";
import {
  type CapabilitiesDocument,
  type Called,
  type InstallationDocument,
  type PersonRecord,
  ServerCalls,
} from "../server_client/calls/index";
import { ListsShown } from "./person_lists.svelte";
import { appearanceOf, applyAppearance } from "./preferences/appearance";
import { PreferencesEditor, failureMessage } from "./preferences/editor";
import type { LiveCatalog, LiveRootProperties } from "./preferences/live.svelte";
import type { PreferencesSource } from "./preferences/source";

/** The `formats` locales `called` offers; none when the capabilities cannot be read. */
function offeredLocales(called: Called<CapabilitiesDocument>): readonly string[] {
  return called.kind === "document" ? called.value.languages.locales : [];
}

/**
 * The preferences of the person in `page`, read through `calls` and applied to the document and
 * to `catalog` under the appearance the system asks for, and to the theme of `root` once drawn.
 */
export function personOf(
  page: Document,
  calls: ServerCalls,
  system: SystemAppearance,
  installation: InstallationDocument,
  catalog: LiveCatalog,
  root: RootHolder,
) {
  const editor = new PreferencesEditor((change) => record.change(change), {
    applied: (preferences) => {
      const appearance = appearanceOf(preferences, system, installation.language);
      applyAppearance(page.documentElement, appearance);
      catalog.use(appearance.language);
      if (root.properties !== undefined) {
        root.properties.theme = appearance.theme;
      }
    },
  });
  const record = calls.person({
    changed: (state) => {
      editor.held(state);
      if (root.properties !== undefined) {
        root.properties.person = state.person;
      }
    },
    failed: (failure, changes) => {
      if (changes.preferences !== undefined) {
        editor.failed(failure);
      }
      if (failure.kind === "error" && lists.refused(changes)) {
        root.properties?.signedIn?.announcer.notice({
          identity: "lists",
          tone: "negative",
          message: failureMessage(failure),
        });
      }
    },
  });
  const lists = new ListsShown((change) => {
    record.change(change);
  });
  const capabilities = calls.capabilities();
  const source: PreferencesSource = {
    editor,
    sessions: {
      list: () => calls.sessions("auto"),
      end: (session) => calls.endSession(session, "act"),
    },
    locales: async () => offeredLocales(await capabilities.ask("auto")),
    installationLocale: installation.locale,
  };
  return { record, source, capabilities, lists };
}

/** The properties of the root once drawn, which a change of the person reaches. */
export interface RootHolder {
  properties?: LiveRootProperties;
}

/**
 * The calls whose person's record is always `record`: the read of `GET /me` that tells whether
 * the person is signed in is the read of their preferences, sent once.
 */
export class CallsOfRecord extends ServerCalls {
  readonly #record: PersonRecord;

  /** The calls sent through `ports`, with `record` as the person's record. */
  constructor(ports: Ports, record: PersonRecord) {
    super(ports);
    this.#record = record;
  }

  /** The person's record given at construction, whatever listener is asked for. */
  override person(): PersonRecord {
    return this.#record;
  }
}

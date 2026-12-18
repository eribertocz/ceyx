/**
 * The start of the Shell: it reads the installation values (CON-43.1), puts the design layer on
 * the document with the installation's brand scale, reads the person's record (`GET /me`) for
 * their language, theme and density (CON-19.8), and draws the root of the screens of 0.2.0
 * (NAV-1.1) in the person's language, else the installation's. A change of preference applies at
 * once to the document and its texts, without a reload (DSG-9.2, NAV-14.4). Until
 * `GET /installation` answers nothing is drawn (NAV-1.8); what is shown when it cannot be read is
 * the work of the notice screens, and which of Sign-in or the frame is drawn the work of the
 * session part of the Shell.
 */
import { designStylesheet, type SystemAppearance } from "../design_layer";
import { browserPorts, type Ports } from "../server_client";
import {
  type CapabilitiesDocument,
  type Called,
  type InstallationDocument,
  ServerCalls,
} from "../server_client/calls/index";
import { navigationProtocol, type TimelineEntry } from "./frame/connection";
import { mountRoot } from "./Mount.svelte";
import { appearanceOf, applyAppearance } from "./preferences/appearance";
import { PreferencesEditor } from "./preferences/editor";
import {
  LiveCatalog,
  liveRootProperties,
  type LiveRootProperties,
} from "./preferences/live.svelte";
import type { PreferencesSource } from "./preferences/source";

/** What the Shell takes from the browser when it starts. */
export interface ShellEnvironment {
  /** The ports of the server client. */
  readonly ports: Ports;
  /** The entries of the performance timeline of the document. */
  readonly timeline: readonly TimelineEntry[];
  /** What the system asks for as appearance. */
  readonly system: SystemAppearance;
  /** The path of the address. */
  readonly path: string;
  /** Goes to `address`, leaving the application. */
  readonly leave: (address: string) => void;
}

/** What the browser gives the Shell when it starts. */
export function browserEnvironment(): ShellEnvironment {
  return {
    ports: browserPorts(),
    timeline: performance.getEntriesByType("navigation"),
    system: {
      prefersDark: matchMedia("(prefers-color-scheme: dark)").matches,
      prefersMoreContrast: matchMedia("(prefers-contrast: more)").matches,
    },
    path: location.pathname,
    leave: (address) => {
      location.assign(address);
    },
  };
}

/** What removes the Shell from the page. */
export type StopShell = () => void;

/** Removes nothing: the Shell drew nothing. */
const NOTHING_DRAWN: StopShell = () => undefined;

/** The `formats` locales `called` offers; none when the capabilities cannot be read. */
function offeredLocales(called: Called<CapabilitiesDocument>): readonly string[] {
  return called.kind === "document" ? called.value.languages.locales : [];
}

/**
 * The preferences of the person in `page`, read through `calls` and applied to the document and
 * to `catalog` under the appearance the system asks for, and to the theme of `root` once drawn.
 */
function personPreferences(
  page: Document,
  calls: ServerCalls,
  environment: ShellEnvironment,
  installation: InstallationDocument,
  catalog: LiveCatalog,
  root: () => LiveRootProperties | undefined,
) {
  const editor = new PreferencesEditor((change) => record.change(change), {
    applied: (preferences) => {
      const appearance = appearanceOf(preferences, environment.system, installation.language);
      applyAppearance(page.documentElement, appearance);
      catalog.use(appearance.language);
      const properties = root();
      if (properties !== undefined) {
        properties.theme = appearance.theme;
      }
    },
  });
  const record = calls.person({
    changed: (state) => editor.held(state),
    failed: (failure) => editor.failed(failure),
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
  return { record, source };
}

/**
 * Starts the Shell in `target`, inside `page`, with `environment`, and returns what removes it.
 * "Sign out" goes to the address of its answer, or else to `/` (NAV-1.9).
 */
export async function startShell(
  page: Document,
  target: HTMLElement,
  environment: ShellEnvironment,
): Promise<StopShell> {
  const calls = new ServerCalls(environment.ports);
  const read = await calls.installation();
  if (read.kind !== "document") {
    return NOTHING_DRAWN;
  }
  const installation = read.value;
  const sheet = new CSSStyleSheet();
  sheet.replaceSync(designStylesheet(installation.scale));
  page.adoptedStyleSheets = [...page.adoptedStyleSheets, sheet];
  const initial = appearanceOf({}, environment.system, installation.language);
  applyAppearance(page.documentElement, initial);
  const catalog = new LiveCatalog(initial.language);
  let properties: LiveRootProperties | undefined;
  const person = personPreferences(
    page,
    calls,
    environment,
    installation,
    catalog,
    () => properties,
  );
  const readMe = await person.record.read("auto");
  const preferences = person.source.editor.view.preferences;
  properties = liveRootProperties({
    installation,
    protocol: navigationProtocol(environment.timeline),
    theme: appearanceOf(preferences, environment.system, installation.language).theme,
    path: environment.path,
    catalog,
    onSignOut: () => {
      void calls.signOut().then((outcome) => {
        if (outcome.kind === "document") {
          environment.leave(outcome.value.address ?? "/");
        }
      });
    },
    ...(readMe.kind === "document" ? { preferences: person.source } : {}),
  });
  return mountRoot(target, properties);
}

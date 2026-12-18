/**
 * The start of the Shell: it reads the installation values (CON-43.1), puts the design layer on
 * the document with the installation's brand scale, and draws the root of the screens of 0.2.0
 * (NAV-1.1). Until `GET /installation` answers nothing is drawn (NAV-1.8); what is shown when it
 * cannot be read is the work of the notice screens. When the person is not signed in the root
 * draws the Sign-in screen in place of the frame, in the language of NAV-6.5 (NAV-13,
 * `signin/session.ts`). Signed in, it reads the person's record (`GET /me`) for their language,
 * theme and density (CON-19.8), and draws the frame in the person's language, else the
 * installation's. A change of preference applies at once to the document and its texts, without a
 * reload (DSG-9.2, NAV-14.4).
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
import { signInValuesOf, type SignInValues } from "./signin";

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
  /** The browser's languages, in its order of preference; none when absent. */
  readonly languages?: readonly string[];
  /** The fragment of the address, `#` included, removed from the address; none when absent. */
  readonly takeFragment?: () => string;
}

/** The fragment of the address of the document, removed from the address once read. */
function takeLocationFragment(): string {
  const fragment = location.hash;
  if (fragment !== "") {
    history.replaceState(history.state, "", `${location.pathname}${location.search}`);
  }
  return fragment;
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
    languages: navigator.languages,
    takeFragment: takeLocationFragment,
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

/** "Sign out": goes to the address of its answer, or else to `/` (NAV-1.9). */
function signOutOf(calls: ServerCalls, environment: ShellEnvironment): () => void {
  return () => {
    void calls.signOut().then((outcome) => {
      if (outcome.kind === "document") {
        environment.leave(outcome.value.address ?? "/");
      }
    });
  };
}

/** The values of the Sign-in screen, or none when the person is signed in (NAV-13). */
function signInOf(
  calls: ServerCalls,
  environment: ShellEnvironment,
  installation: InstallationDocument,
): Promise<SignInValues | undefined> {
  return signInValuesOf(
    calls,
    {
      languages: environment.languages ?? [],
      path: environment.path,
      leave: environment.leave,
      takeFragment: environment.takeFragment ?? (() => ""),
    },
    installation,
  );
}

/** Draws the Sign-in screen with `signIn` in `target`, inside `page` (NAV-13). */
function startSignIn(
  page: Document,
  target: HTMLElement,
  environment: ShellEnvironment,
  calls: ServerCalls,
  installation: InstallationDocument,
  signIn: SignInValues,
): StopShell {
  const appearance = appearanceOf({}, environment.system, signIn.language);
  applyAppearance(page.documentElement, appearance);
  return mountRoot(target, {
    signIn,
    installation,
    protocol: navigationProtocol(environment.timeline),
    theme: appearance.theme,
    path: environment.path,
    catalog: new LiveCatalog(appearance.language),
    onSignOut: signOutOf(calls, environment),
  });
}

/**
 * Draws the frame in `target`, inside `page`, in the person's preferences once their record is
 * read, else in the installation's language (DSG-9.2, CON-19.8).
 */
async function startSignedIn(
  page: Document,
  target: HTMLElement,
  environment: ShellEnvironment,
  calls: ServerCalls,
  installation: InstallationDocument,
): Promise<StopShell> {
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
    onSignOut: signOutOf(calls, environment),
    ...(readMe.kind === "document" ? { preferences: person.source } : {}),
  });
  return mountRoot(target, properties);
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
  const signIn = await signInOf(calls, environment, installation);
  if (signIn !== undefined) {
    return startSignIn(page, target, environment, calls, installation, signIn);
  }
  return startSignedIn(page, target, environment, calls, installation);
}

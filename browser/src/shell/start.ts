/**
 * The start of the Shell: it reads the installation values (CON-43.1), puts the design layer on
 * the document with the installation's brand scale, and draws the root of the screens of 0.2.0
 * (NAV-1.1). Until `GET /installation` answers nothing is drawn (NAV-1.8); what is shown when it
 * cannot be read is the work of the notice screens. When the person is not signed in the root
 * draws the Sign-in screen in place of the frame, in the language of NAV-6.5 (NAV-13,
 * `signin/session.ts`). Signed in, it reads the person's record (`GET /me`) for their language,
 * theme and density (CON-19.8), and draws the frame in the person's language, else the
 * installation's. A change of preference applies at once to the document and its texts, without a
 * reload (DSG-9.2, NAV-14.4). Signed in, a link to an address of a screen opens through the router,
 * without loading the page, and each address shown is read for what it shows (NAV-1.3, NAV-16.1).
 */
import { designStylesheet, type SystemAppearance } from "../design_layer";
import {
  type AddressReads,
  type HistoryPort,
  Router,
  browserHistory,
  linkPressOf,
  memoryHistory,
  routedHref,
  shownAt,
} from "../router";
import { browserPorts, type Ports, versionHeardPorts } from "../server_client";
import {
  type CapabilitiesDocument,
  type Called,
  type InstallationDocument,
  type PersonRecord,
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
import { APPLICATION_VERSION, ReloadOffer } from "./reload";
import { Session } from "./session";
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
  /** The query of the address, with its `?`; none when it has none. */
  readonly query?: string;
  /**
   * The History API; without it, or when it stands at another path than `path`, the address stays
   * in memory (NAV-1.7).
   */
  readonly history?: HistoryPort;
  /** Goes to `address`, leaving the application and replacing the page (SGN-7.3). */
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
    query: location.search,
    history: browserHistory(),
    leave: (address) => {
      location.replace(address);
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
  root: RootHolder,
) {
  const editor = new PreferencesEditor((change) => record.change(change), {
    applied: (preferences) => {
      const appearance = appearanceOf(preferences, environment.system, installation.language);
      applyAppearance(page.documentElement, appearance);
      catalog.use(appearance.language);
      if (root.properties !== undefined) {
        root.properties.theme = appearance.theme;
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
  return { record, source, capabilities };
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

/** The person's preferences and what they apply to, made before the person is known. */
interface PersonStart {
  readonly person: ReturnType<typeof personPreferences>;
  readonly catalog: LiveCatalog;
  readonly root: RootHolder;
  /** The reload offer (ADM-11.2). */
  readonly reload: ReloadOffer;
}

/** The properties of the root once drawn, which a change of preference reaches. */
interface RootHolder {
  properties?: LiveRootProperties;
}

/**
 * The calls whose person's record is always `record`: the read of `GET /me` that tells whether
 * the person is signed in is the read of their preferences, sent once.
 */
class CallsOfRecord extends ServerCalls {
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

/**
 * The history the router of `environment` follows: the History API when it stands at the path of
 * the environment; otherwise, as for a page that starts the Shell at another path than its own,
 * the address of the environment kept in memory.
 */
function historyOf(environment: ShellEnvironment): HistoryPort {
  const { history, path, query = "" } = environment;
  return history !== undefined && history.location().path === path
    ? history
    : memoryHistory({ path, query });
}

/** The reads of an address (NAV-16.1), through `calls` and the person's `capabilities`. */
function addressReads(calls: ServerCalls, person: PersonStart["person"]): AddressReads {
  const library = calls.library();
  return {
    folder: (id, signal) => library.folder(id, "act", signal),
    entry: (id, signal) => library.entry(id, "act", signal),
    may: async () => {
      const called = await person.capabilities.ask("auto");
      return called.kind === "document" ? called.value.may : [];
    },
  };
}

/**
 * Follows the addresses of `router` in `properties`: each one shown is read for what it shows, a
 * later address replacing a read still running; and a press on a link of `target` to an address
 * of a screen opens it without loading the page (NAV-1.7). Returns what stops it.
 */
function followAddresses(
  target: HTMLElement,
  router: Router,
  reads: AddressReads,
  properties: LiveRootProperties,
): () => void {
  let running: AbortController | undefined;
  const show = (): void => {
    running?.abort();
    const current = new AbortController();
    running = current;
    const address = router.address;
    void shownAt(address, reads, current.signal).then((shown) => {
      if (!current.signal.aborted) {
        properties.shown = shown;
      }
    });
  };
  const stopListening = router.listen(() => {
    const { path, query } = router.location;
    properties.path = path;
    properties.query = query;
    properties.shown = undefined;
    show();
  });
  const pressed = (event: MouseEvent): void => {
    const href = routedHref(linkPressOf(event), location.origin);
    if (href !== undefined) {
      event.preventDefault();
      router.open(href);
    }
  };
  target.addEventListener("click", pressed);
  show();
  return () => {
    running?.abort();
    stopListening();
    target.removeEventListener("click", pressed);
  };
}

/**
 * Draws the frame in `target` in the person's preferences when their record was read, else in
 * the installation's language (DSG-9.2, CON-19.8), with the session warning (SGN-4.7).
 */
function startSignedIn(
  target: HTMLElement,
  environment: ShellEnvironment,
  calls: ServerCalls,
  installation: InstallationDocument,
  start: PersonStart,
): StopShell {
  const { person, catalog, root, reload } = start;
  const preferences = person.source.editor.view.preferences;
  const session = new Session({
    ports: environment.ports,
    now: () => performance.now(),
    place: () => location.pathname + location.search,
    leave: environment.leave,
  });
  session.start();
  const router = new Router(historyOf(environment));
  const properties = liveRootProperties({
    installation,
    protocol: navigationProtocol(environment.timeline),
    theme: appearanceOf(preferences, environment.system, installation.language).theme,
    path: router.location.path,
    query: router.location.query,
    catalog,
    onSignOut: signOutOf(calls, environment),
    session,
    reload,
    ...(person.record.state === undefined ? {} : { preferences: person.source }),
  });
  root.properties = properties;
  const unmount = mountRoot(target, properties);
  const stopFollowing = followAddresses(target, router, addressReads(calls, person), properties);
  return () => {
    stopFollowing();
    session.stop();
    unmount();
  };
}

/**
 * Starts the Shell in `target`, inside `page`, with `environment`, and returns what removes it.
 * "Sign out" goes to the address of its answer, or else to `/` (NAV-1.9). Every call hears the
 * version of the server that answers, for the reload offer (ADM-11.2). Signed in, the session
 * part reads the event stream and draws the session warning (SGN-4.7).
 */
export async function startShell(
  page: Document,
  target: HTMLElement,
  given: ShellEnvironment,
): Promise<StopShell> {
  const reload = new ReloadOffer(APPLICATION_VERSION, () => {
    given.leave(location.pathname + location.search + location.hash);
  });
  const environment: ShellEnvironment = {
    ...given,
    ports: versionHeardPorts(given.ports, (version) => {
      reload.heard(version);
    }),
  };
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
  const root: RootHolder = {};
  const person = personPreferences(page, calls, environment, installation, catalog, root);
  const recorded = new CallsOfRecord(environment.ports, person.record);
  const signIn = await signInOf(recorded, environment, installation);
  if (signIn !== undefined) {
    return startSignIn(page, target, environment, calls, installation, signIn);
  }
  return startSignedIn(target, environment, calls, installation, {
    person,
    catalog,
    root,
    reload,
  });
}

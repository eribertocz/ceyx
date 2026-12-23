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
import { type HistoryPort, Router, browserHistory, memoryHistory } from "../router";
import { browserPorts, type Ports, type StreamMessage, versionHeardPorts } from "../server_client";
import {
  type CapabilitiesDocument,
  type Called,
  type EventDocument,
  type InstallationDocument,
  type PersonRecord,
  ServerCalls,
} from "../server_client/calls/index";
import { Announcer } from "./announce";
import { navigationProtocol, type TimelineEntry } from "./frame/connection";
import { retryingListener } from "./frame/retrying";
import { addressReads, followAddresses } from "./frame/screens";
import { mountRoot } from "./Mount.svelte";
import { appearanceOf, applyAppearance } from "./preferences/appearance";
import { PreferencesEditor } from "./preferences/editor";
import {
  LiveCatalog,
  liveRootProperties,
  type LiveRootProperties,
} from "./preferences/live.svelte";
import type { PreferencesSource } from "./preferences/source";
import { heldOf, type SignedIn } from "./properties";
import { APPLICATION_VERSION, ReloadOffer } from "./reload";
import { Session, eventOf, type SessionOptions } from "./session";
import { signInValuesOf, type SignInValues } from "./signin";

/** What the Shell takes from the browser when it starts. */
export interface ShellEnvironment {
  /** The ports of the server client. */
  readonly ports: Ports;
  /** The entries of the performance timeline of the document. */
  readonly timeline: readonly TimelineEntry[];
  /** The fragment of the address, with its `#`; none when it has none. */
  readonly fragment?: string;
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
    fragment: location.hash,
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
    changed: (state) => {
      editor.held(state);
      if (root.properties !== undefined) {
        root.properties.person = state.person;
      }
    },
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

/** The session part, which also hears the capabilities change (CON-12.3). */
class HearingSession extends Session {
  /** What asks for the capabilities again. */
  readonly #changed: (event: EventDocument) => void;

  /** The session part of `options`, telling `changed` of each event of the stream. */
  constructor(options: SessionOptions, changed: (event: EventDocument) => void) {
    super(options);
    this.#changed = changed;
  }

  /** Hears `message` as the session part does, and tells its event. */
  override async heard(message: StreamMessage): Promise<void> {
    await super.heard(message);
    const event = await eventOf(message);
    if (event !== undefined) {
      this.#changed(event);
    }
  }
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
  const keep = (called: Called<CapabilitiesDocument>): void => {
    properties.held = heldOf(called.kind === "document" ? called.value : undefined);
  };
  const session = new HearingSession(
    {
      ports: environment.ports,
      now: () => performance.now(),
      place: () => location.pathname + location.search,
      leave: environment.leave,
    },
    (event) => void person.capabilities.heard(event)?.then(keep),
  );
  const router = new Router(historyOf(environment));
  const announcer = new Announcer(() => {
    followed.again();
  });
  const formats = preferences.formats ?? installation.locale;
  const signedIn: SignedIn = {
    calls: new ServerCalls(
      environment.ports,
      retryingListener((text) => {
        announcer.say(text);
      }, formats),
    ),
    announcer,
    changePerson: (change) => {
      person.record.change(change);
    },
    open: (href) => {
      router.open(href);
    },
    again: () => {
      followed.again();
    },
    now: environment.ports.now,
  };
  const state = person.record.state;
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
    fragment: environment.fragment ?? "",
    signedIn,
    ...(state === undefined ? {} : { preferences: person.source, person: state.person }),
  });
  root.properties = properties;
  const unmount = mountRoot(target, properties);
  const reads = addressReads(signedIn.calls, person.capabilities);
  const followed = followAddresses({ target, router, reads, properties });
  session.start();
  void person.capabilities.ask("auto").then(keep);
  return () => {
    followed.stop();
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

/**
 * The start of the Shell: it reads the installation values (CON-43.1), puts the design layer on
 * the document with the installation's brand scale, and draws the root of the screens of 0.2.0
 * (NAV-1.1). Until `GET /installation` answers nothing is drawn (NAV-1.8) but, once 400 ms passed,
 * the logo that says "wait" (IDY-3), as also while Ceyx leaves for the sign-in page; what is shown
 * when it cannot be read is the work of the notice screens. When the person is not signed in the root
 * draws the Sign-in screen in place of the frame, in the language of NAV-6.5 (NAV-13,
 * `signin/session.ts`). Signed in, it reads the person's record (`GET /me`) for their language,
 * theme and density (CON-19.8), and draws the frame in the person's language, else the
 * installation's. A change of preference applies at once to the document and its texts, without a
 * reload (DSG-9.2, NAV-14.4). Signed in, a link to an address of a screen opens through the router,
 * without loading the page, and each address shown is read for what it shows (NAV-1.3, NAV-16.1).
 */
import { FolderNews } from "../administration/folders/news";
import { typefaceReady, type SystemAppearance } from "../design_layer";
import { type HistoryPort, Router, browserHistory, memoryHistory } from "../router";
import { browserPorts, type Ports, type StreamMessage, versionHeardPorts } from "../server_client";
import {
  type CapabilitiesDocument,
  type Called,
  type EventDocument,
  type InstallationDocument,
  ServerCalls,
} from "../server_client/calls/index";
import { Announcer } from "./announce";
import { navigationProtocol, type TimelineEntry } from "./frame/connection";
import { retryingListener } from "./frame/retrying";
import { addressReads, followAddresses } from "./frame/screens";
import { mountRoot } from "./Mount.svelte";
import { CallsOfRecord, personOf, type RootHolder } from "./person";
import { appearanceOf, applyAppearance } from "./preferences/appearance";
import { LiveCatalog, liveRootProperties } from "./preferences/live.svelte";
import { PageLook, Waits } from "./notices";
import { heldOf, type SignedIn } from "./properties";
import { ReadOnlyMode } from "./read_only";
import { APPLICATION_VERSION, ReloadOffer } from "./reload";
import { Session, eventOf, type SessionOptions } from "./session";
import { readySignIn, signInValuesOf, type SignInValues } from "./signin";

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

/**
 * The longest the first drawing waits for the typeface, in milliseconds, while the first answers of
 * the server are read too: on a connection that slow the text is drawn in the next family.
 */
const TYPEFACE_WAIT = 3000;

/** Removes nothing: the Shell drew nothing. */
const NOTHING_DRAWN: StopShell = () => undefined;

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
  readonly person: ReturnType<typeof personOf>;
  readonly catalog: LiveCatalog;
  readonly root: RootHolder;
  /** The reload offer (ADM-11.2). */
  readonly reload: ReloadOffer;
  /** Whether the server that answers is read-only (REL-6.4). */
  readonly readOnly: ReadOnlyMode;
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

/** The session part, whose stream the rest of the Shell hears too (CON-12.3, REL-6.4). */
class HearingSession extends Session {
  /** What hears each event too, in the order of the stream. */
  readonly #hearer: (event: EventDocument) => void;
  /** The end of the reading of the last message, so that the events are told in their order. */
  #read: Promise<void> = Promise.resolve();

  /** The session part of `options`, telling `hearer` of each event of its stream. */
  constructor(options: SessionOptions, hearer: (event: EventDocument) => void) {
    super(options);
    this.#hearer = hearer;
  }

  /** Hears `message` as the session part does, and tells its event. */
  override async heard(message: StreamMessage): Promise<void> {
    await super.heard(message);
    const reading = eventOf(message);
    this.#read = this.#read.then(async () => {
      const event = await reading;
      if (event !== undefined) {
        this.#hearer(event);
      }
    });
    await this.#read;
  }
}

/** Tells `news` the folder `event` names, or every folder when the stream lost some (CON-14.13). */
function tellFolders(news: FolderNews, event: EventDocument): void {
  if (event.event === "library_changed" && event.about?.folder !== undefined) {
    news.tell(event.about.folder);
  } else if (event.event === "resync") {
    news.tell(undefined);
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
  const { person, catalog, root, reload, readOnly } = start;
  const preferences = person.source.editor.view.preferences;
  const keep = (called: Called<CapabilitiesDocument>): void => {
    properties.held = heldOf(called.kind === "document" ? called.value : undefined);
  };
  const news = new FolderNews();
  const session = new HearingSession(
    {
      ports: environment.ports,
      now: () => performance.now(),
      place: () => location.pathname + location.search,
      leave: environment.leave,
    },
    (event) => {
      readOnly.heard(event);
      void person.capabilities.heard(event)?.then(keep);
      tellFolders(news, event);
    },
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
    lists: person.lists,
    replaceSearch: (text) => {
      router.replace({ screen: "search", text });
    },
    open: (href) => {
      router.open(href);
    },
    again: () => {
      followed.again();
    },
    news,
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
    readOnly,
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
    person.stop();
    followed.stop();
    session.stop();
    unmount();
  };
}

/**
 * What the Shell starts with: `given`, whose calls hear the version of the server that answers, for
 * `reload` (ADM-11.2), and the outcome of each act, for `readOnly` (REL-6.4), and which begins to
 * wait when it leaves for the sign-in page (IDY-3.2).
 */
function heardEnvironment(
  given: ShellEnvironment,
  reload: ReloadOffer,
  readOnly: ReadOnlyMode,
  waits: Waits,
): ShellEnvironment {
  return {
    ...given,
    leave: waits.leaving(given.leave),
    ports: {
      ...versionHeardPorts(given.ports, (version) => {
        reload.heard(version);
      }),
      acted: (outcome) => {
        readOnly.acted(outcome);
      },
    },
  };
}

/**
 * Starts the Shell in `target`, inside `page`, with `environment`, and returns what removes it.
 * "Sign out" goes to the address of its answer, or else to `/` (NAV-1.9). Every call hears the
 * version of the server that answers, for the reload offer (ADM-11.2), and the outcome of
 * each act, for the read-only line (REL-6.4). Signed in, the session
 * part reads the event stream and draws the session warning (SGN-4.7). Nothing is drawn before the
 * typeface is there, so that no text moves when it comes (UXQ-1.2).
 */
export async function startShell(
  page: Document,
  target: HTMLElement,
  given: ShellEnvironment,
): Promise<StopShell> {
  const reload = new ReloadOffer(APPLICATION_VERSION, () => {
    given.leave(location.pathname + location.search + location.hash);
  });
  const readOnly = new ReadOnlyMode();
  const look = new PageLook(page, given);
  const waits = new Waits({ target, wait: given.ports.wait, dressed: () => look.language() });
  const environment = heardEnvironment(given, reload, readOnly, waits);
  const typeface = Promise.race([typefaceReady(page), environment.ports.wait(TYPEFACE_WAIT)]);
  const calls = new ServerCalls(environment.ports);
  const asked = calls.installation();
  waits.open();
  const read = await asked;
  if (read.kind !== "document") {
    waits.arrived();
    return NOTHING_DRAWN;
  }
  const installation = read.value;
  const initial = look.put(installation.language, installation.scale);
  const catalog = new LiveCatalog(initial.language);
  const root: RootHolder = {};
  const person = personOf(page, calls, environment.system, installation, catalog, root);
  const recorded = new CallsOfRecord(environment.ports, person.record);
  const signIn = await signInOf(recorded, environment, installation);
  await Promise.all([typeface, signIn === undefined ? undefined : readySignIn()]);
  const stop =
    signIn === undefined
      ? startSignedIn(target, environment, calls, installation, {
          person,
          catalog,
          root,
          reload,
          readOnly,
        })
      : startSignIn(page, target, environment, calls, installation, signIn);
  waits.arrived();
  return () => {
    waits.stop();
    stop();
  };
}

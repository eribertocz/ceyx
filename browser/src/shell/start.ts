/**
 * The start of the Shell: it reads the installation values (CON-43.1), puts the design layer on
 * the document with the installation's brand scale, and draws the root of the screens of 0.2.0
 * (NAV-1.1) in the installation's language. Until `GET /installation` answers nothing is drawn
 * (NAV-1.8); what is shown when it cannot be read is the work of the notice screens. When the
 * person is not signed in the root draws the Sign-in screen in place of the frame, in the
 * language of NAV-6.5 (NAV-13, `signin/session.ts`).
 */
import { designStylesheet, themeOf, type SystemAppearance } from "../design_layer";
import { browserPorts, type Ports } from "../server_client";
import { ServerCalls } from "../server_client/calls/index";
import { catalogOf } from "../texts";
import { navigationProtocol, type TimelineEntry } from "./frame/connection";
import { mountRoot } from "./Mount.svelte";
import { Session } from "./session";
import { signInValuesOf } from "./signin";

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

/**
 * Starts the Shell in `target`, inside `page`, with `environment`, and returns what removes it.
 * "Sign out" goes to the address of its answer, or else to `/` (NAV-1.9). Signed in, the session
 * part reads the event stream and draws the session warning (SGN-4.7).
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
  const theme = themeOf({ theme: "system" }, environment.system);
  const sheet = new CSSStyleSheet();
  sheet.replaceSync(designStylesheet(installation.scale));
  page.adoptedStyleSheets = [...page.adoptedStyleSheets, sheet];
  const signIn = await signInValuesOf(
    calls,
    {
      languages: environment.languages ?? [],
      path: environment.path,
      leave: environment.leave,
      takeFragment: environment.takeFragment ?? (() => ""),
    },
    installation,
  );
  const language = signIn?.language ?? installation.language;
  page.documentElement.lang = language;
  page.documentElement.dataset["theme"] = theme;
  page.documentElement.dataset["density"] = "comfortable";
  const session =
    signIn === undefined
      ? new Session({
          ports: environment.ports,
          now: () => performance.now(),
          place: () => location.pathname + location.search,
          leave: environment.leave,
        })
      : undefined;
  session?.start();
  const unmount = mountRoot(target, {
    ...(signIn === undefined ? {} : { signIn }),
    installation,
    protocol: navigationProtocol(environment.timeline),
    theme,
    path: environment.path,
    catalog: catalogOf(language),
    onSignOut: () => {
      void calls.signOut().then((outcome) => {
        if (outcome.kind === "document") {
          environment.leave(outcome.value.address ?? "/");
        }
      });
    },
    ...(session === undefined ? {} : { session }),
  });
  return () => {
    session?.stop();
    unmount();
  };
}

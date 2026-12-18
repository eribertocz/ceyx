/**
 * The start of the Shell: it reads the installation values (CON-43.1), puts the design layer on
 * the document with the installation's brand scale, and draws the root of the screens of 0.2.0
 * (NAV-1.1) in the installation's language. Until `GET /installation` answers nothing is drawn
 * (NAV-1.8); what is shown when it cannot be read is the work of the notice screens, and which of
 * Sign-in or the frame is drawn the work of the session part of the Shell.
 */
import { designStylesheet, themeOf, type SystemAppearance } from "../design_layer";
import { browserPorts, type Ports } from "../server_client";
import { ServerCalls } from "../server_client/calls/index";
import { catalogOf } from "../texts";
import { navigationProtocol, type TimelineEntry } from "./frame/connection";
import { mountRoot } from "./Mount.svelte";
import { Session } from "./session";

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
  };
}

/** What removes the Shell from the page. */
export type StopShell = () => void;

/** Removes nothing: the Shell drew nothing. */
const NOTHING_DRAWN: StopShell = () => undefined;

/**
 * Starts the Shell in `target`, inside `page`, with `environment`, and returns what removes it.
 * "Sign out" goes to the address of its answer, or else to `/` (NAV-1.9). The session part reads
 * the event stream and draws the session warning (SGN-4.7).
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
  page.documentElement.lang = installation.language;
  page.documentElement.dataset["theme"] = theme;
  page.documentElement.dataset["density"] = "comfortable";
  const session = new Session({
    ports: environment.ports,
    now: () => performance.now(),
    place: () => location.pathname + location.search,
    leave: environment.leave,
  });
  session.start();
  const unmount = mountRoot(target, {
    installation,
    protocol: navigationProtocol(environment.timeline),
    theme,
    path: environment.path,
    catalog: catalogOf(installation.language),
    onSignOut: () => {
      void calls.signOut().then((outcome) => {
        if (outcome.kind === "document") {
          environment.leave(outcome.value.address ?? "/");
        }
      });
    },
    session,
  });
  return () => {
    session.stop();
    unmount();
  };
}

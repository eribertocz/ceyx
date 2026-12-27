// What the tests of the Preferences screen share: the root drawn at `/preferences` over an
// invented person, the sessions of `screen.test.ts` and an editor whose writes the test answers.
import { FolderNews } from "../../../src/administration/folders/news";
import { render } from "@testing-library/svelte";
import { vi } from "vitest";

import { ServerCalls } from "../../../src/server_client/calls/index";
import type {
  Called,
  Ending,
  InstallationDocument,
  PersonChange,
  PersonState,
  Preferences,
  Session,
  SessionsDocument,
} from "../../../src/server_client/calls/index";
import { Root } from "../../../src/shell";
import { Announcer } from "../../../src/shell/announce";
import { ListsShown } from "../../../src/shell/person_lists.svelte";
import type { RootProperties } from "../../../src/shell/properties";
import { PreferencesEditor } from "../../../src/shell/preferences/editor";
import { LiveCatalog } from "../../../src/shell/preferences/live.svelte";
import { Library } from "../../administration/library";

/** The installation of these tests. */
export const INSTALLATION: InstallationDocument = {
  contract: "ceyx.installation",
  contract_version: "1.0.0",
  development: false,
  language: "en",
  locale: "en-US",
};

/** The handle of an invented session, of one repeated hexadecimal `digit`. */
export function handleOf(digit: string): string {
  return digit.repeat(64);
}

/** The invented sessions: this computer, a phone and a tablet. */
export const SESSIONS: readonly Session[] = [
  {
    handle: handleOf("a"),
    kind: "person",
    device: "computer",
    started: "2026-12-18T08:12:00Z",
    last_used: "2026-12-18T08:30:00Z",
    current: true,
  },
  {
    handle: handleOf("b"),
    kind: "person",
    device: "phone",
    started: "2026-12-17T19:40:00Z",
    last_used: "2026-12-18T07:55:00Z",
    current: false,
  },
  {
    handle: handleOf("c"),
    kind: "person",
    device: "tablet",
    started: "2026-12-15T10:03:00Z",
    last_used: "2026-12-16T16:21:00Z",
    current: false,
  },
];

/** The person's record, with `preferences`, a name and an e-mail unless `identity` says. */
export function personState(
  preferences: Preferences,
  identity: { readonly name?: string; readonly email?: string } = {
    name: "Mariana Rojas",
    email: "mariana.rojas@andina.example",
  },
): PersonState {
  return {
    identity: "state",
    person: {
      contract: "ceyx.person",
      contract_version: "1.0.0",
      id: { issuer: "https://identity.example.invalid", subject: "person-1" },
      last_sign_in: "2026-12-01",
      preferences,
      ...identity,
    },
  };
}

/** What a drawn screen gives its test. */
export interface DrawnScreen {
  /** The rendered root. */
  readonly view: ReturnType<typeof renderRoot>;
  /** The editor of the preferences. */
  readonly editor: PreferencesEditor;
  /** The changes written, in order. */
  readonly writes: PersonChange[];
  /** The sessions ended, by handle. */
  readonly ended: string[];
  /** The catalog of the interface language. */
  readonly catalog: LiveCatalog;
}

/** The options of a drawn screen. */
export interface ScreenOptions {
  /** The record read. */
  readonly state?: PersonState;
  /** The sessions listed. */
  readonly sessions?: readonly Session[];
  /** The answer of an end. */
  readonly ending?: Ending;
  /** The width of the window, in CSS px. */
  readonly width?: number;
}

/** A window `width` CSS px wide, whose resize observers observe nothing. */
export function windowOf(width: number): void {
  vi.stubGlobal("innerWidth", width);
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe(): void {}
      unobserve(): void {}
      disconnect(): void {}
    },
  );
}

/** The root of the Shell drawn with `properties`. */
function renderRoot(properties: RootProperties) {
  return render(Root, { props: properties });
}

/** The root drawn at `/preferences` with `options`, its record read and its chunk loaded. */
export async function drawPreferences(options: ScreenOptions = {}): Promise<DrawnScreen> {
  windowOf(options.width ?? 1440);
  const writes: PersonChange[] = [];
  const ended: string[] = [];
  const catalog = new LiveCatalog("en");
  const editor = new PreferencesEditor((change) => writes.push(change), {
    applied: (preferences) => catalog.use(preferences.language ?? "en"),
  });
  editor.held(options.state ?? personState({}));
  const list: Called<SessionsDocument> = {
    kind: "document",
    value: {
      contract: "ceyx.sessions",
      contract_version: "1.0.0",
      sessions: [...(options.sessions ?? SESSIONS)],
    },
  };
  const view = renderRoot({
    installation: INSTALLATION,
    protocol: "h2",
    theme: "light",
    path: "/preferences",
    catalog,
    onSignOut: () => undefined,
    signedIn: {
      calls: new ServerCalls(new Library([]).ports()),
      announcer: new Announcer(() => undefined),
      lists: new ListsShown(() => undefined),
      news: new FolderNews(),
      replaceSearch: () => undefined,
      open: () => undefined,
      again: () => undefined,
      now: () => 0,
    },
    preferences: {
      editor,
      sessions: {
        list: () => Promise.resolve(list),
        end: (session: Session) => {
          ended.push(session.handle);
          return Promise.resolve(options.ending ?? { kind: "document", value: "ended" });
        },
      },
      locales: () => Promise.resolve(["en-US", "en-GB", "es-ES"]),
      installationLocale: INSTALLATION.locale,
    },
  });
  await view.findByRole("heading", { level: 1 });
  return { view, editor, writes, ended, catalog };
}

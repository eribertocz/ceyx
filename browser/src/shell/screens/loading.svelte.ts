/**
 * The chunk of each screen (UXQ-6.3): loaded when the screen is first opened, and prepared when a
 * pointer or the focus reaches a link that leads to it. A chunk that could not be loaded is asked
 * for again the next time.
 */
import { addressOf } from "../../router";
import type { FramedScreen } from "../frame/screens";

/** A screen as its chunk gives it: each has the properties of Home, `ScreenProperties`. */
export type ScreenComponent = typeof import("./HomeScreen.svelte").default;

/** What loads the chunk of each screen. */
const CHUNKS: Readonly<Record<FramedScreen, () => Promise<{ default: ScreenComponent }>>> = {
  home: () => import("./HomeScreen.svelte"),
  search: () => import("./SearchScreen.svelte"),
  folders: () => import("./FoldersScreen.svelte"),
  trash: () => import("./TrashScreen.svelte"),
  administration: () => import("./AdministrationScreen.svelte"),
  activity: () => import("./ActivityScreen.svelte"),
  preferences: () => import("./PreferencesScreen.svelte"),
};

/** What there is of a screen: its component, or that its chunk could not be loaded. */
export type ScreenState =
  { readonly kind: "ready"; readonly component: ScreenComponent } | { readonly kind: "failed" };

/**
 * The screens whose chunk was asked for, each asked for once. What is there of them is a state and not
 * a promise a template waits for: such a template keeps the screen before it, whole, for as long as it
 * is shown (UXQ-6.2).
 */
export class ScreenChunks {
  readonly #asked = new Set<FramedScreen>();
  #states: Partial<Readonly<Record<FramedScreen, ScreenState>>> = $state.raw({});

  /** What there is of `screen` now; none while its chunk is being loaded. */
  of(screen: FramedScreen): ScreenState | undefined {
    return this.#states[screen];
  }

  /** Loads the chunk of `screen`, unless it was asked for; one that failed is asked for again. */
  async load(screen: FramedScreen): Promise<void> {
    if (this.#asked.has(screen)) {
      return;
    }
    this.#asked.add(screen);
    try {
      const { default: component } = await CHUNKS[screen]();
      this.#keep(screen, { kind: "ready", component });
    } catch {
      this.#asked.delete(screen);
      this.#keep(screen, { kind: "failed" });
    }
  }

  /** Keeps `state` as what there is of `screen`. */
  #keep(screen: FramedScreen, state: ScreenState): void {
    this.#states = { ...this.#states, [screen]: state };
  }

  /** Prepares the screen a link of the page leads to, when `target` is in one. */
  prepare(target: EventTarget | null, origin: string): void {
    const link = target instanceof Element ? target.closest("a[href]") : null;
    if (!(link instanceof HTMLAnchorElement) || link.origin !== origin) {
      return;
    }
    const { screen } = addressOf(link.pathname, link.search);
    if (screen !== "not-found") {
      void this.load(screen);
    }
  }
}

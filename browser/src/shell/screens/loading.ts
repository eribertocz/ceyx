/**
 * The chunk of each screen (UXQ-6.3): loaded when the screen is first opened, and prepared when a
 * pointer or the focus reaches a link that leads to it. A chunk that could not be loaded is asked
 * for again the next time.
 */
import type { Component } from "svelte";

import { addressOf } from "../../router";
import type { FramedScreen } from "../frame/screens";
import type { ScreenProperties } from "./context";

/** A screen as its chunk gives it. */
export type ScreenComponent = Component<ScreenProperties>;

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

/** The screens whose chunk was asked for, each asked for once. */
export class ScreenChunks {
  readonly #asked = new Map<FramedScreen, Promise<ScreenComponent>>();

  /** The component of `screen`. */
  load(screen: FramedScreen): Promise<ScreenComponent> {
    const asked = this.#asked.get(screen);
    if (asked !== undefined) {
      return asked;
    }
    const loading = CHUNKS[screen]().then((chunk) => chunk.default);
    this.#asked.set(screen, loading);
    loading.catch(() => {
      this.#asked.delete(screen);
    });
    return loading;
  }

  /** Prepares the screen a link of the page leads to, when `target` is in one. */
  prepare(target: EventTarget | null, origin: string): void {
    const link = target instanceof Element ? target.closest("a[href]") : null;
    if (!(link instanceof HTMLAnchorElement) || link.origin !== origin) {
      return;
    }
    const { screen } = addressOf(link.pathname, link.search);
    if (screen !== "not-found") {
      void this.load(screen).catch(() => undefined);
    }
  }
}

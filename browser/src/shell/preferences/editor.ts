/**
 * The changes of the Preferences screen (NAV-14.4): a change applies at once to the screen and is
 * saved through the person's record (CON-19.8). Once the record the server holds has what the
 * screen shows, the screen is saved, until the next change. A write that fails undoes on screen
 * every change the server does not hold, and the card of the last change shows the failure; its
 * preferences are sent again with the next change, as they were before it.
 */
import type {
  Called,
  PersonChange,
  PersonDocument,
  PersonState,
  Preferences,
} from "../../server_client/calls/index";
import type { TextKey } from "../../texts";

/** The cards of the screen whose controls change a preference. */
export type PreferenceCard = "language" | "appearance";

/** The preferences the screen shows and changes (NAV-14.2). */
const SHOWN: readonly (keyof Preferences)[] = [
  "language",
  "formats",
  "theme",
  "high_contrast",
  "reduced_motion",
  "density",
];

/** A call that failed: a write of the record, or a call of the sessions. */
export type CallFailure = Exclude<Called<unknown>, { readonly kind: "document" }>;

/** The failure a card shows. */
export interface CardFailure {
  /** The card. */
  readonly card: PreferenceCard;
  /** The key of the text of its notice. */
  readonly message: TextKey;
}

/** What the screen shows of the preferences. */
export interface EditorView {
  /** The person's record, once read. */
  readonly person: PersonDocument | undefined;
  /** The preferences on screen. */
  readonly preferences: Preferences;
  /** Whether the server holds what the screen shows, after a change. */
  readonly saved: boolean;
  /** The failure of the last change, if it failed. */
  readonly failure: CardFailure | undefined;
}

/** What the editor tells the Shell and the screen. */
export interface EditorListener {
  /** The preferences on screen changed: the Shell applies them to the document. */
  applied(preferences: Preferences): void;
}

/** The key of the notice of `failure`: the title of its code, or what happened. */
export function failureMessage(failure: CallFailure): TextKey {
  if (failure.kind === "error" && failure.error.texts !== undefined) {
    return failure.error.texts.title;
  }
  return failure.kind === "unreachable" ? "connection.lost" : "common.error";
}

/** Whether `shown` and `held` agree on every preference the screen shows. */
function agree(shown: Preferences, held: Preferences): boolean {
  return SHOWN.every((name) => shown[name] === held[name]);
}

/** The preferences of the screen, kept on screen and saved through the person's record. */
export class PreferencesEditor {
  readonly #write: (change: PersonChange) => void;
  readonly #applied: EditorListener;
  readonly #watchers = new Set<(view: EditorView) => void>();
  #view: EditorView = { person: undefined, preferences: {}, saved: false, failure: undefined };
  #held: Preferences = {};
  #changed = false;
  #lastCard: PreferenceCard = "language";

  /** The editor that saves through `write` and tells `listener` what is applied. */
  constructor(write: (change: PersonChange) => void, listener: EditorListener) {
    this.#write = write;
    this.#applied = listener;
  }

  /** What the screen shows now. */
  get view(): EditorView {
    return this.#view;
  }

  /** Calls `watcher` with each new view; returns what stops it. */
  watch(watcher: (view: EditorView) => void): () => void {
    this.#watchers.add(watcher);
    return () => {
      this.#watchers.delete(watcher);
    };
  }

  /** The person chose `preferences` in `card`: shown at once and saved (NAV-14.4). */
  choose(card: PreferenceCard, preferences: Preferences): void {
    this.#changed = true;
    this.#lastCard = card;
    this.#show({ ...this.#view, preferences, saved: false, failure: undefined });
    this.#write({ preferences });
  }

  /** The record the server holds is `state`, after a read or a write. */
  held(state: PersonState): void {
    this.#held = state.person.preferences;
    const preferences = this.#changed ? this.#view.preferences : this.#held;
    const saved = this.#changed && agree(preferences, this.#held);
    this.#show({ person: state.person, preferences, saved, failure: this.#view.failure });
  }

  /** A write failed with `failure`: what the server does not hold is undone on screen. */
  failed(failure: CallFailure): void {
    this.#changed = false;
    const shown: CardFailure = { card: this.#lastCard, message: failureMessage(failure) };
    this.#show({ ...this.#view, preferences: this.#held, saved: false, failure: shown });
  }

  /** The notice of the failure is closed. */
  dismiss(): void {
    this.#show({ ...this.#view, failure: undefined });
  }

  /** Shows `view`, applying its preferences when they changed. */
  #show(view: EditorView): void {
    const previous = this.#view.preferences;
    this.#view = view;
    if (previous !== view.preferences) {
      this.#applied.applied(view.preferences);
    }
    for (const watcher of this.#watchers) {
      watcher(view);
    }
  }
}

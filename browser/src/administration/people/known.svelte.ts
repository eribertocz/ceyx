/**
 * The people whose names Administration knows (NAV-15.6, PRI-19), in the memory of its screens and
 * nowhere else: those of the pages of People read, by the area People or for the "who" of the area
 * Activity, which reads the pages of `GET /admin/people` one after the other, only until every
 * person it shows is found or no page is left. A person no page holds is a former member; before
 * every page was read, a person not found yet is only unknown.
 */
import type { PersonIdentity, ServerCalls } from "../../server_client/calls/index";
import { type AdminPerson, type NamedPerson, identityKey, personText } from "./person";

/** What is known of a person: their name, that they are no longer listed, or nothing yet. */
export type Knowledge =
  | { readonly kind: "named"; readonly name: string }
  | { readonly kind: "former" }
  | { readonly kind: "unknown" };

/** The people whose names are known. */
export class KnownPeople {
  #names: Readonly<Record<string, string>> = $state({});
  #everyone = $state(false);

  readonly #calls: ServerCalls;
  #after: string | undefined;
  #wanted: readonly PersonIdentity[] = [];
  /** Whether a page is being read for a person not found yet. */
  #isSearching = $state(false);

  /** The people read through `calls`. */
  constructor(calls: ServerCalls) {
    this.#calls = calls;
  }

  /** Keeps the names of `people`. */
  learn(people: readonly NamedPerson[]): void {
    this.#names = {
      ...this.#names,
      ...Object.fromEntries(people.map((person) => [identityKey(person.id), personText(person)])),
    };
  }

  /** Forgets the name of the person `id`, who was forgotten (CON-19.3). */
  forget(id: PersonIdentity): void {
    const key = identityKey(id);
    this.#names = Object.fromEntries(Object.entries(this.#names).filter(([each]) => each !== key));
  }

  /** What is known of the person `id`. */
  of(id: PersonIdentity): Knowledge {
    const name = this.#names[identityKey(id)];
    if (name !== undefined) {
      return { kind: "named", name };
    }
    return this.#everyone ? { kind: "former" } : { kind: "unknown" };
  }

  /** Whether the name of the person `id` may still come: a page is being read for it. */
  isAwaited(id: PersonIdentity): boolean {
    return this.#isSearching && this.of(id).kind === "unknown";
  }

  /** Starts the pages again: a person may have signed in since they were read. */
  restart(): void {
    this.#after = undefined;
    this.#everyone = false;
  }

  /**
   * Finds the people `ids`, reading the pages left one after the other until each is known or no
   * page is left. Asked again meanwhile, the search goes on for the people of both, whose rows are
   * still shown. A page that fails ends the search, which the next one takes up again.
   */
  async find(ids: readonly PersonIdentity[]): Promise<void> {
    this.#wanted = this.#isSearching ? [...this.#wanted, ...ids] : ids;
    if (this.#isSearching) {
      return;
    }
    this.#isSearching = true;
    while (this.#wanted.some((id) => this.of(id).kind === "unknown") && (await this.#readPage())) {
      // Each turn reads one page.
    }
    this.#isSearching = false;
  }

  /** Reads the next page and keeps its names; whether it was read. */
  async #readPage(): Promise<boolean> {
    const called = await this.#calls.administration().people("name", this.#after, "auto");
    if (called.kind !== "document") {
      return false;
    }
    const people: readonly AdminPerson[] = called.value.items;
    this.learn(people);
    this.#after = called.value.after;
    this.#everyone = this.#after === undefined;
    return true;
  }
}

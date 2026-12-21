/**
 * The reload offer (ADM-11.2, ADM-8.13): the application knows its own version, built in. When an
 * answer carries a `Ceyx-Version` other than its own, older or newer, it shows once the warning
 * `reload.offer` with the button `reload.action`, which reloads the page at the same address. The
 * offer is never shown again while the page is open, unless an answer carries a third version. The
 * application never reloads by itself, and goes on working with the version it has.
 */

/** The version of the application, the `version` of `package.json`, which the build sets. */
declare const __CEYX_VERSION__: string;

/** The version of this application, `MAJOR.MINOR.PATCH`, built in. */
export const APPLICATION_VERSION: string = __CEYX_VERSION__;

/** The reload offer of one page. */
export class ReloadOffer {
  /** Whether the offer is shown. */
  shown = $state(false);

  readonly #own: string;
  readonly #reload: () => void;
  readonly #offered = new Set<string>();

  /** The offer of an application of version `own`, whose button calls `reload`. */
  constructor(own: string, reload: () => void) {
    this.#own = own;
    this.#reload = reload;
  }

  /** Hears the version `version` an answer carried: another one, not offered yet, shows it. */
  heard(version: string): void {
    if (version === this.#own || this.#offered.has(version)) {
      return;
    }
    this.#offered.add(version);
    this.shown = true;
  }

  /** Closes the offer; it stays closed until a version not heard yet. */
  close(): void {
    this.shown = false;
  }

  /** Reloads the page at the same address. */
  reload(): void {
    this.#reload();
  }
}

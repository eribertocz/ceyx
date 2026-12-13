/**
 * What the server client takes from outside (ENG-4.2): the network, randomness and waiting.
 * The browser gives the real ones ([`browserPorts`]); a test gives its own, so that the same
 * answers, the same randomness and the same waits give the same requests.
 */

/** Sends a request: the `fetch` of the browser. */
export type Fetch = (url: string, init: RequestInit) => Promise<Response>;

/** The ports of the server client. */
export interface Ports {
  /** Sends a request. */
  readonly fetch: Fetch;
  /** A number in [0, 1), from the randomness of the browser (PRF-5.5). */
  readonly random: () => number;
  /** Ends after `milliseconds`, or as soon as `signal` aborts. */
  readonly wait: (milliseconds: number, signal?: AbortSignal) => Promise<void>;
}

/** The ports of the browser: its `fetch`, its randomness and its timers. */
export function browserPorts(): Ports {
  return {
    fetch: (url, init) => globalThis.fetch(url, init),
    random: () => Math.random(),
    wait: (milliseconds, signal) =>
      new Promise((resolve) => {
        const timer = setTimeout(resolve, milliseconds);
        signal?.addEventListener(
          "abort",
          () => {
            clearTimeout(timer);
            resolve();
          },
          { once: true },
        );
      }),
  };
}

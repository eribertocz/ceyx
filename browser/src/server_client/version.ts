/**
 * The version of the server that answers (ADM-11.2): every answer of `/api` and the entry document
 * carry `Ceyx-Version`, `MAJOR.MINOR.PATCH`, also when they fail. The server client tells it to
 * whoever listens, which only the reload offer does; nothing else depends on it.
 */
import type { Ports } from "./ports";

/** The header of the version of the server that answered (ADM-11.2). */
export const SERVER_VERSION_HEADER = "Ceyx-Version";

/** A version `MAJOR.MINOR.PATCH`, each part decimal digits without a leading zero. */
const VERSION_FORM = /^(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)$/u;

/** The version `response` carries, or `undefined` when it carries none of that form. */
export function serverVersionOf(response: Response): string | undefined {
  const header = response.headers.get(SERVER_VERSION_HEADER);
  return header !== null && VERSION_FORM.test(header) ? header : undefined;
}

/**
 * `ports` whose `fetch` tells `heard` the version each answer carries, whatever its status, before
 * the answer is read.
 */
export function versionHeardPorts(ports: Ports, heard: (version: string) => void): Ports {
  return {
    ...ports,
    fetch: async (url, init) => {
      const response = await ports.fetch(url, init);
      const version = serverVersionOf(response);
      if (version !== undefined) {
        heard(version);
      }
      return response;
    },
  };
}

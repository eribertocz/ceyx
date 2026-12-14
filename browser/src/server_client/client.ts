/**
 * The server client: the one way the browser application talks to the Ceyx server (8.6,
 * number 5), for requests and for the event stream.
 */
import { EventStream, type StreamListener } from "./events/stream";
import { API_BASE, type Cause } from "./headers";
import { type Ports, browserPorts } from "./ports";
import { type Outcome, RequestClient, type WriteMethod } from "./request";

/** The path of the event stream, under the API (CON-27.1, CON-33). */
const EVENTS_PATH = "/events";

/** The client of the API of the browser application, under `/api/v1`. */
export class ServerClient {
  readonly #ports: Ports;
  readonly #requests: RequestClient;

  /** A client that sends through `ports`, the browser's when none is given. */
  constructor(ports: Ports = browserPorts()) {
    this.#ports = ports;
    this.#requests = new RequestClient(ports, API_BASE);
  }

  /** Reads `path`, retried once by itself as PRF-5.2 says. */
  read(path: string, cause: Cause, signal?: AbortSignal): Promise<Outcome> {
    return this.#requests.read(path, cause, signal);
  }

  /** Sends the JSON `body` to `path` with `method`; never retried by itself (PRF-5.2). */
  write(
    method: WriteMethod,
    path: string,
    body: Uint8Array<ArrayBuffer>,
    cause: Cause,
    signal?: AbortSignal,
  ): Promise<Outcome> {
    return this.#requests.write(method, path, body, cause, signal);
  }

  /** The event stream, whose messages go to `listener`; it opens on its `start`. */
  events(listener: StreamListener): EventStream {
    return new EventStream(this.#ports, API_BASE + EVENTS_PATH, listener);
  }
}

/**
 * The test implementation of the ports of the server client (CIN-3.6): the preview of a pull
 * request runs the application on it, with no Ceyx server, no network and no secret. Each read of
 * 0.2.0 is answered with its invented document ([`data`](./data.ts)); any other request fails as
 * the network would, so nothing leaves the page. Its randomness is one fixed value and its waits
 * end at once, so the same requests give the same answers (ENG-4.1, ENG-4.2).
 */
import { CAPABILITIES_PATH } from "../calls/capabilities";
import { INSTALLATION_PATH } from "../calls/installation";
import { ME_PATH } from "../calls/person";
import { SESSIONS_PATH } from "../calls/sessions";
import { OK } from "../calls/statuses";
import { API_BASE } from "../headers";
import type { Ports } from "../ports";
import { CAPABILITIES, INSTALLATION, PERSON, SESSIONS } from "./data";

/** The media type of every answer of the invented data. */
const JSON_MEDIA_TYPE = "application/json";

/** The method of every read the invented data answers. */
const READ_METHOD = "GET";

/** The one value of the randomness of the test implementation, in [0, 1). */
const FIXED_RANDOM = 0.5;

/** The body of the answer to each address read, as text. */
const ANSWERS: ReadonlyMap<string, string> = new Map([
  [INSTALLATION_PATH, JSON.stringify(INSTALLATION)],
  [API_BASE + ME_PATH, JSON.stringify(PERSON)],
  [API_BASE + CAPABILITIES_PATH, JSON.stringify(CAPABILITIES)],
  [API_BASE + SESSIONS_PATH, JSON.stringify(SESSIONS)],
]);

/** The ports of the preview: the invented data, a fixed randomness and waits that end at once. */
export function testServerPorts(): Ports {
  return {
    fetch: (url, init) => answerOf(url, init.method ?? READ_METHOD),
    random: () => FIXED_RANDOM,
    wait: () => Promise.resolve(),
  };
}

/** The answer to `method` on `url`, or a failure of the network outside the invented data. */
function answerOf(url: string, method: string): Promise<Response> {
  const body = method === READ_METHOD ? ANSWERS.get(url) : undefined;
  if (body === undefined) {
    return Promise.reject(new TypeError(`${method} ${url}`));
  }
  return Promise.resolve(
    new Response(body, { status: OK, headers: { "Content-Type": JSON_MEDIA_TYPE } }),
  );
}

/**
 * The test implementation of the ports of the server client (CIN-3.6): the preview of a pull
 * request runs the application on it, with no Ceyx server, no network and no secret. Each read of
 * 0.2.0 is answered with its invented document ([`data`](./data.ts)), and each call of 0.3.0 from
 * the invented library ([`library`](./library.ts)); any other request fails as the network would,
 * so nothing leaves the page. Its randomness and its clock are each one fixed value and its waits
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
import { answerOf030, testRequestOf } from "./library";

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

/** The one instant of the clock of the test implementation: 2026-12-18 at 10:00 UTC. */
const FIXED_NOW = Date.UTC(2026, 11, 18, 10);

/**
 * The ports of the preview: the invented data, a fixed randomness, waits that end at once and a
 * clock that always gives the same instant.
 */
export function testServerPorts(): Ports {
  return {
    fetch: (url, init) => answerOf(url, init.method ?? READ_METHOD, bodyOf(init.body)),
    random: () => FIXED_RANDOM,
    wait: () => Promise.resolve(),
    now: () => FIXED_NOW,
  };
}

/** The members of the JSON object `body` sent, or none for another body. */
function bodyOf(body: RequestInit["body"]): Readonly<Record<string, unknown>> {
  if (!(body instanceof Uint8Array)) {
    return {};
  }
  try {
    const value: unknown = JSON.parse(new TextDecoder().decode(body));
    return typeof value === "object" && value !== null && !Array.isArray(value)
      ? Object.fromEntries(Object.entries(value))
      : {};
  } catch {
    return {};
  }
}

/**
 * The answer to `method` on `url` with `body`, or a failure of the network outside the invented
 * data.
 */
function answerOf(
  url: string,
  method: string,
  body: Readonly<Record<string, unknown>>,
): Promise<Response> {
  const read = method === READ_METHOD ? ANSWERS.get(url) : undefined;
  if (read !== undefined) {
    return Promise.resolve(
      new Response(read, { status: OK, headers: { "Content-Type": JSON_MEDIA_TYPE } }),
    );
  }
  const request = testRequestOf(url, method, body);
  const answer = request === undefined ? undefined : answerOf030(request);
  return answer === undefined
    ? Promise.reject(new TypeError(`${method} ${url}`))
    : Promise.resolve(answer);
}

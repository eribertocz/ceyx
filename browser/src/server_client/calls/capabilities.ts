/**
 * The capabilities (CON-12): `GET /capabilities`, answered by `ceyx.capabilities` with its
 * identity as a strong `ETag`; asked again when the event `capabilities_changed` arrives
 * (CON-12.3), with that identity in `If-None-Match`, so that an unchanged document answers 304
 * with no body (CON-29.6).
 */
import type { TypedContract } from "../../contracts/index";
import type { Cause } from "../headers";
import type { Ports } from "../ports";
import { readAnswer, type Called, type Expected } from "./answer";
import { readWithHeaders } from "./read_with_headers";
import { NOT_MODIFIED, OK } from "./statuses";

/** The path of the capabilities, under the API (CON-27.1). */
export const CAPABILITIES_PATH = "/capabilities";

/** The greatest size of a `ceyx.capabilities`, in bytes: 1 MiB (CON-12.9). */
export const CAPABILITIES_BYTES = 1_048_576;

/** The event after which the capabilities are asked again (CON-12.3, CON-14.9). */
const CHANGED_EVENT = "capabilities_changed";

/** The header of the identity of an answer (CON-29.6). */
const ETAG_HEADER = "ETag";

/** The header of a conditional read (CON-29.6). */
const IF_NONE_MATCH_HEADER = "If-None-Match";

/** The mark of a weak `ETag`, which is not an identity (RFC 9110). */
const WEAK_MARK = "W/";

/** A `ceyx.capabilities` read from an answer. */
export type CapabilitiesDocument = Extract<
  TypedContract,
  { contract: "ceyx.capabilities" }
>["value"];

/** A `ceyx.event` read from the event stream. */
export type EventDocument = Extract<TypedContract, { contract: "ceyx.event" }>["value"];

/** What `GET /capabilities` answers. */
const CAPABILITIES: Expected<CapabilitiesDocument> = {
  contract: "ceyx.capabilities",
  bytes: CAPABILITIES_BYTES,
  pick: (typed) => (typed.contract === "ceyx.capabilities" ? typed.value : undefined),
};

/** The capabilities held, with the identity they were answered with. */
interface Held {
  readonly value: CapabilitiesDocument;
  readonly identity: string | undefined;
}

/** The capabilities of the identity that asks, read and revalidated by identity. */
export class Capabilities {
  readonly #ports: Ports;
  readonly #url: string;
  #held: Held | undefined;

  /** The capabilities of the API under `base`, asked through `ports`. */
  constructor(ports: Ports, base: string) {
    this.#ports = ports;
    this.#url = base + CAPABILITIES_PATH;
  }

  /** The capabilities held, if they were read. */
  get current(): CapabilitiesDocument | undefined {
    return this.#held?.value;
  }

  /**
   * Asks for the capabilities, caused by `cause`: with the identity held in `If-None-Match`, so
   * that a 304 gives back the capabilities held.
   */
  async ask(cause: Cause, signal?: AbortSignal): Promise<Called<CapabilitiesDocument>> {
    const held = this.#held;
    const more: Record<string, string> =
      held?.identity === undefined ? {} : { [IF_NONE_MATCH_HEADER]: held.identity };
    const outcome = await readWithHeaders(this.#ports, this.#url, more, cause, signal);
    if (outcome.kind !== "answer") {
      return outcome;
    }
    const { response } = outcome;
    if (response.status === NOT_MODIFIED && held?.identity !== undefined) {
      return { kind: "document", value: held.value };
    }
    const read = response.status === OK ? await readAnswer(response, CAPABILITIES) : undefined;
    if (read === undefined) {
      return { kind: "unreadable", status: response.status };
    }
    this.#held = { value: read.value, identity: strongIdentity(response.headers.get(ETAG_HEADER)) };
    return { kind: "document", value: read.value };
  }

  /**
   * Hears `event` of the stream: `capabilities_changed` asks again, as `auto` (CON-29.1); any
   * other event asks nothing.
   */
  heard(event: EventDocument): Promise<Called<CapabilitiesDocument>> | undefined {
    return event.event === CHANGED_EVENT ? this.ask("auto") : undefined;
  }
}

/** The strong `ETag` `header`, or `undefined` when it is absent or weak. */
function strongIdentity(header: string | null): string | undefined {
  return header === null || header.startsWith(WEAK_MARK) ? undefined : header;
}

/**
 * The person's own record (CON-19): `GET /me` and `PATCH /me`, each answered by `ceyx.person`.
 * A change names the state it was made on (`on`, CON-19.9): the identity (CON-1.5) of the record
 * read.
 */
import {
  type Identifier,
  type ObjectNode,
  type Property,
  type TypedContract,
  canonicalBytes,
  documentIdentity,
  writeContract,
} from "../../contracts/index";
import type { Cause } from "../headers";
import type { Outcome, RequestClient } from "../request";
import { type Called, type Expected, readAnswer } from "./answer";
import { OK } from "./statuses";

/** The path of the person's own record, under the API (CON-27.1). */
export const ME_PATH = "/me";

/** The greatest size of a `ceyx.person`, in bytes: 256 KiB (CON-19.10). */
export const PERSON_BYTES = 262_144;

/** The member of a change that names the state it was made on (CON-26.6, CON-19.9). */
const ON_MEMBER = "on";

/** The members of `ceyx.person` a change may carry (CON-27.1). */
const CHANGED_MEMBERS: readonly string[] = ["preferences", "favorites", "pinned"];

/** A `ceyx.person` read from an answer. */
export type PersonDocument = Extract<TypedContract, { contract: "ceyx.person" }>["value"];

/** The preferences of a person (CON-19.6). */
export type Preferences = PersonDocument["preferences"];

/** The person's record as read, with the identity a change names as `on`. */
export interface PersonState {
  /** The record. */
  readonly person: PersonDocument;
  /** Its identity (CON-1.5). */
  readonly identity: string;
}

/**
 * A change of the person's own record: the preferences changed, each with its whole new value,
 * and the new list of favorites or of pinned items (CON-19.2, CON-27.1).
 */
export interface PersonChange {
  /** The preferences changed. */
  readonly preferences?: Preferences;
  /** The favorites, in the person's order. */
  readonly favorites?: readonly Identifier[];
  /** The pinned items. */
  readonly pinned?: readonly Identifier[];
}

/** What `GET /me` and `PATCH /me` answer. */
const PERSON: Expected<PersonDocument> = {
  contract: "ceyx.person",
  bytes: PERSON_BYTES,
  pick: (typed) => (typed.contract === "ceyx.person" ? typed.value : undefined),
};

/** Reads the person's own record: `GET /me`, caused by `cause`. */
export async function readMe(
  requests: RequestClient,
  cause: Cause,
  signal?: AbortSignal,
): Promise<Called<PersonState>> {
  return stateOf(await requests.read(ME_PATH, cause, signal));
}

/** Sends `change`, made on `state`: one `PATCH /me`, caused by `cause`. */
export async function writeMe(
  requests: RequestClient,
  state: PersonState,
  change: PersonChange,
  cause: Cause,
): Promise<Called<PersonState>> {
  const body = new Uint8Array(canonicalBytes(changeBody(state, change)));
  return stateOf(await requests.write("PATCH", ME_PATH, body, cause));
}

/** The body of `change` made on `state`: `on` and the members changed. */
export function changeBody(state: PersonState, change: PersonChange): ObjectNode {
  const written = writeContract({
    contract: "ceyx.person",
    value: {
      ...state.person,
      preferences: change.preferences ?? {},
      ...(change.favorites === undefined ? {} : { favorites: change.favorites }),
      ...(change.pinned === undefined ? {} : { pinned: change.pinned }),
    },
  });
  const members = written.kind === "object" ? written.properties : [];
  const changed = members.filter(
    (member) =>
      CHANGED_MEMBERS.includes(member.name) &&
      (member.name !== "preferences" || change.preferences !== undefined),
  );
  const on: Property = { name: ON_MEMBER, node: { kind: "text", value: state.identity } };
  return { kind: "object", properties: [on, ...changed] };
}

/** The person's state answered in `outcome`, with its identity. */
async function stateOf(outcome: Outcome): Promise<Called<PersonState>> {
  if (outcome.kind !== "answer") {
    return outcome;
  }
  const { response } = outcome;
  const read = response.status === OK ? await readAnswer(response, PERSON) : undefined;
  const identity = read === undefined ? undefined : await identityOf(read.document.tree);
  if (read === undefined || identity === undefined) {
    return { kind: "unreadable", status: response.status };
  }
  return { kind: "document", value: { person: read.value, identity } };
}

/** The identity of the document `tree` (CON-1.5): the SHA-256 of its canonical form. */
async function identityOf(tree: ObjectNode): Promise<string | undefined> {
  const canonical = new Uint8Array(canonicalBytes(tree));
  const hash = new Uint8Array(await globalThis.crypto.subtle.digest("SHA-256", canonical));
  return documentIdentity(canonical, () => hash);
}

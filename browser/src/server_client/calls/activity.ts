/**
 * The activity log as the browser reads it (CON-15.15, CON-67.9): `GET /activity`, a page of
 * `ceyx.activity_record`, newest first. Without `person` it lists the person's own records, which
 * needs `own_activity`; naming someone else needs `activity` (CON-15.5).
 */
import type { Identifier, TypedContract } from "../../contracts/index";
import type { Cause } from "../headers";
import type { RequestClient } from "../request";
import type { Called } from "./answer";
import { queryOf } from "./body";
import type { PersonIdentity } from "./library_acts";
import { type Page, type PageItems, pageOf } from "./page";

/** The path of the activity log, under the API (CON-27.1). */
export const ACTIVITY_PATH = "/activity";

/** A `ceyx.activity_record` read from an answer. */
export type ActivityRecordDocument = Extract<
  TypedContract,
  { contract: "ceyx.activity_record" }
>["value"];

/** An act of the log (CON-15.8). */
export type ActivityAct = ActivityRecordDocument["act"];

/** An outcome a record is delivered with (CON-15.7). */
export type DeliveredOutcome = Exclude<ActivityRecordDocument["outcome"], "attempted">;

/** A kind of object a record acts on (CON-15.4). */
export type ActedOnKind = NonNullable<ActivityRecordDocument["object"]>["kind"];

/** The object of the records asked: its kind and its `id`. */
export interface ActivityObject {
  /** The kind of the object. */
  readonly kind: ActedOnKind;
  /** Its `id`. */
  readonly id: Identifier;
}

/** The parameters of `GET /activity` (CON-15.15). */
export interface ActivityQuery {
  /** The person whose records are read; the person's own when absent. */
  readonly person?: PersonIdentity;
  /** Only the records on this object. */
  readonly object?: ActivityObject;
  /** Only the records of this act. */
  readonly act?: ActivityAct;
  /** Only the records of this outcome. */
  readonly outcome?: DeliveredOutcome;
  /** From this instant, included: an instant of RFC 3339 in UTC. */
  readonly from?: string;
  /** To this instant, excluded: an instant of RFC 3339 in UTC. */
  readonly to?: string;
  /** The cursor of the page. */
  readonly after?: string;
  /** How many at most, 1 to 200; 50 when absent. */
  readonly limit?: number;
}

/** The items of a page of the log. */
const RECORD_ITEMS: PageItems<ActivityRecordDocument> = {
  contract: "ceyx.activity_record",
  pick: (typed) => (typed.contract === "ceyx.activity_record" ? typed.value : undefined),
};

/** The query of `query` (CON-15.15): a person as `<issuer> <subject>`, an object as `<kind>:<id>`. */
function activityQueryOf(query: ActivityQuery): string {
  const { person, object } = query;
  return queryOf([
    ["person", person === undefined ? undefined : `${person.issuer} ${person.subject}`],
    ["object", object === undefined ? undefined : `${object.kind}:${object.id.text}`],
    ["act", query.act],
    ["outcome", query.outcome],
    ["from", query.from],
    ["to", query.to],
    ["after", query.after],
    ["limit", query.limit],
  ]);
}

/** Reads a page of the log with `query`, caused by `cause` (CON-15.15). */
export async function readActivity(
  requests: RequestClient,
  query: ActivityQuery,
  cause: Cause,
  signal?: AbortSignal,
): Promise<Called<Page<ActivityRecordDocument>>> {
  const outcome = await requests.read(ACTIVITY_PATH + activityQueryOf(query), cause, signal);
  return pageOf(outcome, RECORD_ITEMS);
}

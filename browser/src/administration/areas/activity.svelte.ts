/**
 * One's own activity (NAV-15.7, CON-67.9): the list and the filters of NAV-15.6 without "who", the
 * filter by person, verify and download: `GET /activity` with `person`, the person of the session,
 * so that an administrator sees there only what they did (NAV-21.13); newest first, in pages, filtered by the range, the act and the outcome. Each change of a filter reads
 * the first page again.
 */
import type {
  ActivityAct,
  ActivityRecordDocument,
  DeliveredOutcome,
  PersonIdentity,
  ServerCalls,
} from "../../server_client/calls/index";
import { PAGE_SIZE, PagedList } from "../folders/paged.svelte";
import { type ActivityRange, RANGES, rangeOf } from "./range";

/** The acts the Select `activity.act` offers, in this order: those 0.3.0 records. */
export const OFFERED_ACTS: readonly ActivityAct[] = [
  "sign_in",
  "sign_out",
  "sessions_ended",
  "forget_person",
  "create_folder",
  "rename_folder",
  "move_folder",
  "delete_folder",
  "recover_folder",
  "set_grants",
  "reassign_personal_folder",
  "import",
  "rename",
  "set_tags",
  "move",
  "delete",
  "recover",
  "endorse",
  "remove_endorsement",
  "refusals_summed",
  "chain_opened",
  "chain_closed",
  "day_closed",
  "records_removed",
];

/** The outcomes the Segmented control `activity.outcome` offers, after `all`. */
export const OFFERED_OUTCOMES: readonly DeliveredOutcome[] = ["done", "refused", "failed"];

/** The filters of the list. */
export interface ActivityFilters {
  /** The range. */
  readonly range: ActivityRange;
  /** The act, or every act. */
  readonly act: ActivityAct | "all";
  /** The outcome, or every outcome. */
  readonly outcome: DeliveredOutcome | "all";
}

/** The filters when the screen opens: today, every act, every outcome. */
export const FIRST_FILTERS: ActivityFilters = { range: "today", act: "all", outcome: "all" };

/** Whose records are listed, and when. */
export interface OwnReading {
  /** The person of the session. */
  readonly person: PersonIdentity;
  /** The instant now. */
  readonly now: () => number;
  /** The time zone of the device. */
  readonly timeZone: string;
}

/** The list of the person's own records with `filters`, as `reading` says. */
export function ownActivity(
  calls: ServerCalls,
  filters: ActivityFilters,
  reading: OwnReading,
): PagedList<ActivityRecordDocument> {
  return new PagedList((after) =>
    calls.activity(
      {
        person: reading.person,
        ...rangeOf(filters.range, reading.now(), reading.timeZone),
        ...(filters.act === "all" ? {} : { act: filters.act }),
        ...(filters.outcome === "all" ? {} : { outcome: filters.outcome }),
        limit: PAGE_SIZE,
        ...(after === undefined ? {} : { after }),
      },
      "act",
    ),
  );
}

/** The range `value` names, or `current` when it names none. */
export function chosenRange(value: string, current: ActivityRange): ActivityRange {
  return RANGES.find((range) => range === value) ?? current;
}

/** The act `value` names, or every act when it names none. */
export function chosenAct(value: string): ActivityFilters["act"] {
  return OFFERED_ACTS.find((act) => act === value) ?? "all";
}

/** The outcome `value` names, or every outcome when it names none. */
export function chosenOutcome(value: string): ActivityFilters["outcome"] {
  return OFFERED_OUTCOMES.find((outcome) => outcome === value) ?? "all";
}

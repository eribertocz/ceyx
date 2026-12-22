/**
 * The activity log in Administration (NAV-15.6, ADM-3.11): `GET /activity` with the rights of
 * `activity`, everyone's records or those of one person, newest first, in pages, filtered by the
 * range, the act and the outcome; and "who" acted: the name of the person, the command of the
 * operator, or the server.
 */
import type { Shown } from "../../base_components";
import type {
  ActivityRecordDocument,
  PersonIdentity,
  ServerCalls,
} from "../../server_client/calls/index";
import type { ActivityFilters } from "../areas/activity.svelte";
import { rangeOf } from "../areas/range";
import { PAGE_SIZE, PagedList } from "../folders/paged.svelte";
import type { KnownPeople } from "../people/known.svelte";

/** What the list is read with. */
export interface LogReading {
  /** The filters. */
  readonly filters: ActivityFilters;
  /** The person whose records are read; everyone when none. */
  readonly person: PersonIdentity | undefined;
  /** The clock of the server client. */
  readonly now: () => number;
  /** The time zone of the device. */
  readonly timeZone: string;
}

/** The people who acted in `records`. */
export function actorsOf(records: readonly ActivityRecordDocument[]): readonly PersonIdentity[] {
  return records.flatMap((record) => record.actor.person ?? []);
}

/** The list `reading` asks, read through `calls`, whose people `known` finds after each page. */
export function activityLog(
  calls: ServerCalls,
  reading: LogReading,
  known: KnownPeople,
): PagedList<ActivityRecordDocument> {
  const { filters, person } = reading;
  return new PagedList(async (after) => {
    const called = await calls.activity(
      {
        ...rangeOf(filters.range, reading.now(), reading.timeZone),
        ...(person === undefined ? {} : { person }),
        ...(filters.act === "all" ? {} : { act: filters.act }),
        ...(filters.outcome === "all" ? {} : { outcome: filters.outcome }),
        limit: PAGE_SIZE,
        ...(after === undefined ? {} : { after }),
      },
      "act",
    );
    if (called.kind === "document") {
      void known.find(actorsOf(called.value.items));
    }
    return called;
  });
}

/** Who did `record`: nothing while the name of the person is not known yet. */
export function whoOf(record: ActivityRecordDocument, known: KnownPeople): Shown | undefined {
  const { person, command } = record.actor;
  if (command !== undefined) {
    return { key: "activity.actor.operator", arguments: { command } };
  }
  if (person === undefined) {
    return "activity.actor.system";
  }
  const knowledge = known.of(person);
  switch (knowledge.kind) {
    case "named":
      return { content: knowledge.name };
    case "former":
      return "activity.former_member";
    case "unknown":
      return undefined;
  }
}

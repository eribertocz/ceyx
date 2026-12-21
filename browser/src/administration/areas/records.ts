/**
 * How a record of the activity log is written (NAV-15.6, NAV-15.7): the act
 * `activity.act.<act>`, the object `activity.object.<kind>` with its `id` and no read per row
 * (PRI-19), the outcome `activity.outcome.<outcome>`, the door `activity.door.<door>`, and the
 * moment as NAV-14.5 writes it.
 */
import type { Text } from "../../base_components";
import type { ActivityAct, ActivityRecordDocument } from "../../server_client/calls/index";
import type { TextKey } from "../../texts";

/** The text of the act `act`. */
export function actText(act: ActivityAct): TextKey {
  const key: `activity.act.${ActivityAct}` = `activity.act.${act}`;
  return key;
}

/** The text of what `record` acted on, if it names one. */
export function objectText(record: ActivityRecordDocument): Text | undefined {
  const object = record.object;
  if (object === undefined) {
    return undefined;
  }
  if (object.kind === "person") {
    return "activity.object.person";
  }
  const key: `activity.object.${typeof object.kind}` = `activity.object.${object.kind}`;
  return { key, arguments: { id: object.id ?? "" } };
}

/** The text of the outcome of `record`. */
export function outcomeText(record: ActivityRecordDocument): TextKey {
  return record.outcome === "attempted"
    ? "activity.outcome.not_done"
    : `activity.outcome.${record.outcome}`;
}

/** The text of the door `record` came through. */
export function doorText(record: ActivityRecordDocument): TextKey {
  return `activity.door.${record.door}`;
}

/**
 * How a record of the activity log is written (NAV-15.6, NAV-15.7): the act
 * `activity.act.<act>`, the object `activity.object.<kind>` with its `id` and no read per row
 * (PRI-19), the outcome `activity.outcome.<outcome>`, the door `activity.door.<door>`, and the
 * moment as NAV-14.5 writes it.
 */
import type { Text } from "../../base_components";
import type { IconName } from "../../icons";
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

/** The icon of each act, that of its meaning (DSG-10.7); any other act has that of Activity. */
const ACT_ICONS: Readonly<Partial<Record<ActivityAct, IconName>>> = {
  sign_in: "log-in",
  sign_out: "log-out",
  sessions_ended: "monitor",
  forget_person: "user-x",
  create_folder: "folder-plus",
  rename_folder: "pencil",
  move_folder: "folder-input",
  delete_folder: "trash",
  recover_folder: "undo-2",
  set_grants: "users",
  reassign_personal_folder: "folder-output",
  import: "file-up",
  rename: "pencil",
  set_tags: "tag",
  move: "folder-input",
  delete: "trash",
  recover: "undo-2",
  endorse: "badge-check",
  remove_endorsement: "badge-check",
  chain_opened: "shield-check",
  chain_closed: "shield-check",
  day_closed: "shield-check",
};

/** The icon of the act `act`, for decoration: its text says it. */
export function actIcon(act: ActivityAct): IconName {
  return ACT_ICONS[act] ?? "activity";
}

/** How the outcome of a record is drawn: its icon and the tone of its chip (DSG-12.5). */
export interface OutcomeLook {
  /** Its icon. */
  readonly icon: IconName;
  /** Its tone. */
  readonly tone: "positive" | "warning" | "negative";
}

/** The look of each outcome. */
const OUTCOME_LOOKS: Readonly<Record<ActivityRecordDocument["outcome"], OutcomeLook>> = {
  done: { icon: "check", tone: "positive" },
  refused: { icon: "lock", tone: "warning" },
  failed: { icon: "x", tone: "negative" },
  attempted: { icon: "clock", tone: "warning" },
  not_done: { icon: "clock", tone: "warning" },
};

/** How the outcome of `record` is drawn. */
export function outcomeLook(record: ActivityRecordDocument): OutcomeLook {
  return OUTCOME_LOOKS[record.outcome];
}

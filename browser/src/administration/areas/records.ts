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

/** The text of each act. */
const ACT_TEXTS: Readonly<Record<ActivityAct, TextKey>> = {
  sign_in: "activity.act.sign_in",
  sign_out: "activity.act.sign_out",
  sessions_ended: "activity.act.sessions_ended",
  forget_person: "activity.act.forget_person",
  export_asked: "activity.act.export_asked",
  receipt_failed: "activity.act.receipt_failed",
  download_definition: "activity.act.download_definition",
  create_folder: "activity.act.create_folder",
  rename_folder: "activity.act.rename_folder",
  move_folder: "activity.act.move_folder",
  delete_folder: "activity.act.delete_folder",
  recover_folder: "activity.act.recover_folder",
  set_grants: "activity.act.set_grants",
  reassign_personal_folder: "activity.act.reassign_personal_folder",
  resource_changed: "activity.act.resource_changed",
  refusals_summed: "activity.act.refusals_summed",
  create_dashboard: "activity.act.create_dashboard",
  import: "activity.act.import",
  save_library_panel: "activity.act.save_library_panel",
  delete_library_panel: "activity.act.delete_library_panel",
  rename: "activity.act.rename",
  set_tags: "activity.act.set_tags",
  move: "activity.act.move",
  publish: "activity.act.publish",
  restore: "activity.act.restore",
  delete: "activity.act.delete",
  recover: "activity.act.recover",
  endorse: "activity.act.endorse",
  remove_endorsement: "activity.act.remove_endorsement",
  restore_point_named: "activity.act.restore_point_named",
  restore_point_returned: "activity.act.restore_point_returned",
  create_link: "activity.act.create_link",
  change_link: "activity.act.change_link",
  renew_link: "activity.act.renew_link",
  revoke_link: "activity.act.revoke_link",
  move_link_version: "activity.act.move_link_version",
  module_changed: "activity.act.module_changed",
  chain_opened: "activity.act.chain_opened",
  chain_closed: "activity.act.chain_closed",
  day_closed: "activity.act.day_closed",
  records_removed: "activity.act.records_removed",
};

/** The kind of what a record acted on. */
type ObjectKind = NonNullable<ActivityRecordDocument["object"]>["kind"];

/** The text of each kind of object a record acts on. */
const OBJECT_TEXTS: Readonly<Record<ObjectKind, TextKey>> = {
  dashboard: "activity.object.dashboard",
  pattern: "activity.object.pattern",
  library_panel: "activity.object.library_panel",
  folder: "activity.object.folder",
  public_link: "activity.object.public_link",
  person: "activity.object.person",
  session: "activity.object.session",
  resource: "activity.object.resource",
  module: "activity.object.module",
  log: "activity.object.log",
};

/** The text of each outcome a record has. */
const OUTCOME_TEXTS: Readonly<Record<ActivityRecordDocument["outcome"], TextKey>> = {
  attempted: "activity.outcome.not_done",
  done: "activity.outcome.done",
  not_done: "activity.outcome.not_done",
  refused: "activity.outcome.refused",
  failed: "activity.outcome.failed",
};

/** The text of each door a record comes through. */
const DOOR_TEXTS: Readonly<Record<ActivityRecordDocument["door"], TextKey>> = {
  browser: "activity.door.browser",
  command: "activity.door.command",
  server: "activity.door.server",
  program: "activity.door.program",
  mcp: "activity.door.mcp",
};

/** The text of the act `act`. */
export function actText(act: ActivityAct): TextKey {
  return ACT_TEXTS[act];
}

/** The text of what `record` acted on, if it names one. */
export function objectText(record: ActivityRecordDocument): Text | undefined {
  const object = record.object;
  if (object === undefined) {
    return undefined;
  }
  const key = OBJECT_TEXTS[object.kind];
  return object.kind === "person" ? key : { key, arguments: { id: object.id ?? "" } };
}

/** The text of the outcome of `record`. */
export function outcomeText(record: ActivityRecordDocument): TextKey {
  return OUTCOME_TEXTS[record.outcome];
}

/** The text of the door `record` came through. */
export function doorText(record: ActivityRecordDocument): TextKey {
  return DOOR_TEXTS[record.door];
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

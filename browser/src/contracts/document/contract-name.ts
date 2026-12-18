/**
 * The closed list of the contracts Ceyx owns (CON-1.21).
 */

/** Every contract Ceyx owns, in the order of the table "Contracts Ceyx owns" (CON-1.21). */
export const ALL_CONTRACT_NAMES = [
  "ceyx.dashboard",
  "ceyx.panel",
  "ceyx.intent",
  "ceyx.edit",
  "ceyx.check_report",
  "ceyx.change_summary",
  "ceyx.view_state",
  "ceyx.opening",
  "ceyx.panel_request",
  "ceyx.panel_result",
  "ceyx.export_request",
  "ceyx.capabilities",
  "ceyx.error",
  "ceyx.event",
  "ceyx.installation",
  "ceyx.sign_out",
  "ceyx.activity_record",
  "ceyx.entry",
  "ceyx.folder",
  "ceyx.public_link",
  "ceyx.person",
  "ceyx.sessions",
  "ceyx.person_change",
  "ceyx.step",
  "ceyx.feed_records",
  "ceyx.server_registration",
  "ceyx.activity_group",
  "ceyx.resources",
  "ceyx.layout",
  "ceyx.ui_manifest",
  "ceyx.ui_message",
  "ceyx.design_tokens",
  "ceyx.search_entry",
  "ceyx.reference",
] as const;

/** A contract Ceyx owns: one name of the table "Contracts Ceyx owns" (CON-1.21). */
export type ContractName = (typeof ALL_CONTRACT_NAMES)[number];

/** The contract whose name is exactly `text`: no case folding, no trimming. */
export function contractNameFrom(text: string): ContractName | undefined {
  return ALL_CONTRACT_NAMES.find((name) => name === text);
}

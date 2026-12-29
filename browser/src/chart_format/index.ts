/**
 * Chart format (8.6, number 6): what every type of panel is given, whatever draws it: figures
 * whose receipt was verified (PRI-4), the state of the panel (DSH-6.11) and the rules of a status
 * (CON-3.9). What only one type has is in the folder of that type (UXQ-3.5).
 */
export type {
  Answered,
  AppliedFilter,
  NotCurrentReason,
  PanelActs,
  PanelFailure,
  PanelState,
} from "./panel_state";
export { boundsOf, ruleFor, type FormatRule, type RuleSubject, type Status } from "./rules";
export { VerifiedFigure, verifiedFigure } from "./verified";

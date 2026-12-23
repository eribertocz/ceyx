/**
 * The live region of a screen (NAV-6.9): the focus and the announcement after a navigation
 * (NAV-6.2), errors announced once, in place (ERR-5.6), the one notice of a lost connection,
 * with the requests tried again when it returns (ERR-5.4), and what an act said or showed, with
 * its one action (NAV-19.8, NAV-20.3).
 */
export { Announcer } from "./announcer.svelte";
export {
  CONNECTION_NOTICE,
  connectionChanged,
  type ConnectionChange,
  type ConnectionEvent,
  type ConnectionStatus,
} from "./connection";
export { focusHeadingOf } from "./focus";
export { default as LiveRegion } from "./LiveRegion.svelte";
export {
  EMPTY_REGION,
  dismissNotice,
  say,
  sayError,
  showAct,
  showNotice,
  type NoticeAction,
  type NoticeTone,
  type RegionContent,
  type ShownNotice,
  type Spoken,
  type Words,
} from "./region";
export { watchConnection, type ConnectionSource } from "./watch";

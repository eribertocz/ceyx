/**
 * Shell (8.6, number 21): navigation, home, search, language, themes; a reserved side
 * panel for a later assistant. In 0.2.0: the root that composes the screens (NAV-1.1), the frame
 * with its bars (NAV-2.1, NAV-2.3), the person's menu with Help and "Keyboard shortcuts"
 * (NAV-1.5), the skip link, headings and landmarks (NAV-6.1, NAV-6.6), the logo (ADM-10.3), the
 * development-mode mark (ADM-8.8) and the notice of an HTTP/1.1 connection (ADM-8.11).
 */
export { default as Root } from "./Root.svelte";
export {
  BAR_ITEMS,
  barPlaceOf,
  otherBarWidth,
  type BarItem,
  type BarPlace,
  type BarWidth,
} from "./frame/bars";
export { brandOf, type BrandMark, type BrandValues } from "./frame/brand";
export {
  connectionOf,
  navigationProtocol,
  type Connection,
  type TimelineEntry,
} from "./frame/connection";
export {
  personMenuOf,
  type PersonAct,
  type PersonActItem,
  type PersonLink,
  type PersonMenuItem,
} from "./frame/menu";
export { FRAMED_SCREENS, screenOf, type FramedScreen, type PathScreen } from "./frame/screens";
export { browserEnvironment, startShell, type ShellEnvironment, type StopShell } from "./start";
export * from "./home";
export * from "./notices";
export * from "./reload";

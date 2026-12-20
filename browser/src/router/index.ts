/**
 * Router (8.6, number 20): the door `router/`: the address and the History API.
 *
 * It knows what each address names (NAV-1.7, NAV-16.1) and what it shows, "Not found" and "no
 * permission" as one screen (NAV-1.3); where an item leads while no dashboard opens (NAV-16.3);
 * and the navigation without loading the page, through the History API. It changes the screen in
 * a view transition where the browser has one and motion is full, and at once otherwise
 * (NAV-9.1), with the durations of the design tokens (NAV-9.2).
 */

export {
  ADMINISTRATION_AREAS,
  SEARCH_TEXT_LONGEST,
  addressOf,
  hrefOf,
  type Address,
  type AdministrationArea,
  type ScreenAddress,
} from "./addresses";
export {
  Router,
  browserHistory,
  locationOf,
  memoryHistory,
  type AddressListener,
  type HistoryPort,
  type Location,
} from "./history";
export { linkPressOf, routedHref, type LinkPress, type PressedLink } from "./links";
export { placeOfEntry, placeOfFolder, type PlacedEntry } from "./places";
export { NOT_FOUND_CODE, shownAt, type AddressReads, type FailedRead, type Shown } from "./resolve";
export {
  changeScreen,
  screenChangeOf,
  screenTransitionStylesheet,
  type NamedElement,
  type ScreenChange,
  type StartedTransition,
  type TransitionDocument,
} from "./transition";

/**
 * Router (8.6, number 20): the door `router/`: the address and the History API.
 *
 * It changes the screen in a view transition where the browser has one and motion is full, and at
 * once otherwise (NAV-9.1), with the durations of the design tokens (NAV-9.2).
 */

export {
  changeScreen,
  screenChangeOf,
  screenTransitionStylesheet,
  type NamedElement,
  type ScreenChange,
  type StartedTransition,
  type TransitionDocument,
} from "./transition";

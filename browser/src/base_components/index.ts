/**
 * Base components (8.6, number 8): the door `ui/` of the base components and the door
 * `icons/`. The catalog of DSG-10.3 that the screens of 0.2.0 use, the states of DSG-6.3, and
 * what every component keeps: the focus ring (DSG-5.5), the focus never covered (DSG-5.7) and
 * where it goes after a removal (DSG-5.8), and the reserved key combinations (NAV-10.3).
 */
import "./control.css";

export { default as Button } from "./Button.svelte";
export { default as Dialog } from "./Dialog.svelte";
export { default as EmptyState } from "./EmptyState.svelte";
export { default as ErrorState } from "./ErrorState.svelte";
export { default as IconButton } from "./IconButton.svelte";
export { default as Link } from "./Link.svelte";
export { default as MenuButton } from "./MenuButton.svelte";
export { default as Notice } from "./Notice.svelte";
export { default as SegmentedControl } from "./SegmentedControl.svelte";
export { default as Select } from "./Select.svelte";
export { default as Tooltip } from "./Tooltip.svelte";
export {
  COMPONENTS,
  COMPONENT_ATTRIBUTE,
  elementsOutsideTheCatalog,
  elementsWithoutAName,
  type ComponentName,
} from "./catalog/components";
export {
  FEWEST_SEGMENTS,
  MOST_SEGMENTS,
  edgeOfKey,
  edgeOption,
  segmentedOptions,
  type Choosable,
  type SegmentedOptions,
  type SegmentedOutcome,
} from "./catalog/segmented";
export { OTHER_ORIGIN_RELATION, linkOpening, type LinkOpening } from "./catalog/link";
export { focusAfterRemoval } from "./focus/removal";
export {
  COVERS_ATTRIBUTE,
  EDGES,
  coveringAreasOf,
  keepFocusClear,
  scrollPaddingOf,
  type CoveringArea,
  type Edge,
  type ScrollPadding,
} from "./focus/scroll-padding";
export { isReserved, reservedCombinations } from "./keyboard/reserved";
export {
  MODIFIERS,
  NAMED_KEYS,
  SYSTEMS,
  combinationOf,
  combinationText,
  isAllowedKey,
  type Combination,
  type Modifier,
  type System,
} from "./keyboard/shortcut";
export { catalogInUse, provideCatalog, textIn, type Text, type TextWithArguments } from "./texts";

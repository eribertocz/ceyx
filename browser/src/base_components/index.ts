/**
 * Base components (8.6, number 8): the door `ui/` of the base components and the door
 * `icons/`. The catalog of DSG-10.3 that the screens of 0.2.0 and 0.3.0 use, the states of DSG-6.3, and
 * what every component keeps: the focus ring (DSG-5.5), the focus never covered (DSG-5.7) and
 * where it goes after a removal (DSG-5.8), and the reserved key combinations (NAV-10.3).
 */
import "./look/surfaces.css";
import "./look/type.css";
import "./control.css";
import "./look/marks.css";
import "./look/places.css";
import "./look/deep.css";
import "./look/layout.css";
import "./look/list.css";
import "./look/choices.css";

export { default as Breadcrumb } from "./Breadcrumb.svelte";
export { default as Button } from "./Button.svelte";
export { default as Card } from "./Card.svelte";
export { default as CardGrid } from "./CardGrid.svelte";
export { default as Checkbox } from "./Checkbox.svelte";
export { default as Chip } from "./Chip.svelte";
export { default as Choices } from "./Choices.svelte";
export { default as Dialog } from "./Dialog.svelte";
export { default as EmptyState } from "./EmptyState.svelte";
export { default as ErrorState } from "./ErrorState.svelte";
export { default as FieldError } from "./FieldError.svelte";
export { default as FileChooser } from "./FileChooser.svelte";
export { default as IconButton } from "./IconButton.svelte";
export { default as Identifier } from "./Identifier.svelte";
export { default as Initials } from "./Initials.svelte";
export { default as Light } from "./Light.svelte";
export { default as Link } from "./Link.svelte";
export { default as ListWithColumns } from "./ListWithColumns.svelte";
export { default as LoadMore } from "./LoadMore.svelte";
export { default as MenuButton } from "./MenuButton.svelte";
export { default as Notice } from "./Notice.svelte";
export { prepareLayers } from "./layers";
export { default as Offer } from "./Offer.svelte";
export { default as PanelDrawing } from "./PanelDrawing.svelte";
export { default as RadioGroup } from "./RadioGroup.svelte";
export { default as SearchField } from "./SearchField.svelte";
export type { StandingOut } from "./standing_out";
export { default as Staged } from "./Staged.svelte";
export { default as SegmentedControl } from "./SegmentedControl.svelte";
export { default as Select } from "./Select.svelte";
export { default as Tabs } from "./Tabs.svelte";
export { default as TextField } from "./TextField.svelte";
export { default as ThemePictures } from "./ThemePictures.svelte";
export { default as Tile } from "./Tile.svelte";
export { default as Tooltip } from "./Tooltip.svelte";
export { default as Tree } from "./Tree.svelte";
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
export { Following, afterMovement, afterPaint } from "./after_paint.svelte";
export { onceDrawnAndResized, whenResized } from "./resized";
export { OTHER_ORIGIN_RELATION, linkOpening, type LinkOpening } from "./catalog/link";
export { breadcrumbItems, type BreadcrumbItems, type PathFolder } from "./catalog/breadcrumb";
export { fileChoice, type FileChoice, type FileFacts, type FileRule } from "./catalog/file-choice";
export { sizeText } from "./catalog/file-size";
export { shortIdentifier } from "./catalog/identifier";
export { initialsOf } from "./catalog/initials";
export { ariaSortOf, nextSort, type Sort, type SortDirection } from "./catalog/sort";
export { characterCount, limitIsSaid } from "./catalog/text-limit";
export { treeAct, treeRows, type TreeAct, type TreeNode, type TreeRow } from "./catalog/tree";
export { fitsSideBySide } from "./catalog/segmented";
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
export {
  catalogInUse,
  provideCatalog,
  shownIn,
  textIn,
  type Content,
  type Shown,
  type Text,
  type TextWithArguments,
} from "./texts";
export { ListMovement, choicesArrive, screenArrives, slideFrom, type LitRow } from "./movement";
export { FEEDBACK_DELAY, NOTICE_DELAY, REST_DELAY } from "./timing";
export { provideVoice, voiceInUse, type Voice } from "./voice";

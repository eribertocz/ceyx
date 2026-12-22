/**
 * The areas of Administration (NAV-15.1, NAV-15.2) and one's own activity (NAV-15.7): the frame of
 * the areas, the Administration screen, and the list of the person's own records with its ranges.
 */
export { default as Administration } from "./Administration.svelte";
export { AREAS, AREA_TEXTS, areasHeld, firstArea, shownArea, type Area } from "./areas";
export { default as OwnActivity } from "./OwnActivity.svelte";
export type { AdministrationPorts } from "./ports";
export { RANGES, rangeOf, type ActivityRange } from "./range";

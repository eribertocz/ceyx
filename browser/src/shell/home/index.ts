/**
 * The part Home of the Shell (NAV-17, NAV-21.3): its hero and Favorites, drawn from a
 * [`HomeSource`] that the composition gives.
 */
export { FAVORITES_PAGE, Favorites } from "./favorites.svelte";
export { type HomeItem, homeHref, namesFolder, readItem } from "./items";
export { homeSource, type HomeSource } from "./source";

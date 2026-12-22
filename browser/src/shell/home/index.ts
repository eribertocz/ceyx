/**
 * The part Home of the Shell (NAV-17): Favorites, search and its results, drawn from a
 * [`HomeSource`] that the composition gives.
 */
export { FAVORITES_PAGE, Favorites } from "./favorites.svelte";
export { type HomeItem, homeHref, namesFolder, readItem } from "./items";
export { RESULTS_PAGE, SearchResults, searchHref } from "./search.svelte";
export type { HomeSource } from "./source";

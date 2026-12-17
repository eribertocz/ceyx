/**
 * The type of what the module script of `Mount.svelte` exports, which the declaration of every
 * `.svelte` file (a component as its default export) does not state.
 */
import type { RootProperties } from "./properties";

/** Mounts the root of the Shell, with `properties`, into `target`; returns what removes it. */
export function mountRoot(target: HTMLElement, properties: RootProperties): () => void;

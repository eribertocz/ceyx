// The fixtures of the test page: each a screen drawn with the base components, mounted at
// `/?fixture=<name>` for the tests of `end-to-end/base_components/`.
import type { Component } from "svelte";

import Covered from "./fixtures/Covered.svelte";
import Gallery from "./fixtures/Gallery.svelte";
import Gallery030 from "./fixtures/Gallery030.svelte";
import Layers from "./fixtures/Layers.svelte";
import Removal from "./fixtures/Removal.svelte";

/** The fixtures, by the name the address gives. */
export const FIXTURES = {
  covered: Covered,
  gallery: Gallery,
  "gallery-0-3-0": Gallery030,
  layers: Layers,
  removal: Removal,
} as const satisfies Readonly<Record<string, Component>>;

/** Whether `name` names a fixture. */
export function isFixtureName(name: string): name is keyof typeof FIXTURES {
  return Object.hasOwn(FIXTURES, name);
}

<!-- Provides the catalog of the browser's language to the screen it draws. -->
<script lang="ts">
  import { type Component, untrack } from "svelte";

  import { provideCatalog } from "../../../../src/base_components";
  import type { Catalog } from "../../../../src/texts";

  /** The properties of the provider. */
  interface Properties {
    /** The catalog of the language. */
    catalog: Catalog;
    /** The screen to draw. */
    screen: Component;
  }

  const { catalog, screen: Screen }: Properties = $props();

  provideCatalog(untrack(() => catalog));
</script>

<Screen />

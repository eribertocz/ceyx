<!--
  Search (NAV-21.4, NAV-17.3), at `/?search=<text>`: the `h1` `frame.search`; the Search field,
  which has the focus and holds the text of the address; and the results, which follow what is
  typed. What is searched replaces the address and adds no step to the history. The polite live
  region says `search.count` when a page arrives. Escape in the field clears it and, on the
  results, opens `/`. With no result, `search.empty`.
-->
<script lang="ts">
  import { onDestroy, untrack } from "svelte";

  import { SearchField, catalogInUse, textIn } from "../../base_components";
  import { widthOf } from "../../design_layer";
  import type { HomeSource } from "../home/source";
  import Results from "./Results.svelte";
  import { Search } from "./live.svelte";
  import { searchTextOf } from "./text";

  /** The properties of Search. */
  interface Properties {
    /** What the screen is drawn from, the same as Home. */
    source: HomeSource;
    /** The search text of the address. */
    text: string;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  const source = untrack(() => properties.source);
  const search = new Search(source.calls, {
    searched: (text) => {
      source.replace(text);
    },
    arrived: (count) => {
      const shown = new Intl.NumberFormat(source.formats).format(count);
      source.say({ key: "search.count", arguments: { count: { count, shown } } });
    },
  });
  let typed = $state(untrack(() => properties.text));
  let viewportWidth = $state(globalThis.innerWidth);
  const narrow = $derived(widthOf(viewportWidth) === "narrow");

  $effect.pre(() => {
    const text = properties.text;
    untrack(() => {
      if (searchTextOf(typed) !== text) {
        typed = text;
      }
      search.open(text);
    });
  });

  onDestroy(() => {
    search.stop();
  });
</script>

<svelte:window bind:innerWidth={viewportWidth} />

<div class="screen">
  <h1 class="ceyx-title">{textIn(catalog, "frame.search")}</h1>
  <SearchField
    label="search.label"
    look="hero"
    value={typed}
    onInput={(text) => {
      typed = text;
      search.typed(text);
      if (searchTextOf(text) === "" && properties.text !== "") {
        source.replace("");
      }
    }}
    onSearch={(text) => search.entered(text)}
    onClear={() => source.open("/")}
  />
  <Results {search} {source} {narrow} />
</div>

<style>
  .screen {
    display: flex;
    flex-direction: column;
    gap: var(--space-24);
  }
</style>

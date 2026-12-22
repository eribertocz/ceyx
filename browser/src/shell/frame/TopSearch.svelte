<!--
  The search field of the top bar (NAV-17.3, NAV-16.2): the Search field `search.label`, on every
  screen with a frame from 640 px. Enter with a text of 1 to 200 characters, its spaces at both
  ends removed, opens `/?search=<text>`; Enter with no text does nothing. On that address the
  field holds the text.
-->
<script lang="ts">
  import { SearchField } from "../../base_components";
  import { searchHref } from "../home";

  /** The properties of the search field of the top bar. */
  interface Properties {
    /** The search text of the address, if any. */
    search: string | undefined;
    /** Opens the address `href`, as a Link does. */
    onOpen: (href: string) => void;
  }

  const properties: Properties = $props();
</script>

<span class="top-search">
  <SearchField
    label="search.label"
    value={properties.search ?? ""}
    onSearch={(typed) => {
      const href = searchHref(typed);
      if (href !== undefined) {
        properties.onOpen(href);
      }
    }}
  />
</span>

<style>
  .top-search {
    display: flex;
    flex: 1;
    max-inline-size: var(--dialog-width);
  }

  .top-search > :global(.ceyx-search) {
    flex: 1;
  }
</style>

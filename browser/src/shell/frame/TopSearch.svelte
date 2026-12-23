<!--
  The search field of the top bar (NAV-17.3, NAV-16.2, NAV-21.1): the Search field `search.label`,
  on every screen from 640 px but Home and Search, which have their own. Enter with a text of 1 to
  200 characters, its spaces at both ends removed, opens `/?search=<text>`; Enter with no text does
  nothing.
-->
<script lang="ts">
  import { SearchField } from "../../base_components";
  import { searchHref } from "../search/text";

  /** The properties of the search field of the top bar. */
  interface Properties {
    /** Opens the address `href`, as a Link does. */
    onOpen: (href: string) => void;
  }

  const properties: Properties = $props();
</script>

<SearchField
  label="search.label"
  look="page"
  onSearch={(typed) => {
    const href = searchHref(typed);
    if (href !== undefined) {
      properties.onOpen(href);
    }
  }}
/>

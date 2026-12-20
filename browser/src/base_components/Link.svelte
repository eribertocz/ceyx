<!--
  Link (DSG-10.3): going to another address, or to a place of the same screen; never an act. A
  native `a` with `href`, named by its text; Enter follows it. An address of another origin opens
  in a new tab, with `rel="noopener noreferrer"`. Its states are default (the color `action`,
  underlined, so that color is not its only sign), hover (`surface-sunken` behind it) and focus
  (the ring of DSG-5.5).
-->
<script lang="ts">
  import { linkOpening } from "./catalog/link";
  import { catalogInUse, shownIn, type Shown } from "./texts";

  /** The properties of a link. */
  interface Properties {
    /** Its text, which is its accessible name: of the catalog, or content such as a folder name. */
    text: Shown;
    /** The address it goes to. */
    href: string;
  }

  const { text, href }: Properties = $props();

  const catalog = catalogInUse();
  const opening = $derived(linkOpening(href, location.origin));
</script>

<a
  class="ceyx-link"
  data-component="link"
  {href}
  target={opening.tab === "new" ? "_blank" : undefined}
  rel={opening.tab === "new" ? opening.rel : undefined}
>
  {shownIn(catalog, text)}
</a>

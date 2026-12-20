<!--
  Load more (DSG-10.3): the next page of a list paged by a cursor (CON-31). A Button that names
  how many come, `component.load_more`; Enter and Space press it. It never loads by itself on
  scrolling; while the page is read it is loading (`aria-busy`) and keeps the focus, and what was
  added is said once in the polite live region of the screen (NAV-6.9),
  `component.load_more.done`.
-->
<script lang="ts">
  import type { Count } from "../texts";
  import Button from "./Button.svelte";
  import { catalogInUse, textIn } from "./texts";

  /** The properties of a Load more. */
  interface Properties {
    /** How many come with the next page, written in the person's formats. */
    count: Count;
    /** Read the next page and add it; it gives how many were added. */
    onLoad: () => Promise<Count>;
    /** Say `words` in the polite live region of the screen. */
    announce: (words: string) => void;
  }

  const { count, onLoad, announce }: Properties = $props();

  const catalog = catalogInUse();
  let loading = $state(false);

  async function load(): Promise<void> {
    loading = true;
    try {
      const added = await onLoad();
      announce(textIn(catalog, { key: "component.load_more.done", arguments: { count: added } }));
    } finally {
      loading = false;
    }
  }
</script>

<span class="ceyx-load-more" data-component="load-more">
  <Button
    text={{ key: "component.load_more", arguments: { count: count.shown } }}
    status={loading ? "loading" : "enabled"}
    onActivate={() => {
      void load();
    }}
  />
</span>

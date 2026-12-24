<!--
  The areas of a screen as tabs over their content (NAV-21.9): Links in one line, in a `navigation`
  landmark named by its label, the open one drawn as Selected with `aria-current="page"`
  (DSG-11.4). When they do not fit, the line scrolls sideways by itself, never the page, and the
  open one is in sight. The mark of the open one slides from the old one to the new one (UXQ-5.1).
-->
<script lang="ts">
  import { untrack } from "svelte";

  import Link from "./Link.svelte";
  import { slideOnceDrawn, type Place } from "./movement";
  import { whenResized } from "./resized";
  import { catalogInUse, textIn, type Text } from "./texts";

  /** An area. */
  interface Tab {
    /** Its address. */
    readonly href: string;
    /** Its name. */
    readonly text: Text;
  }

  /** The properties of the tabs. */
  interface Properties {
    /** The label of the landmark, which is its name. */
    label: Text;
    /** The areas, in their order. */
    tabs: readonly Tab[];
    /** The address of the open one. */
    open: string;
  }

  const { label, tabs, open }: Properties = $props();

  const catalog = catalogInUse();
  /** The address of the open one: a change around the tabs that leaves it moves nothing. */
  const opened = $derived(open);
  let line: HTMLElement | null = $state(null);
  let old: Place | undefined;

  /** The mark of the open tab. */
  function mark(): HTMLElement | undefined {
    return line?.querySelector<HTMLElement>(".mark") ?? undefined;
  }

  /** Scrolls the line, and nothing else, until the open tab is in sight. */
  function reveal(element: HTMLElement): void {
    const tab = element.querySelector<HTMLElement>("[aria-current]");
    if (tab !== null) {
      const room = (element.clientWidth - tab.offsetWidth) / 2;
      element.scrollLeft = tab.offsetLeft - element.offsetLeft - room;
    }
  }

  // A tab changes size when its typeface comes: the open one is brought into sight again.
  $effect(() => {
    void opened;
    if (line === null) {
      return undefined;
    }
    const tabs = line;
    return whenResized([tabs, ...tabs.children], () => {
      reveal(tabs);
    });
  });

  $effect.pre(() => {
    void opened;
    old = untrack(mark)?.getBoundingClientRect();
  });

  $effect(() => {
    void opened;
    const now = untrack(mark);
    if (line !== null) {
      reveal(line);
    }
    if (now !== undefined && old !== undefined) {
      slideOnceDrawn(now, old);
    }
  });
</script>

<nav class="ceyx-tabs-line" aria-label={textIn(catalog, label)}>
  <ul class="ceyx-tabs" bind:this={line}>
    {#each tabs as tab (tab.href)}
      <li><Link text={tab.text} href={tab.href} current={tab.href === open} place="tab" /></li>
    {/each}
  </ul>
</nav>

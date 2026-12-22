<!--
  The frame with the bars of 0.3.0, for their tests and their reference images: the left bar or
  the bottom bar with the pinned items read from the invented library, the search field of the top
  bar and the person's menu of 0.3.0, around `children`.
-->
<script lang="ts">
  import { onMount, untrack, type Snippet } from "svelte";

  import type { Identifier } from "../../../src/contracts";
  import type { ServerCalls } from "../../../src/server_client/calls/index";
  import Bar030 from "../../../src/shell/frame/Bar030.svelte";
  import Frame from "../../../src/shell/frame/Frame.svelte";
  import { currentOf030 } from "../../../src/shell/frame/items030";
  import { personMenuOf030 } from "../../../src/shell/frame/menu";
  import { PinnedItems } from "../../../src/shell/frame/pinned.svelte";
  import TopSearch from "../../../src/shell/frame/TopSearch.svelte";

  /** The properties of the harness. */
  interface Properties {
    /** The calls to the invented library. */
    calls: ServerCalls;
    /** The pinned items. */
    pinned: readonly Identifier[];
    /** The areas of Administration the capabilities hold. */
    areas: readonly string[];
    /** The path of the screen shown. */
    path: string;
    /** The search text of the address. */
    search?: string;
    /** What is done when an address is opened or Search is pressed. */
    onOpen: (href: string) => void;
    /** The screen. */
    children: Snippet;
  }

  const properties: Properties = $props();

  const pinned = new PinnedItems(untrack(() => properties.calls));

  onMount(() => {
    void pinned.read(properties.pinned);
  });
</script>

{#snippet bar(
  place: "left" | "bottom",
  width: "collapsed" | "expanded",
  onWidth: (width: "collapsed" | "expanded") => void,
)}
  <Bar030
    {place}
    {width}
    areas={properties.areas}
    pinned={pinned.state}
    current={currentOf030(properties.path)}
    {onWidth}
    onSearch={() => properties.onOpen("search")}
    onRetryPinned={() => void pinned.read(properties.pinned)}
  />
{/snippet}

{#snippet search()}
  <TopSearch search={properties.search} onOpen={properties.onOpen} />
{/snippet}

<Frame
  brand={{ kind: "name", name: "Andina" }}
  help={undefined}
  development={false}
  connection="current"
  onSignOut={() => undefined}
  {bar}
  {search}
  menuItems={personMenuOf030(undefined)}
>
  {@render properties.children()}
</Frame>

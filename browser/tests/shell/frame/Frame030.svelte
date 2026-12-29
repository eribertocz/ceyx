<!--
  The frame with the bars of 0.3.0, for their tests and their reference images: the left bar or
  the bottom bar with the pinned items read from the invented library, the search field of the top
  bar and the person's menu of 0.3.0, around `children`.
-->
<script lang="ts">
  import { onMount, untrack, type Snippet } from "svelte";

  import type { Identifier } from "../../../src/contracts";
  import type { ServerCalls } from "../../../src/server_client/calls/index";
  import Frame from "../../../src/shell/frame/Frame.svelte";
  import { BOTTOM_ITEMS, currentOf, leftItems, moreItems } from "../../../src/shell/frame/items";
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
    /** Whether the Trash bin may be opened. */
    isTrashOpen?: boolean;
    /** Whether it is the mode of development. */
    development?: boolean;
    /** Whether the server is read-only. */
    readOnly?: boolean;
    /** The path of the screen shown. */
    path: string;
    /** What is done when an address is opened . */
    onOpen: (href: string) => void;
    /** The screen. */
    children: Snippet;
  }

  const properties: Properties = $props();

  const reach = $derived({ areas: properties.areas, isTrashOpen: properties.isTrashOpen ?? false });
  const pinned = new PinnedItems(untrack(() => properties.calls));
  /** What the frame is given all together, anew with each address, as the application gives it. */
  const frame = $derived({
    contents: {
      left: leftItems(reach),
      bottom: BOTTOM_ITEMS,
      more: moreItems(reach),
      pinned: pinned.state,
      current: currentOf(properties.path),
      address: properties.path,
      onRetryPinned: () => void pinned.read(properties.pinned),
    },
    development: properties.development ?? false,
    ...(properties.readOnly === undefined ? {} : { readOnly: properties.readOnly }),
  });

  onMount(() => {
    void pinned.read(properties.pinned);
  });
</script>

{#snippet search()}
  <TopSearch onOpen={properties.onOpen} />
{/snippet}

<Frame
  brand={{ kind: "name", name: "Andina" }}
  barBrand={{ brand: { kind: "name", name: "Andina" }, isOnPlate: false, surface: "deep" }}
  {...frame}
  place={[{ name: "screen.folders", href: "/folders" }]}
  person="Mariana Rojas"
  help={undefined}
  connection="current"
  onSignOut={() => undefined}
  {search}
  menuItems={personMenuOf030(undefined)}
>
  {@render properties.children()}
</Frame>

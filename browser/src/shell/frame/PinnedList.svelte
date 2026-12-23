<!--
  The pinned items of the left bar (NAV-16.4): after a separator, a `list` named `frame.pinned`,
  each item a Link with the icon of its kind and its name; in the collapsed bar each shows its
  icon, with its name as its tooltip and as the name of its Link. While read, one skeleton row per item; when a read fails,
  the one line `frame.pinned.error` and an Icon button `common.retry`.
-->
<script lang="ts">
  import { IconButton, catalogInUse, textIn } from "../../base_components";
  import BarLink from "./BarLink.svelte";
  import type { BarWidth } from "./bars";
  import type { PinnedState } from "./pinned.svelte";

  /** The properties of the pinned items. */
  interface Properties {
    /** Their state. */
    state: PinnedState;
    /** The width of the left bar. */
    width: BarWidth;
    /** The address of the item shown, whose Link is the current one. */
    current: string | undefined;
    /** What `common.retry` does. */
    onRetry: () => void;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  const skeletons = $derived(
    properties.state.kind === "loading"
      ? Array.from({ length: properties.state.count }, (_, index) => index)
      : [],
  );
</script>

<hr class="separator ceyx-line" />
{#if properties.state.kind === "failed"}
  <div class="failed" data-width={properties.width}>
    <p class="ceyx-text ceyx-label">{textIn(catalog, "frame.pinned.error")}</p>
    <IconButton
      text="common.retry"
      icon="refresh-cw"
      emphasis="quiet"
      onActivate={properties.onRetry}
    />
  </div>
{:else}
  <ul
    class="pinned"
    aria-label={textIn(catalog, "frame.pinned")}
    aria-busy={properties.state.kind === "loading" ? "true" : undefined}
  >
    {#each skeletons as index (index)}
      <li class="waiting"><span class="ceyx-skeleton line"></span></li>
    {/each}
    {#if properties.state.kind === "read"}
      {#each properties.state.links as link (link.key)}
        <li data-width={properties.width}>
          <BarLink
            text={{ content: link.name }}
            href={link.href}
            icon={link.icon}
            current={link.href === properties.current}
            isCollapsed={properties.width === "collapsed"}
          />
        </li>
      {/each}
    {/if}
  </ul>
{/if}

<style>
  .separator {
    flex: none;
    margin: var(--space-12) var(--space-8);
  }

  .pinned {
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .waiting {
    display: flex;
    align-items: center;
    block-size: var(--row-comfortable);
    padding-inline: var(--space-8);
  }

  .line {
    flex: 1;
    block-size: var(--icon-20);
  }

  .failed {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    padding-inline-start: var(--space-8);
  }

  .failed[data-width="collapsed"] {
    flex-direction: column;
    padding: 0;
  }
</style>

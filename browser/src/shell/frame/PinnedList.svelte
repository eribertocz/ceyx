<!--
  The pinned items of the left bar (NAV-16.4): after a separator, a `list` named `frame.pinned`,
  each item a Link with the icon of its kind and its name; in the collapsed bar each shows its
  icon, with its name as its tooltip and as the name of its Link. While read, one skeleton row per item; when a read fails,
  the one line `frame.pinned.error` and an Icon button `common.retry`.
-->
<script lang="ts">
  import { IconButton, Link, Tooltip, catalogInUse, textIn } from "../../base_components";
  import { Icon } from "../../icons";
  import type { BarWidth } from "./bars";
  import type { PinnedState } from "./pinned.svelte";

  /** The properties of the pinned items. */
  interface Properties {
    /** Their state. */
    state: PinnedState;
    /** The width of the left bar. */
    width: BarWidth;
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

<hr class="separator" />
{#if properties.state.kind === "failed"}
  <div class="failed">
    <p class="line">{textIn(catalog, "frame.pinned.error")}</p>
    <IconButton text="common.retry" icon="refresh-cw" onActivate={properties.onRetry} />
  </div>
{:else}
  <ul
    class="pinned"
    aria-label={textIn(catalog, "frame.pinned")}
    aria-busy={properties.state.kind === "loading" ? "true" : undefined}
  >
    {#each skeletons as index (index)}
      <li class="skeleton"></li>
    {/each}
    {#if properties.state.kind === "read"}
      {#each properties.state.links as link (link.key)}
        <li class="item" data-width={properties.width}>
          {#if properties.width === "collapsed"}
            <Tooltip text={{ content: link.name }} joining="names">
              {#snippet trigger()}
                <span class="collapsed">
                  <Icon name={link.icon} />
                  <span class="covering">
                    <Link text={{ content: link.name }} href={link.href} />
                  </span>
                </span>
              {/snippet}
            </Tooltip>
          {:else}
            <Icon name={link.icon} />
            <Link text={{ content: link.name }} href={link.href} />
          {/if}
        </li>
      {/each}
    {/if}
  </ul>
{/if}

<style>
  .separator {
    align-self: stretch;
    margin: 0;
    border: 0;
    border-block-start: var(--stroke-1) solid var(--color-border);
  }

  .pinned {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .item {
    display: flex;
    align-items: center;
    gap: var(--space-8);
    min-inline-size: 0;
  }

  .skeleton {
    inline-size: var(--icon-24);
    block-size: var(--icon-24);
    border-radius: var(--radius-mark);
    background-color: var(--color-skeleton);
  }

  .failed {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-4);
  }

  .line {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-label-font-size);
    line-height: var(--font-size-label-line-height);
  }

  .item[data-width="collapsed"] {
    justify-content: center;
  }

  .collapsed {
    position: relative;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    inline-size: var(--row);
    block-size: var(--row);
  }

  .covering > :global(a) {
    position: absolute;
    inset: 0;
    overflow: hidden;
    color: transparent;
    white-space: nowrap;
  }

  @media (forced-colors: active) {
    .skeleton {
      background-color: GrayText;
    }
  }
</style>

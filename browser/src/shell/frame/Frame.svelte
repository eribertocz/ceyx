<!--
  The frame of 0.2.0 (NAV-2.1, NAV-2.3, NAV-2.7): the skip link, first stop of the keyboard
  (NAV-6.1); the top bar, a `banner` that starts with the logo or name (ADM-10.3), says so in
  development mode (ADM-8.8) and ends with the person's menu (NAV-1.5); the bar, on the left from
  640 px and at the bottom under it; and `main`, which holds the screen, or the notice of a
  connection too old for Ceyx in its place (ADM-8.11). The expanded left bar stays expanded while
  the frame is open, and is not kept.
-->
<script lang="ts">
  import type { Snippet } from "svelte";

  import { Link, catalogInUse, keepFocusClear, textIn } from "../../base_components";
  import { widthOf } from "../../design_layer";
  import Bar from "./Bar.svelte";
  import { barPlaceOf, type BarWidth } from "./bars";
  import type { BrandMark } from "./brand";
  import type { Connection } from "./connection";
  import Logo from "./Logo.svelte";
  import PersonMenu from "./PersonMenu.svelte";

  /** The properties of the frame. */
  interface Properties {
    /** What stands for the company. */
    brand: BrandMark;
    /** The help address of the configuration, if any. */
    help: string | undefined;
    /** Whether the installation is in development mode. */
    development: boolean;
    /** The connection between the browser and Ceyx. */
    connection: Connection;
    /** What "Sign out" does. */
    onSignOut: () => void;
    /** The screen. */
    children: Snippet;
  }

  const properties: Properties = $props();

  /** The identifier of `main`, where the skip link goes. */
  const CONTENT = "content";

  const catalog = catalogInUse();
  let viewportWidth = $state(globalThis.innerWidth);
  let barWidth: BarWidth = $state("collapsed");
  const place = $derived(barPlaceOf(widthOf(viewportWidth)));

  $effect(() => {
    if (place === "bottom") {
      return keepFocusClear(document.documentElement);
    }
    return undefined;
  });
</script>

<svelte:window bind:innerWidth={viewportWidth} />

<div class="frame" data-place={place}>
  <div class="bypass">
    <Link text="frame.skip_link" href={`#${CONTENT}`} />
  </div>
  <header class="top">
    <Logo brand={properties.brand} />
    {#if properties.development}
      <p class="development">{textIn(catalog, "frame.development")}</p>
    {/if}
    <span class="menu"><PersonMenu help={properties.help} onSignOut={properties.onSignOut} /></span>
  </header>
  <div class="bar">
    <Bar {place} width={barWidth} onWidth={(width) => (barWidth = width)} />
  </div>
  <main class="content" id={CONTENT}>
    {#if properties.connection === "too-old"}
      <h1 class="title">{textIn(catalog, "frame.connection_too_old.title")}</h1>
      <p>{textIn(catalog, "frame.connection_too_old.action")}</p>
    {:else}
      {@render properties.children()}
    {/if}
  </main>
</div>

<style>
  .frame {
    display: grid;
    grid-template-areas:
      "bypass bypass"
      "top top"
      "bar content";
    grid-template-columns: auto 1fr;
    grid-template-rows: auto auto 1fr;
    min-block-size: 100dvh;
    background-color: var(--color-surface);
    color: var(--color-text);
    font-family: var(--font-family-interface);
    font-size: var(--font-size-text-font-size);
    line-height: var(--font-size-text-line-height);
  }

  .frame[data-place="bottom"] {
    grid-template-areas:
      "bypass"
      "top"
      "content"
      "bar";
    grid-template-columns: 1fr;
    grid-template-rows: auto auto 1fr auto;
  }

  .bypass {
    grid-area: bypass;
    position: absolute;
    inset-block-start: var(--space-8);
    inset-inline-start: var(--space-8);
    padding: var(--space-8);
    background-color: var(--color-surface-raised-2);
    color: var(--color-text);
    z-index: var(--layer-2);
    transform: translateY(-200%);
  }

  .bypass:focus-within {
    transform: none;
  }

  .top {
    grid-area: top;
    display: flex;
    align-items: center;
    gap: var(--space-16);
    padding: var(--space-8) var(--space-16);
    border-block-end: var(--stroke-1) solid var(--color-border);
    background-color: var(--color-surface-raised-1);
    color: var(--color-text);
  }

  .development {
    margin: 0;
    padding: var(--space-4) var(--space-8);
    border: var(--stroke-1) solid var(--color-warning);
    border-radius: var(--radius-control);
    background-color: var(--color-warning-surface);
    color: var(--color-text);
  }

  .menu {
    margin-inline-start: auto;
  }

  .bar {
    grid-area: bar;
    display: flex;
  }

  .frame[data-place="bottom"] .bar {
    position: sticky;
    inset-block-end: 0;
    z-index: var(--layer-1);
  }

  .bar > :global(nav) {
    flex: 1;
  }

  .content {
    grid-area: content;
    padding: var(--space-24);
  }

  .title {
    margin-block: 0 var(--space-16);
    font-size: var(--font-size-title-font-size);
    font-weight: var(--font-size-title-font-weight);
    line-height: var(--font-size-title-line-height);
  }
</style>

<!--
  The frame (NAV-2.1, NAV-2.3, NAV-2.7, NAV-21.1, NAV-21.2, DSG-12.3): the skip link, first stop of
  the keyboard (NAV-6.1); the top bar, a `banner` that stays in sight while the content moves under
  it, with the place of the screen shown, the Search field and the person's menu (NAV-1.5), and
  under 640 px the logo in the place of the first two; it says so in development mode (ADM-8.8), on
  a line of its own where the bar is the phone's;
  the bar, on the left from 640 px and at the bottom under it; and `main`, which holds the screen,
  or the notice of a connection too old for Ceyx in its place (ADM-8.11). The width the person
  chose for the left bar holds while the window is open, and is not kept; when it changes, the
  content slides to its new place (UXQ-5.1). While the server is read-only one line says so under
  the top bar and stays in sight with it; it pushes the content, which slides, down (REL-6.3).
-->
<script lang="ts">
  import { tick, untrack, type Snippet } from "svelte";

  import {
    Breadcrumb,
    Chip,
    Link,
    catalogInUse,
    COVERS_ATTRIBUTE,
    keepFocusClear,
    slideFrom,
    textIn,
    whenResized,
    type PathFolder,
    type Shown,
  } from "../../base_components";
  import { widthOf } from "../../design_layer";
  import Bar from "./Bar.svelte";
  import { barPlaceOf, barWidthOf, type BarContents, type BarWidth } from "./bars";
  import type { BarBrand, BrandMark } from "./brand";
  import type { Connection } from "./connection";
  import Logo from "./Logo.svelte";
  import type { PersonMenuItem, ScreenShortcut } from "./menu";
  import PersonMenu from "./PersonMenu.svelte";
  import { ReadOnlyLine } from "../read_only";

  /** The properties of the frame. */
  interface Properties {
    /** What stands for the company in the theme in use. */
    brand: BrandMark;
    /** What stands for the company on the bar. */
    barBrand: BarBrand;
    /** What the bars lead to. */
    contents: BarContents;
    /** The place of the screen shown, the screen itself last (NAV-21.1). */
    place: readonly PathFolder<Shown>[];
    /** The name of the person, whose initials their menu shows. */
    person: string | undefined;
    /** The help address of the configuration, if any. */
    help: string | undefined;
    /** Whether the installation is in development mode. */
    development: boolean;
    /** The connection between the browser and Ceyx. */
    connection: Connection;
    /** Whether the server that answers is read-only (REL-6.3). */
    readOnly?: boolean;
    /** What "Sign out" does. */
    onSignOut: () => void;
    /** The screen. */
    children: Snippet;
    /** The Search field of the top bar; none on a screen that has its own (NAV-21.1). */
    search?: Snippet | undefined;
    /** The items of the person's menu; those of 0.2.0 when absent. */
    menuItems?: readonly PersonMenuItem[] | undefined;
    /** The shortcuts of the screen shown, if it has any (NAV-1.5). */
    shortcuts?: readonly ScreenShortcut[] | undefined;
  }

  const properties: Properties = $props();

  /** The identifier of `main`, where the skip link goes. */
  const CONTENT = "content";

  const catalog = catalogInUse();
  let viewportWidth = $state(globalThis.innerWidth);
  let scrolled = $state(0);
  let chosen: BarWidth | undefined = $state();
  let isMoving = $state(false);
  let sliding: Animation | undefined;
  let top: HTMLElement | undefined = $state();
  /** The height of the top bar with its lines, which wrap on a phone; 0 until it is drawn. */
  let topHeight = $state(0);
  let content: HTMLElement | undefined = $state();
  let isReadOnly = $state(untrack(() => properties.readOnly ?? false));
  let isPushed = $state(false);
  let pushing = 0;
  const screenWidth = $derived(widthOf(viewportWidth));
  const barPlace = $derived(barPlaceOf(screenWidth));
  const barWidth = $derived(barWidthOf(screenWidth, chosen));
  /** Told apart from the other properties, which come anew all together with each screen. */
  const isDevelopment = $derived(properties.development);

  $effect(() => {
    void barPlace;
    return keepFocusClear(document.documentElement);
  });

  /**
   * Measures the top bar `bar` as it is drawn: what sticks under it never waits for it. Then only
   * when it changes, as to measure it lays the page out in the middle of what a press does.
   */
  function measureTop(bar: HTMLElement): () => void {
    void [viewportWidth, isReadOnly, isDevelopment];
    const measure = (): void => {
      topHeight = bar.offsetHeight;
    };
    measure();
    return whenResized([bar], measure);
  }

  $effect(() => {
    const next = properties.readOnly ?? false;
    untrack(() => void push(next));
  });

  /**
   * The line of the read-only mode comes or goes, and what is under it slides from where it is to
   * its new place. The window stays where it is scrolled to, so that the content is pushed and the
   * line covers none of it. The live region stays in its corner.
   */
  async function push(next: boolean): Promise<void> {
    if (next === isReadOnly) {
      return;
    }
    const parts = document.querySelectorAll<HTMLElement>(`#${CONTENT} > :not([aria-live])`);
    const slides = Array.from(parts, (element) => ({
      element,
      old: element.getBoundingClientRect().top,
    }));
    pushing += 1;
    const push = pushing;
    isPushed = true;
    isReadOnly = next;
    await tick();
    const end = (): void => {
      isPushed = push === pushing ? false : isPushed;
    };
    const slide = slideFrom(slides, "top");
    if (slide === undefined) {
      requestAnimationFrame(end);
      return;
    }
    slide.addEventListener("finish", end);
    slide.addEventListener("cancel", end);
  }

  /**
   * The left bar takes `width` at once, and the content slides from where it is to its new place;
   * until it is there the bar keeps its whole width under it.
   */
  async function resize(width: BarWidth): Promise<void> {
    const slides = [top, content]
      .filter((part) => part !== undefined)
      .map((element) => ({ element, old: element.getBoundingClientRect().left }));
    chosen = width;
    isMoving = true;
    await tick();
    const slide = slideFrom(slides);
    sliding = slide;
    const end = (): void => {
      if (sliding === slide) {
        isMoving = false;
      }
    };
    if (slide === undefined) {
      end();
      return;
    }
    slide.addEventListener("finish", end);
  }
</script>

{#snippet development()}
  {#if isDevelopment}
    <Chip text="frame.development" icon="triangle-exclamation-point" tone="warning" />
  {/if}
{/snippet}

<svelte:window bind:innerWidth={viewportWidth} bind:scrollY={scrolled} />

<div
  class="frame ceyx-page"
  data-place={barPlace}
  data-width={barPlace === "left" ? barWidth : undefined}
  data-moving={isMoving ? "" : undefined}
  data-read-only={isReadOnly ? "" : undefined}
  data-pushed={isPushed ? "" : undefined}
  style:--over={topHeight > 0 ? `${String(topHeight)}px` : undefined}
>
  <div class="bypass ceyx-layer">
    <Link text="frame.skip_link" href={`#${CONTENT}`} />
  </div>
  <header
    class="top ceyx-top"
    data-scrolled={scrolled > 0 ? "" : undefined}
    {...{ [COVERS_ATTRIBUTE]: "top" }}
    bind:this={top}
    {@attach measureTop}
  >
    <div class="row">
      {#if barPlace === "bottom"}
        <Logo brand={properties.brand} />
      {:else}
        <span class="place"><Breadcrumb path={properties.place} nested inBar /></span>
      {/if}
      {#if barPlace === "left"}{@render development()}{/if}
      {#if properties.search !== undefined && barPlace === "left"}
        <span class="search">{@render properties.search()}</span>
      {/if}
      <span class="menu">
        <PersonMenu
          person={properties.person}
          help={properties.help}
          onSignOut={properties.onSignOut}
          items={properties.menuItems}
          shortcuts={properties.shortcuts}
        />
      </span>
    </div>
    {#if isDevelopment && barPlace === "bottom"}
      <div class="told">{@render development()}</div>
    {/if}
    {#if isReadOnly}
      <div class="told"><ReadOnlyLine /></div>
    {/if}
  </header>
  <div class="bar" {...barPlace === "bottom" ? { [COVERS_ATTRIBUTE]: "bottom" } : {}}>
    <Bar
      place={barPlace}
      width={barWidth}
      contents={properties.contents}
      brand={properties.barBrand}
      onWidth={(width) => void resize(width)}
    />
  </div>
  <main class="content" class:ceyx-page={isMoving} id={CONTENT} bind:this={content}>
    {#if properties.connection === "too-old"}
      <h1 class="ceyx-title">{textIn(catalog, "frame.connection_too_old.title")}</h1>
      <p>{textIn(catalog, "frame.connection_too_old.action")}</p>
    {:else}
      {@render properties.children()}
    {/if}
  </main>
</div>

<style>
  .frame {
    /* What sticks under the top bar sticks at its height, its lines counted (UXQ-1.5). */
    --over: calc(var(--row-comfortable) + var(--space-24));
    --bar: var(--frame-bar-collapsed);
    --content: calc(var(--breakpoint-wide) - var(--space-24) * 5);
    position: relative;
    display: grid;
    grid-template-areas:
      "bar top"
      "bar content";
    grid-template-columns: var(--bar) minmax(0, 1fr);
    grid-template-rows: auto 1fr;
    min-block-size: 100dvh;
    overflow-x: clip;
  }

  .frame[data-width="expanded"] {
    --bar: var(--frame-bar-expanded);
  }

  .frame[data-place="bottom"] {
    grid-template-areas: "top" "content";
    grid-template-columns: minmax(0, 1fr);
  }

  /* Over the window until it has the focus. */
  .bypass {
    position: fixed;
    inset-block-start: calc(var(--space-48) * -2);
    inset-inline-start: var(--space-8);
    padding: var(--space-8);
    z-index: var(--layer-2);
  }

  .bypass:focus-within {
    inset-block-start: var(--space-8);
  }

  .top {
    grid-area: top;
    position: sticky;
    inset-block-start: 0;
    z-index: var(--layer-1);
  }

  /* What it holds starts and ends where the content does (DSG-11.3). */
  .row,
  .told {
    padding-inline: max(var(--space-32), calc((100% - var(--content)) / 2 + var(--space-32)));
  }

  /* The line under the bar is part of its height. */
  .row {
    display: flex;
    align-items: center;
    gap: var(--space-16);
    box-sizing: border-box;
    min-block-size: calc(var(--row-comfortable) + var(--space-24) - var(--stroke-1));
    padding-block: var(--space-8);
  }

  .frame[data-place="bottom"] .row {
    min-block-size: calc(var(--row-comfortable) + var(--space-16) - var(--stroke-1));
  }

  .frame[data-place="bottom"] :is(.row, .told) {
    padding-inline: var(--space-16);
  }

  /*
   * What a screen marks with `data-sticks` stays in sight right under the top bar: the header of a
   * list; `apart`, with room between them; `whole`, no taller than the window under the bar.
   */
  .frame :global([data-sticks]) {
    inset-block-start: var(--over);
  }

  .frame :global([data-sticks="apart"]) {
    inset-block-start: calc(var(--over) + var(--space-24) + var(--space-4));
  }

  .frame :global([data-sticks="whole"]) {
    max-block-size: calc(100dvh - var(--over) - var(--space-24));
  }

  .told {
    padding-block-end: var(--space-8);
  }

  /* The content is pushed, and not the window scrolled with it, while the line comes or goes. */
  .frame[data-pushed] {
    overflow-anchor: none;
  }

  /* The path takes its room whole, and the Search field what is left, down to its least (NAV-21.1). */
  .place {
    flex: 0 1 auto;
    min-inline-size: 0;
  }

  .search {
    flex: 1 1 0;
    min-inline-size: calc(var(--space-48) + var(--space-32));
    max-inline-size: calc(var(--frame-bar-expanded) + var(--space-48) * 2);
    margin-inline-start: auto;
  }

  .menu {
    flex: none;
    margin-inline-start: auto;
  }

  .search + .menu {
    margin-inline-start: 0;
  }

  .bar {
    grid-area: bar;
    position: relative;
    z-index: var(--layer-1);
  }

  /* While the content slides it is over the bar, which is still whole under it. */
  .frame[data-moving] .bar {
    z-index: var(--layer-0);
    inline-size: var(--frame-bar-expanded);
  }

  .frame[data-moving] .content {
    position: relative;
    z-index: var(--layer-1);
  }

  .frame[data-place="bottom"] .bar {
    position: fixed;
    grid-area: auto;
    inset-inline: var(--space-12);
    inset-block-end: max(var(--space-12), env(safe-area-inset-bottom));
  }

  .content {
    grid-area: content;
    box-sizing: border-box;
    inline-size: 100%;
    max-inline-size: var(--content);
    margin-inline: auto;
    padding: var(--space-8) var(--space-32) var(--space-48);
  }

  .frame[data-place="bottom"] .content {
    padding: var(--space-8) var(--space-16) calc(var(--space-48) * 2 + var(--space-24));
  }
</style>

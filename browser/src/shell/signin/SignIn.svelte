<!--
  The Sign-in screen (NAV-13): the screen a person sees before signing in. The language switch is
  outside the card, in the top corner at the end of the reading direction, `space.24` from both
  edges (`space.12` under 640 px), after the icon `globe`, the first stop of the keyboard (NAV-13.3, NAV-13.6). The card
  is centered across with its center at 45 % of the height, `signin.card.width` wide and never
  wider than the screen less `space.16` on each side (NAV-13.2). With the installation's logo in
  the card, the signature of Ceyx is centered under it (NAV-13.4). The polite live region
  announces the notice once (NAV-6.9). A choice of language draws the screen again in that
  language at once, and is never stored (NAV-13.3).
-->
<script lang="ts">
  import { onMount } from "svelte";

  import { SegmentedControl, provideCatalog, textIn } from "../../base_components";
  import { widthOf, type Theme } from "../../design_layer";
  import type { InstallationDocument } from "../../server_client/calls/index";
  import { brandOf } from "../frame/brand";
  import { Icon } from "../../icons";
  import Backdrop from "./Backdrop.svelte";
  import { SwitchableCatalog } from "./catalog.svelte";
  import { Countdown } from "./countdown.svelte";
  import { SWITCH_OPTIONS, announcementOf, markLanguages } from "./screen";
  import type { SignInValues } from "./values";
  import SignInCard from "./SignInCard.svelte";

  /** The properties of the Sign-in screen. */
  interface Properties {
    /** The installation values (CON-43.1). */
    installation: InstallationDocument;
    /** The theme in use. */
    theme: Theme;
    /** The language, the notice and the act of the screen. */
    values: SignInValues;
  }

  const properties: Properties = $props();

  /** The address of the mark of Ceyx (`reference/ceyx-mark.svg`). */
  const MARK = new URL("./ceyx-mark.svg", import.meta.url).href;

  const catalog = new SwitchableCatalog(properties.values.language);
  provideCatalog(catalog);
  const notice = properties.values.notice;
  const countdown = new Countdown(notice?.kind === "too-many-attempts" ? notice.seconds : 0);
  const brand = $derived(brandOf(properties.installation, properties.theme));
  let viewportWidth = $state(globalThis.innerWidth);
  let announcement = $state("");

  $effect(() => {
    document.documentElement.lang = catalog.language;
  });

  onMount(() => {
    announcement = announcementOf(catalog, notice);
    return countdown.start();
  });
</script>

<svelte:window bind:innerWidth={viewportWidth} />

<div class="screen" data-width={widthOf(viewportWidth)} data-part="sign-in">
  <Backdrop />
  <header class="switch" {@attach markLanguages}>
    <span class="globe"><Icon name="globe" /></span>
    <SegmentedControl
      label="signin.language"
      options={SWITCH_OPTIONS}
      value={catalog.language}
      onChoose={(language) => {
        catalog.choose(language);
      }}
    />
  </header>
  <main class="place">
    <div class="stack">
      <SignInCard
        {brand}
        name={properties.installation.name}
        {notice}
        seconds={countdown.seconds}
        mark={MARK}
        onSignIn={properties.values.onSignIn}
      />
      {#if brand.kind === "logo"}
        <p class="signature" data-part="signature">
          <img class="signature-mark" src={MARK} alt="" />
          <span>{textIn(catalog, "frame.product_name")}</span>
        </p>
      {/if}
    </div>
  </main>
  <div class="live" role="status" aria-live="polite">{announcement}</div>
</div>

<style>
  .screen {
    position: relative;
    box-sizing: border-box;
    min-block-size: 100dvh;
    background-color: var(--color-surface-dimmed);
    font-family: var(--font-size-text-font-family);
  }

  :global([data-theme^="high-contrast"]) .screen {
    background-color: var(--color-surface);
  }

  @media (forced-colors: active) {
    .screen {
      background-color: var(--color-surface);
    }
  }

  .switch {
    display: flex;
    align-items: center;
    gap: var(--space-8);
    position: absolute;
    inset-block-start: var(--space-24);
    inset-inline-end: var(--space-24);
    z-index: var(--layer-1);
  }

  .screen[data-width="narrow"] .switch {
    inset-block-start: var(--space-12);
    inset-inline-end: var(--space-12);
  }

  .globe {
    display: inline-flex;
    color: var(--color-text-muted);
  }

  .switch :global(.label) {
    position: absolute;
    inline-size: var(--stroke-1);
    block-size: var(--stroke-1);
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  .place {
    position: relative;
    display: grid;
    place-items: center;
    box-sizing: border-box;
    min-block-size: 100dvh;
    padding-block-end: 10dvh;
  }

  .stack {
    position: relative;
    inline-size: min(var(--signin-card-width), 100% - 2 * var(--space-16));
  }

  .signature {
    position: absolute;
    inset-block-start: calc(100% + var(--space-24));
    inset-inline: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-8);
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-label-font-size);
    font-weight: var(--font-size-panel-title-font-weight);
    line-height: var(--font-size-label-line-height);
  }

  .signature-mark {
    inline-size: var(--icon-20);
    block-size: var(--icon-20);
  }

  .live {
    position: absolute;
    inline-size: var(--stroke-1);
    block-size: var(--stroke-1);
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>

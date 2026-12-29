<!--
  The Sign-in screen (NAV-13, NAV-21.14): the screen a person sees before signing in. From 1 024 px
  it has two halves: at the start side the hero, with the mark of Ceyx, `frame.product_name`, the
  `h2` `signin.panel` and a drawing of a dashboard; at the end side the language switch in its
  corner, the first stop of the keyboard (NAV-13.3, NAV-13.6), and the form in the middle. Under
  1 024 px the hero is a band on top with the mark and `frame.product_name`. The polite live region
  of the screen (NAV-6.9) announces the notice once. A choice of language draws the screen again in
  that language at once, and is never stored (NAV-13.3). While the screen leaves for the sign-in page,
  the mark of the hero moves in its place, and nothing is drawn over the screen (IDY-3.2).
-->
<script lang="ts">
  import { onMount, untrack } from "svelte";

  import {
    Light,
    PanelDrawing,
    SegmentedControl,
    provideCatalog,
    provideVoice,
    textIn,
    type LitRow,
  } from "../../base_components";
  import { widthOf, type Theme } from "../../design_layer";
  import type { InstallationDocument } from "../../server_client/calls/index";
  import { brandOf } from "../frame/brand";
  import Mark from "../frame/Mark.svelte";
  import { beginWait, type Wait } from "../notices";
  import type { Issuer } from "./address";
  import { SwitchableCatalog } from "./catalog.svelte";
  import { Countdown } from "./countdown.svelte";
  import { Announcer, LiveRegion } from "../announce";
  import { SWITCH_OPTIONS, markLanguages, titleOf } from "./screen";
  import type { SignInValues } from "./values";
  import SignInForm from "./SignInForm.svelte";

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

  const catalog = new SwitchableCatalog(untrack(() => properties.values.language));
  provideCatalog(catalog);
  const notice = untrack(() => properties.values.notice);
  const countdown = new Countdown(notice?.kind === "too-many-attempts" ? notice.seconds : 0);
  const brand = $derived(brandOf(properties.installation, properties.theme));
  let viewportWidth = $state(globalThis.innerWidth);
  let returns = $state(0);
  let isLeaving = $state(false);
  let leaving: Wait | undefined;
  /** The row of the choices that has the surface, which the light of the hero follows (REL-6.1). */
  let lit: LitRow | undefined = $state.raw();
  const width = $derived(widthOf(viewportWidth));
  const halves = $derived(width === "computer" || width === "wide");
  const announcer = new Announcer(() => undefined);
  provideVoice((said) => announcer.say(said));

  $effect(() => {
    document.documentElement.lang = catalog.language;
  });

  /** The browser brought back the page it kept as it left: no button is busy any more. */
  function onPageShow(event: PageTransitionEvent): void {
    if (event.persisted) {
      returns += 1;
      leaving?.stop();
    }
  }

  /** The drawing the mark of the hero moves with, asked for before it is shown. */
  const MOVING = new URL("../../icons/logo/ceyx-mark-moving-dark.svg", import.meta.url).href;

  /** Goes to the sign-in page, and waits for it: the mark of the hero says so (IDY-3.3). */
  function signIn(issuer?: Issuer): void {
    new Image().src = MOVING;
    const still = (): void => {
      isLeaving = false;
    };
    leaving = beginWait(properties.values.wait, () => {
      isLeaving = true;
      announcer.say("signin.leaving");
      return { leave: still, remove: still };
    });
    properties.values.onSignIn(issuer);
  }

  onMount(() => {
    if (notice !== undefined) {
      announcer.error("sign-in", titleOf(notice));
    }
    const stopCount = countdown.start();
    return () => {
      stopCount();
      leaving?.stop();
    };
  });
</script>

<svelte:window bind:innerWidth={viewportWidth} onpageshow={onPageShow} />

<div
  class="screen ceyx-page"
  data-width={width}
  data-halves={halves ? "" : undefined}
  data-part="sign-in"
>
  <div class="hero ceyx-hero" data-part="hero">
    <div class="product">
      <Mark surface="deep" size={halves ? 56 : 40} isMoving={isLeaving} />
      <p class="ceyx-heading">{textIn(catalog, "frame.product_name")}</p>
    </div>
    {#if halves}
      <h2 class="ceyx-hero-title">{textIn(catalog, "signin.panel")}</h2>
      <PanelDrawing />
      {#if (properties.installation.issuers ?? []).length > 0}
        <Light at={lit} place="hero" />
      {/if}
    {/if}
  </div>
  <div class="side">
    <header class="switch" {@attach markLanguages}>
      <SegmentedControl
        label="signin.language"
        labelLook="hidden"
        options={SWITCH_OPTIONS}
        value={catalog.language}
        onChoose={(language) => {
          catalog.choose(language);
        }}
      />
    </header>
    <main class="place">
      {#key returns}
        <SignInForm
          {brand}
          name={properties.installation.name}
          issuers={properties.installation.issuers ?? []}
          {notice}
          seconds={countdown.seconds}
          isBack={returns > 0}
          onLit={(row) => {
            lit = row;
          }}
          onSignIn={signIn}
        />
      {/key}
    </main>
  </div>
  <LiveRegion {announcer} />
</div>

<style>
  .screen {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: auto 1fr;
    min-block-size: 100dvh;
  }

  .screen[data-halves] {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    grid-template-rows: 1fr;
  }

  .hero {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: var(--space-32);
    padding: var(--space-16) var(--space-24);
  }

  .screen[data-halves] .hero {
    padding: var(--space-48);
  }

  .product {
    display: flex;
    align-items: center;
    gap: var(--space-12);
  }

  /* The light of the choices ends with its half, and never makes the page scroll (REL-6.1). */
  .side {
    display: flex;
    overflow: clip;
    flex-direction: column;
    padding: var(--space-24);
  }

  .screen[data-width="narrow"] .side {
    padding: var(--space-16);
  }

  .switch {
    display: flex;
    justify-content: flex-end;
  }

  .screen[data-width="narrow"] .switch {
    margin: calc(var(--space-4) * -1);
  }

  .place {
    display: grid;
    flex: 1;
    grid-template-columns: minmax(0, 1fr);
    place-items: center;
    padding-block: var(--space-32) calc(var(--space-48) + var(--space-32));
  }

  .screen:not([data-halves]) .place {
    place-items: start center;
    padding-block-start: var(--space-48);
  }
</style>

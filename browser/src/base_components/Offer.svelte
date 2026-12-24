<!--
  Offer (NAV-21.17): what the page could show now and does not until the person asks, such as what
  another person changed. It floats in the place of a Notice, with full rounded ends: an icon in a circle
  with the light of the hero, one line and the names it is about, the Button that shows it and
  `common.close`, which Escape presses too (NAV-10.2). A soft light stands behind it. It takes no focus,
  does not leave by itself, and moves as UXQ-5.1 says.
-->
<script lang="ts">
  import { Icon } from "../icons";
  import Button from "./Button.svelte";
  import IconButton from "./IconButton.svelte";
  import { lightMovement, riseMovement, turnMovement, wordsMovement } from "./movement/rise";
  import { catalogInUse, textIn, type Text } from "./texts";

  /** The properties of an offer. */
  interface Properties {
    /** What is offered, in one line. */
    message: Text;
    /** The names of what it is about, as people wrote them; none when they are not known. */
    names: readonly string[];
    /** The text of the Button that shows it. */
    act: Text;
    /** Shows it. */
    onTake: () => void;
    /** Closes the offer. */
    onClose: () => void;
  }

  const { message, names, act, onTake, onClose }: Properties = $props();

  const catalog = catalogInUse();
  const said = $derived(textIn(catalog, message));
  /** The names as a list of the language (ENG-3.17). */
  const list = $derived(
    new Intl.ListFormat(catalog.pluralLanguage, { type: "conjunction" }).format(names),
  );

  /** Escape closes the offer while the focus is in it, and nothing else. */
  function onKeyDown(event: KeyboardEvent): void {
    if (event.key === "Escape") {
      event.stopPropagation();
      onClose();
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions: Escape is the offer's own key (NAV-10.2) and its close button is the control -->
<div class="offer" data-component="offer" onkeydown={onKeyDown} use:riseMovement>
  <span class="light" aria-hidden="true" use:lightMovement></span>
  <div class="layer ceyx-layer">
    <span class="kind ceyx-lit">
      <span class="icon" use:turnMovement={said}><Icon name="refresh-cw" /></span>
    </span>
    <div class="words" use:wordsMovement={said}>
      <p class="message ceyx-strong">{said}</p>
      {#if names.length > 0}<p class="names ceyx-second">{list}</p>{/if}
    </div>
    <Button text={act} emphasis="primary" onActivate={onTake} />
    <IconButton text="common.close" icon="x" emphasis="quiet" tooltip="end" onActivate={onClose} />
  </div>
</div>

<style>
  /* Its light stays behind its layer, and over the page. */
  .offer {
    position: relative;
    isolation: isolate;
  }

  .layer {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    padding: var(--space-8);
    border-radius: var(--radius-full);
  }

  /* Its controls follow its ends. */
  .layer :global(.ceyx-control) {
    border-radius: var(--radius-full);
  }

  .kind {
    display: grid;
    flex: none;
    place-items: center;
    inline-size: calc(var(--space-32) + var(--space-12));
    block-size: calc(var(--space-32) + var(--space-12));
    border-radius: var(--radius-full);
  }

  .icon {
    display: inline-flex;
  }

  .words {
    flex: 1;
    min-inline-size: 0;
    padding-inline: var(--space-8);
  }

  .words > p {
    margin: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* On a phone its count has one line in every language of Ceyx. */
  :global([data-place="bottom"]) .layer {
    gap: var(--space-2);
    padding-inline-end: var(--space-4);
  }

  :global([data-place="bottom"]) .layer > :global(.ceyx-control[data-emphasis="primary"]) {
    padding-inline: var(--space-12);
  }

  :global([data-place="bottom"]) .message {
    font-size: var(--font-size-table-value-font-size);
  }

  .light {
    position: absolute;
    z-index: -1;
    inset-block: calc((var(--space-48) + var(--space-8)) * -1);
    inset-inline: calc((var(--space-48) + var(--space-24)) * -1);
    pointer-events: none;
  }

  /* It ends so slowly that it shows no edge. */
  .light::before {
    content: "";
    position: absolute;
    inset: 0;
    background-image: radial-gradient(
      closest-side,
      var(--color-hero-glow) 30%,
      color-mix(in srgb, var(--color-hero-glow) 40%, transparent) 64%,
      color-mix(in srgb, var(--color-hero-glow) 10%, transparent) 85%,
      transparent
    );
    opacity: 0.3;
  }

  :global([data-theme="dark"]) .light::before {
    opacity: 0.55;
  }

  :global([data-theme^="high-contrast"]) .light {
    display: none;
  }

  @media (forced-colors: active) {
    .light {
      display: none;
    }
  }
</style>

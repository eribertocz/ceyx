<!--
  The gallery (UXQ-3.1): the sheet of each type of panel, drawn with the application's own code, under
  a scene of a dashboard. It is a page for who builds and approves the application, opened with the
  previews (CIN-3.6) and by the image tests, and never in a release. The names of the parts of a sheet
  are the names of their images, and not texts of the application.
-->
<script lang="ts">
  import { untrack } from "svelte";

  import { provideCatalog, provideVoice, textIn } from "../src/base_components";
  import { THEMES } from "../src/design_layer";
  import { LANGUAGES, catalogOf } from "../src/texts";
  import { withAsked, type GalleryAddress } from "./address";
  import { SCENE_STATES, scenePanels, type SceneData, type SceneState } from "./scene";
  import Scene from "./Scene.svelte";
  import { SHEETS, inventedFigure } from "./sheets";
  import SheetSection from "./SheetSection.svelte";

  /** The properties of the gallery. */
  interface Properties {
    /** What its address asks for. */
    address: GalleryAddress;
    /** Opens the gallery with another query. */
    onOpen: (query: string) => void;
    /** The query of its address. */
    query: string;
  }

  const { address, onOpen, query }: Properties = $props();

  const catalog = untrack(() => catalogOf(address.language));
  provideCatalog(catalog);
  let said = $state("");
  provideVoice((text) => (said = textIn(catalog, text)));

  const maker = $derived({ figure: inventedFigure, language: address.language });
  const sections = $derived(
    Object.values(SHEETS)
      .flatMap((sheet) => sheet(maker))
      .filter(({ name }) => address.section === undefined || address.section === name),
  );
  const hasScene = $derived(address.section === undefined || address.section === "scene");

  let chosen: SceneState = $state("ready");
  let data: SceneData = $state("shop");
  let act = $state("");
  const panels = $derived(scenePanels(maker, chosen, data));
</script>

{#snippet choice(
  label: string,
  value: string,
  options: readonly string[],
  onChoose: (value: string) => void,
)}
  <label class="choice">
    <span class="ceyx-label">{label}</span>
    <select {value} onchange={(event) => onChoose(event.currentTarget.value)}>
      {#each options as option (option)}<option value={option}>{option}</option>{/each}
    </select>
  </label>
{/snippet}

<main class="ceyx-page" data-plain={address.isPlain ? "" : undefined}>
  {#if !address.isPlain}
    <header class="tools ceyx-panel">
      <h1 class="ceyx-title">Ceyx</h1>
      {@render choice(textIn(catalog, "preferences.theme"), address.theme, THEMES, (theme) =>
        onOpen(withAsked(query, "theme", theme)),
      )}
      {@render choice(
        textIn(catalog, "preferences.language"),
        address.language,
        LANGUAGES,
        (language) => onOpen(withAsked(query, "language", language)),
      )}
      {#if hasScene}
        {@render choice("state", chosen, SCENE_STATES, (next) => {
          chosen = SCENE_STATES.find((known) => known === next) ?? "ready";
        })}
        {@render choice("data", data, ["shop", "town"], (next) => {
          data = next === "town" ? "town" : "shop";
        })}
      {/if}
    </header>
  {/if}
  {#if hasScene}
    <Scene {panels} formats={address.formats} onDone={() => (chosen = "ready")} />
  {/if}
  {#each sections as section (section.name)}
    <SheetSection {section} formats={address.formats} onAct={(name) => (act = name)} />
  {/each}
  <div class="ceyx-hidden" aria-live="polite" data-testid="said">{said}</div>
  <output class="ceyx-hidden" data-testid="act">{act}</output>
</main>

<style>
  main {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-32);
    box-sizing: border-box;
    min-block-size: 100dvb;
    max-inline-size: calc(var(--breakpoint-wide) - var(--space-48));
    margin-inline: auto;
    padding: var(--space-24);
  }

  main[data-plain] {
    max-inline-size: none;
    padding: var(--space-16);
  }

  .tools {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--space-12) var(--space-24);
    padding: var(--space-16);
  }

  .tools > h1 {
    margin-inline-end: auto;
  }

  .choice {
    display: grid;
    gap: var(--space-4);
  }

  .choice > select {
    min-block-size: var(--row-comfortable);
    padding-inline: var(--space-8);
    border: var(--stroke-1) solid var(--color-border-control);
    border-radius: var(--radius-control);
    background-color: var(--color-surface);
    color: var(--color-text);
    font: inherit;
  }

  @media (max-width: 639px) {
    main {
      gap: var(--space-24);
      padding: var(--space-16);
    }
  }
</style>

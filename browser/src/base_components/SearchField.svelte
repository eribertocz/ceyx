<!--
  Search field (DSG-10.3): finding by text (CON-16.5). A `searchbox` inside a `search` landmark,
  named by its label. It searches when Enter is pressed, never on each key, so that a search is
  one request (ADM-5.1); a screen may also hear what is typed (NAV-21.4). Escape clears it, and a second Escape leaves it. Its states: hover
  (`surface-sunken` behind it), focus (the ring of DSG-5.5), and loading while a search runs
  (`aria-busy`, a skeleton in place of its icon), when Enter searches nothing more. It may hold
  the text of the search shown, and tell the screen when Escape cleared it (NAV-17.3).
-->
<script lang="ts">
  import { Icon } from "../icons";
  import { catalogInUse, textIn, type Text } from "./texts";

  /** The properties of a search field. */
  interface Properties {
    /** The label of the field, which is its name. */
    label: Text;
    /** What is done when Enter is pressed, with the text typed. */
    onSearch: (text: string) => void;
    /** Whether a search is running. */
    loading?: boolean;
    /** The text it holds when it is drawn, and again whenever this changes. */
    value?: string;
    /** What is done once Escape cleared it. */
    onClear?: () => void;
    /** What is done as it is typed in. */
    onInput?: ((text: string) => void) | undefined;
    /**
     * How it is drawn: in a form, under its label; or on a page, a bar or a hero, wide, with its
     * label inside while it is empty.
     */
    look?: "form" | "page" | "hero";
  }

  const {
    label,
    onSearch,
    loading = false,
    value = "",
    onClear,
    onInput,
    look = "form",
  }: Properties = $props();

  const catalog = catalogInUse();
  const id = $props.id();
  let text = $state("");
  let input: HTMLInputElement | undefined = $state();

  $effect.pre(() => {
    text = value;
  });

  function onKeyDown(event: KeyboardEvent): void {
    if (event.key === "Enter") {
      event.preventDefault();
      if (!loading) {
        onSearch(text);
      }
      return;
    }
    if (event.key !== "Escape") {
      return;
    }
    event.preventDefault();
    event.stopPropagation();
    if (text !== "") {
      text = "";
      onClear?.();
      return;
    }
    if (event.currentTarget instanceof HTMLElement) {
      event.currentTarget.blur();
    }
  }
</script>

<div class="ceyx-search" data-component="search-field" data-look={look} role="search">
  <label class={look === "form" ? "ceyx-label" : "ceyx-hidden"} for={id}>
    {textIn(catalog, label)}
  </label>
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions: a press beside the text goes to the field, which has its own keys -->
  <span
    class="ceyx-control ceyx-field"
    data-look={look === "form" ? undefined : "page"}
    data-size={look === "hero" ? "large" : undefined}
    onclick={() => input?.focus()}
  >
    {#if loading}
      <span class="ceyx-skeleton waiting"></span>
    {:else}
      <Icon name="search" />
    {/if}
    <input
      {id}
      type="search"
      bind:this={input}
      bind:value={text}
      placeholder={look === "form" ? undefined : textIn(catalog, label)}
      autocomplete="off"
      oninput={() => onInput?.(text)}
      aria-busy={loading ? "true" : undefined}
      onkeydown={onKeyDown}
    />
  </span>
</div>

<style>
  .ceyx-search {
    display: inline-flex;
    flex-direction: column;
    gap: var(--space-4);
    min-inline-size: 0;
  }

  .ceyx-search:not([data-look="form"]) {
    display: flex;
  }

  input {
    flex: auto;
    min-inline-size: 0;
    block-size: 100%;
    margin: 0;
    padding: 0;
    border: 0;
    background-color: transparent;
    color: inherit;
    font: inherit;
    text-overflow: ellipsis;
    appearance: none;
  }

  input:focus-visible {
    outline: none;
  }

  input::-webkit-search-cancel-button {
    appearance: none;
  }

  .waiting {
    flex: none;
    inline-size: var(--icon-20);
    block-size: var(--icon-20);
  }
</style>

<!--
  Search field (DSG-10.3): finding by text (CON-16.5). A `searchbox` inside a `search` landmark,
  named by its label. It searches when Enter is pressed, never on each key, so that a search is
  one request (ADM-5.1); Escape clears it, and a second Escape leaves it. Its states: hover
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
  }

  const { label, onSearch, loading = false, value = "", onClear }: Properties = $props();

  const catalog = catalogInUse();
  const id = $props.id();
  let text = $state("");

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

<div class="ceyx-search" data-component="search-field" role="search">
  <label class="label" for={id}>{textIn(catalog, label)}</label>
  <span class="ceyx-control field">
    {#if loading}
      <span class="skeleton"></span>
    {:else}
      <Icon name="search" />
    {/if}
    <input
      {id}
      type="search"
      bind:value={text}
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

  .label {
    font-size: var(--font-size-label-font-size);
    font-weight: var(--font-size-label-font-weight);
    line-height: var(--font-size-label-line-height);
  }

  .field {
    justify-content: flex-start;
    cursor: text;
  }

  .field:focus-within {
    outline: var(--stroke-focus) solid var(--color-focus);
    outline-offset: var(--stroke-focus-offset);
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
    appearance: none;
  }

  input:focus-visible {
    outline: none;
  }

  input::-webkit-search-cancel-button {
    appearance: none;
  }

  .skeleton {
    flex: none;
    inline-size: var(--icon-20);
    block-size: var(--icon-20);
    border-radius: var(--radius-mark);
    background-color: var(--color-skeleton);
  }

  @media (forced-colors: active) {
    .field:focus-within {
      outline-color: Highlight;
    }

    .skeleton {
      background-color: GrayText;
    }
  }
</style>

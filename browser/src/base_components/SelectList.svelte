<!--
  The list of a Select (DSG-10.3) and what moves in it: a `listbox` of `option`, the chosen one with a
  check mark, beside the trigger that `Select.svelte` draws. It is a chunk of its own, made when the
  Select is reached.
-->
<script lang="ts">
  import { Select, createListCollection, useSelect } from "@ark-ui/svelte";
  import { onMount } from "svelte";

  import { afterPaint } from "./after_paint.svelte";
  import type { SelectItem, SelectMachine } from "./select";
  import SelectOptions from "./SelectOptions.svelte";

  /** The properties of the list. */
  interface Properties {
    /** What the identifiers of the Select start with. */
    id: string;
    /** What the list stands beside. */
    place: HTMLElement | null;
    /** The options, in their order. */
    items: readonly SelectItem[];
    /** The value chosen. */
    value: string;
    /** Whether the Select cannot be used now. */
    disabled: boolean;
    /** What is done when another value is chosen. */
    onChoose: (value: string) => void;
    /** Told the machine once it is there. */
    onReady: (machine: SelectMachine) => void;
  }

  const { id, place, items, value, disabled, onChoose, onReady }: Properties = $props();

  const collection = $derived(createListCollection({ items }));
  const select = useSelect(() => ({
    collection,
    disabled,
    value: [value],
    ids: { label: `${id}-label`, trigger: `${id}-trigger`, content: `${id}-list` },
    positioning: {
      placement: "bottom-start",
      gutter: 4,
      getAnchorElement: () => place,
    },
    onValueChange: (details) => {
      const [chosen] = details.value;
      if (chosen !== undefined) {
        onChoose(chosen);
      }
    },
  }));

  /** Whether the list is made: hidden, a task after the machine and one before it opens (PRF-3.26). */
  let isMade = $state(false);

  onMount(() =>
    afterPaint(() => {
      isMade = true;
    }),
  );
</script>

<Select.RootProvider value={select} class="made">
  {#if isMade}
    <Select.Positioner style="min-width: var(--reference-width)">
      <Select.Content class="ceyx-layer ceyx-grows list">
        <SelectOptions {items} {value} onMade={() => onReady(select)} />
      </Select.Content>
    </Select.Positioner>
  {/if}
</Select.RootProvider>

<style>
  /* It only holds the list, which floats: it takes no room under the trigger. */
  :global([data-component="select"] .made) {
    display: contents;
  }
</style>

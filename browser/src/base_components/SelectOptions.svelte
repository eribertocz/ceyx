<!--
  The options in the list of a Select, made in short tasks (PRF-3.26): first those of the window of the
  list, up to the chosen one, before it opens, and the others while nothing moves (UXQ-5.3).
-->
<script lang="ts">
  import { Select } from "@ark-ui/svelte";
  import { untrack } from "svelte";

  import { Icon } from "../icons";
  import { afterMovement, afterPaint, isLaidOut } from "./after_paint.svelte";
  import type { SelectItem } from "./select";

  /** The most options made in one task. */
  const OPTIONS_AT_ONCE = 8;

  /** The properties of the options. */
  interface Properties {
    /** The options, in their order. */
    items: readonly SelectItem[];
    /** The value chosen. */
    value: string;
    /** Told once the options up to the chosen one are made: the list may open. */
    onMade: () => void;
  }

  const { items, value, onMade }: Properties = $props();

  let made = $state(isLaidOut() ? OPTIONS_AT_ONCE : Infinity);
  /** The options the list opens with: the chosen one is among them. */
  const first = untrack(() => items.findIndex((item) => item.value === value) + 1);
  const canOpen = $derived(made >= first);

  $effect(() => {
    if (canOpen) {
      untrack(onMade);
    }
  });

  $effect(() => {
    if (made >= items.length) {
      return undefined;
    }
    const draw = (): void => {
      made += OPTIONS_AT_ONCE;
    };
    let cancel = afterPaint(() => {
      if (canOpen) {
        cancel = afterMovement(draw);
      } else {
        draw();
      }
    });
    return () => {
      cancel();
    };
  });
</script>

{#each items.slice(0, made) as item (item.value)}
  <Select.Item class="ceyx-option" {item}>
    <Select.ItemText>{item.label}</Select.ItemText>
    <Select.ItemIndicator><Icon name="check" /></Select.ItemIndicator>
  </Select.Item>
{/each}

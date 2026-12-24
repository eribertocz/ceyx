<!--
  The options in the list of a Select, made when the list first opens. A long list is made in short
  tasks (PRF-3.26): first those of the window of the list, up to the chosen one, and the others once
  the list has opened (UXQ-5.3).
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
  }

  const { items, value }: Properties = $props();

  let made = $state(untrack(firstMade));

  /** How many options are made at first: the chosen one is among them. */
  function firstMade(): number {
    const chosen = items.findIndex((item) => item.value === value);
    return isLaidOut() ? Math.max(OPTIONS_AT_ONCE, chosen + 1) : Infinity;
  }

  $effect(() => {
    if (made >= items.length) {
      return undefined;
    }
    const next = made + OPTIONS_AT_ONCE;
    let cancel = afterPaint(() => {
      cancel = afterMovement(() => {
        made = next;
      });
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

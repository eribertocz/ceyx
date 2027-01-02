<!--
  The head of a card (KPI-1.6, KPI-1.12, KPI-1.14, KPI-1.23): its title with its icon, its
  description, its value with the icon of its status, and what is read after its sentence.
-->
<script lang="ts">
  import type { MenuEntry } from "../../../base_components/menu";
  import type { Writing } from "../../../design_layer";
  import { Icon } from "../../../icons";
  import MissingPart from "../../panel/MissingPart.svelte";
  import type { KpiFigure } from "./card";
  import type { Slot, ValueSize } from "./fit";
  import KpiValue from "./KpiValue.svelte";
  import type { ReadCard } from "./sentence";
  import type { ShownCard } from "./shown";

  /** The properties of the parts. */
  interface Properties {
    /** How it is read. */
    read: ReadCard;
    /** The figure of its value, for the copy. */
    source: KpiFigure | undefined;
    /** What describes its value. */
    describedBy: string | undefined;
    /** The size of its value. */
    size: ValueSize;
    /** Whether its value is in its short form. */
    isShort: boolean;
    /** Whether the unit of its value goes under it. */
    isTight: boolean;
    /** Whether its description is on the card, and not only in its detail window. */
    showsDescription: boolean;
    /** Whether its title has its icon. */
    hasIcon: boolean;
    /** Whether the icon of its status stands beside its value. */
    hasStatusIcon: boolean;
    /** Whether a name of it is cut. */
    isCut: boolean;
    /** The other acts of the menu of its value. */
    acts: readonly MenuEntry[];
    /** Does an act of that menu. */
    onAct: (value: string) => void;
    /** What the card says. */
    card: ShownCard;
    /** Whether a part of it is in the page. */
    has: (slot: Slot) => boolean;
    /** Asks again for what failed. */
    onRetry: () => void;
    /** How its figures are written. */
    writing: Writing;
  }

  const {
    card,
    has,
    onRetry,
    writing,
    read,
    source,
    describedBy,
    size,
    isShort,
    isTight,
    showsDescription,
    hasIcon,
    hasStatusIcon,
    isCut,
    acts,
    onAct,
  }: Properties = $props();
</script>

{#if has("title")}
  <div class="kpi-card-slot kpi-card-title" data-slot="title" aria-hidden="true">
    {#if card.icon !== undefined && hasIcon}
      <Icon name={card.icon} size={16} />
    {/if}
    <span
      class="kpi-card-name"
      data-may-cut
      data-exact={isCut || (card.description !== undefined && !showsDescription) ? "" : undefined}
    >
      <bdi dir="auto">{card.title}</bdi>
    </span>
  </div>
{/if}
{#if card.description !== undefined && showsDescription && has("description")}
  <p class="kpi-card-slot kpi-card-description" data-slot="description" aria-hidden="true">
    <bdi dir="auto">{card.description}</bdi>
  </p>
{/if}
<div class="kpi-card-value" data-slot="value">
  {#if card.value.kind === "missing"}
    <span class="ceyx-hidden">{read.sentence}</span>
    <MissingPart part="panel.part.value" failure={card.value.failure} {onRetry} />
  {:else}
    <KpiValue
      value={card.value}
      {source}
      sentence={read.sentence}
      {describedBy}
      {size}
      {isShort}
      {isTight}
      {acts}
      {onAct}
      {writing}
    />
  {/if}
  {#if card.status !== undefined && hasStatusIcon}
    <span class="kpi-card-status" data-status={card.status.status} aria-hidden="true">
      <Icon name={card.status.icon} />
    </span>
  {/if}
</div>
<div class="ceyx-hidden">
  {#each read.after as text, index (index)}<p>{text}</p>{/each}
</div>

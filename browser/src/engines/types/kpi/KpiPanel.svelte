<!--
  A panel of the type (KPI-1.13): one card, or the cards of a grid, in one of the eight states of a
  panel and no other (KPI-1.18). It asks nothing: it is given its data, and draws it.
-->
<script lang="ts">
  import { catalogInUse } from "../../../base_components";
  import type { MenuEntry } from "../../../base_components/menu";
  import type { PanelActs, PanelState } from "../../../chart_format";
  import { Writing } from "../../../design_layer";
  import PanelFrame from "../../panel/PanelFrame.svelte";
  import type { KpiData } from "./card";
  import KpiCards from "./KpiCards.svelte";
  import KpiSkeleton from "./KpiSkeleton.svelte";
  import { DEFAULT_OPTIONS, type KpiOptions } from "./options";
  import { momentOf } from "./shown";

  /** The properties of a panel of the type. */
  interface Properties {
    /** Its state, with its data. */
    state: PanelState<KpiData>;
    /** Its title, which names it while it has no data. */
    title: string;
    /** The options its author touched. */
    options?: Partial<KpiOptions>;
    /** The locale of the person's formats (DSG-4.12). */
    formats: string;
    /** What a person does on it, by its state. */
    acts: PanelActs;
    /** The acts of the menu of a value, beside "Copy value". */
    menu?: readonly MenuEntry[];
    /** Does the act named `value` of the menu of the card `card`. */
    onAct?: (value: string, card: string) => void;
  }

  const {
    state: now,
    title,
    options = {},
    formats,
    acts,
    menu = [],
    onAct = () => undefined,
  }: Properties = $props();

  const catalog = catalogInUse();
  const writing = $derived(new Writing(catalog, formats));
  const used: KpiOptions = $derived({ ...DEFAULT_OPTIONS, ...options });

  /** The moment of the data, which the mark of figures that are not current says. */
  const dataAsOf = $derived(
    now.kind === "not_current" ? momentOf(now.data.cards[0], writing) : undefined,
  );

  /** `count` as a message takes it. */
  function countOf(count: number) {
    return { count, shown: writing.numbers().format(count) };
  }
</script>

<PanelFrame background={used.background} state={now} {title} {dataAsOf} {acts} {countOf}>
  {#snippet figures(data, room)}
    <KpiCards {data} {room} options={used} {menu} {onAct} onRetry={acts.onRetry} {writing} />
  {/snippet}
  {#snippet skeleton(sizeClass)}
    <KpiSkeleton {sizeClass} background={used.background} />
  {/snippet}
</PanelFrame>

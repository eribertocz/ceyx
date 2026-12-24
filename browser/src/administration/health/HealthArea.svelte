<!--
  The area Health of Administration (NAV-15.8, NAV-15.9, ADM-3.12): the line
  that sums it up, with the Button `admin.health.refresh` (NAV-21.12), and the cards, in this order: the identity provider, storage, the servers
  alive, the feeds, the index, the damage found and the limits of use. It is read when the area opens
  and by the Button, never by itself. While it is first read, each card is its title over a
  skeleton of its shape, and the cards read take their place whole; a read that fails is the Error state in the place of the cards.
-->
<script lang="ts">
  import { onMount, untrack } from "svelte";

  import { Card, ErrorState } from "../../base_components";
  import { widthOf } from "../../design_layer";
  import AreaHead from "../areas/AreaHead.svelte";
  import type { AdministrationPorts } from "../areas/ports";
  import DamageFound from "./DamageFound.svelte";
  import Lines from "./Lines.svelte";
  import Providers from "./Providers.svelte";
  import { HealthReading } from "./reading.svelte";
  import Servers from "./Servers.svelte";
  import State from "./State.svelte";
  import Summary from "./Summary.svelte";
  import Waiting from "./Waiting.svelte";
  import {
    CARD_ICONS,
    CARD_TITLES,
    HEALTH_CARDS,
    linesOf,
    providersOf,
    stateOf,
    type HealthCard,
  } from "./view";

  /** The properties of the area Health. */
  interface Properties {
    /** What the area is drawn with. */
    ports: AdministrationPorts;
  }

  const properties: Properties = $props();

  const formats = $derived(properties.ports.formats);
  const reading = untrack(() => new HealthReading(properties.ports.calls, properties.ports.now));
  let viewportWidth = $state(globalThis.innerWidth);
  const narrow = $derived(widthOf(viewportWidth) === "narrow");
  const health = $derived(reading.health);
  /** The cards that take the whole width: those with a list, and the one left alone after it. */
  const wide: readonly HealthCard[] = $derived(
    (health?.damage.length ?? 0) > 0 ? ["servers", "damage", "limits"] : ["servers"],
  );

  onMount(() => {
    void reading.load();
  });
</script>

<svelte:window bind:innerWidth={viewportWidth} />

<div class="ceyx-screen">
  <AreaHead area="health" />
  {#if reading.failure !== undefined}
    <ErrorState
      cause={reading.failure.cause}
      requestId={reading.failure.requestId}
      onRetry={() => void reading.load()}
    />
  {:else}
    <Summary {reading} {formats} />
    <div class="cards" data-narrow={narrow ? "" : undefined} aria-busy={health === undefined}>
      {#key health === undefined}
        {#each HEALTH_CARDS as card (card)}
          <div class="place" class:whole={wide.includes(card)} data-card={card}>
            <Card title={CARD_TITLES[card]} level={3} icon={CARD_ICONS[card]}>
              {#snippet state()}
                {@const shown = health === undefined ? undefined : stateOf(health, card)}
                {#if shown !== undefined}<State state={shown} />{/if}
              {/snippet}
              {#if health === undefined}
                <Waiting {card} />
              {:else if card === "servers"}
                <Servers {health} {narrow} {formats} />
              {:else if card === "damage"}
                <DamageFound {health} {narrow} {formats} />
              {:else if card === "identity_provider" && providersOf(health).length > 0}
                <Providers providers={providersOf(health)} {formats} />
              {:else}
                <Lines lines={linesOf(health, formats)[card]} />
              {/if}
            </Card>
          </div>
        {/each}
      {/key}
    </div>
  {/if}
</div>

<style>
  .cards {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-24);
  }

  .cards[data-narrow] {
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-16);
  }

  .place {
    display: grid;
    min-inline-size: 0;
  }

  .whole {
    grid-column: 1 / -1;
  }
</style>

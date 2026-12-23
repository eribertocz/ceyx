<!--
  The area Health of Administration (NAV-15.8, NAV-15.9, ADM-3.12): the Button
  `admin.health.refresh` and the cards, in this order: the identity provider, storage, the servers
  alive, the feeds, the index, the damage found and the limits of use. It is read when the area opens
  and by the Button, never by itself. While it is first read, each card is its title over a
  skeleton; a read that fails is the Error state in the place of the cards.
-->
<script lang="ts">
  import { onMount, untrack } from "svelte";

  import { Button, Card, ErrorState } from "../../base_components";
  import { widthOf } from "../../design_layer";
  import type { FolderPorts } from "../folders/ports";
  import DamageFound from "./DamageFound.svelte";
  import Lines from "./Lines.svelte";
  import { HealthReading } from "./reading.svelte";
  import Servers from "./Servers.svelte";
  import State from "./State.svelte";
  import { linesOf, providerState, storageState } from "./view";

  /** The cards, in their order; those with a list take the whole width. */
  const CARDS = [
    { card: "identity_provider", text: "admin.health.identity_provider" },
    { card: "storage", text: "admin.health.storage" },
    { card: "servers", text: "admin.health.servers" },
    { card: "feeds", text: "admin.health.feeds" },
    { card: "index", text: "admin.health.index" },
    { card: "damage", text: "admin.health.damage" },
    { card: "limits", text: "admin.health.limits" },
  ] as const;

  /** The properties of the area Health. */
  interface Properties {
    /** What the area is drawn with. */
    ports: FolderPorts;
  }

  const properties: Properties = $props();

  const formats = $derived(properties.ports.formats);
  const reading = new HealthReading(untrack(() => properties.ports.calls));
  let viewportWidth = $state(globalThis.innerWidth);
  const narrow = $derived(widthOf(viewportWidth) === "narrow");
  const health = $derived(reading.health);

  onMount(() => {
    void reading.load();
  });
</script>

<svelte:window bind:innerWidth={viewportWidth} />

<div class="area">
  <span class="toolbar">
    <Button
      text="admin.health.refresh"
      status={reading.reading ? "loading" : "enabled"}
      onActivate={() => void reading.load()}
    />
  </span>
  {#if reading.failure !== undefined}
    <ErrorState
      cause={reading.failure.cause}
      requestId={reading.failure.requestId}
      onRetry={() => void reading.load()}
    />
  {:else}
    <div class="cards" data-narrow={narrow ? "" : undefined} aria-busy={health === undefined}>
      {#each CARDS as { card, text } (card)}
        <div class="place" data-card={card}>
          <Card title={text} level={3}>
            {#if health === undefined}
              <span class="skeleton"></span>
            {:else if card === "servers"}
              <Servers {health} {narrow} {formats} />
            {:else if card === "damage"}
              <DamageFound {health} {narrow} {formats} />
            {:else}
              {#if card === "identity_provider"}
                <State state={providerState(health)} />
              {:else if card === "storage"}
                <State state={storageState(health)} />
              {/if}
              <Lines lines={linesOf(health, formats)[card]} />
            {/if}
          </Card>
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .area {
    display: flex;
    flex-direction: column;
    gap: var(--space-16);
    min-inline-size: 0;
  }

  .toolbar {
    display: flex;
  }

  .cards {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-16);
  }

  .cards[data-narrow] {
    grid-template-columns: minmax(0, 1fr);
  }

  .place {
    display: grid;
    min-inline-size: 0;
  }

  .place[data-card="servers"],
  .place[data-card="damage"] {
    grid-column: 1 / -1;
  }

  .skeleton {
    block-size: var(--space-48);
    border-radius: var(--radius-mark);
    background-color: var(--color-skeleton);
  }

  @media (forced-colors: active) {
    .skeleton {
      background-color: GrayText;
    }
  }
</style>

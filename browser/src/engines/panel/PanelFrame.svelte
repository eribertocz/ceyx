<!--
  A panel in one of its eight states (DSH-6.11), the same for every type (UXQ-3.6): its surface, the
  skeleton of a first load, the line of a new answer that is awaited, the mark of figures that are not
  current, and what it says when there is nothing to draw. The type draws its figures in the room that
  is left, whose box it is given. The size of a panel never changes between states (DSH-6.5).
-->
<script lang="ts" generics="Data">
  import type { Snippet } from "svelte";

  import { Button, IconButton, Identifier, catalogInUse, textIn } from "../../base_components";
  import { afterMovement } from "../../base_components/after_paint.svelte";
  import { whenResized } from "../../base_components/resized";
  import type { AppliedFilter, PanelActs, PanelState } from "../../chart_format";
  import { FIGURE_ICONS, iconAddress, readyIcons } from "../../icons";
  import type { TextKey } from "../../texts";
  import { saidOf } from "./failure";
  import PanelBand from "./PanelBand.svelte";
  import PanelMessage from "./PanelMessage.svelte";
  import { isSameBox, sizeClassOf, type Box, type Room, type SizeClass } from "./size_class";

  /** The properties of a panel. */
  interface Properties {
    /** Its state. */
    state: PanelState<Data>;
    /** The surface its author chose for it (KPI-2.2); only its figures, or their shape, have it. */
    background?: "plain" | "highlighted";
    /** Its title, which names it while it has no figures. */
    title: string;
    /** The moment of its data, written, when it is known. */
    dataAsOf?: string | undefined;
    /** What a person does on it. */
    acts: PanelActs;
    /** How a number of seconds is written. */
    countOf: (count: number) => { readonly count: number; readonly shown: string };
    /** Its figures. */
    figures: Snippet<[data: Data, room: Room]>;
    /** The shape of its figures while they are awaited. */
    skeleton: Snippet<[sizeClass: SizeClass]>;
  }

  const {
    state: now,
    background = "plain",
    title,
    dataAsOf,
    acts,
    countOf,
    figures,
    skeleton,
  }: Properties = $props();

  const catalog = catalogInUse();
  let panel: HTMLElement | undefined = $state.raw();
  let body: HTMLElement | undefined = $state.raw();
  let whole: Box = $state.raw({ width: 0, height: 0 });
  let box: Box = $state.raw({ width: 0, height: 0 });
  const sizeClass = $derived(sizeClassOf(whole));
  const data = $derived("data" in now ? now.data : undefined);
  const isDeep = $derived(
    background === "highlighted" && (data !== undefined || now.kind === "first_load"),
  );
  const waited = $derived("waitedSeconds" in now ? now.waitedSeconds : undefined);

  /** The box of `element`. */
  function boxOf(element: HTMLElement | undefined): Box {
    return { width: element?.clientWidth ?? 0, height: element?.clientHeight ?? 0 };
  }

  $effect(() => {
    // A panel that has no room now, as one of a hidden tab, keeps what it drew for its last one.
    const measure = (): void => {
      if (boxOf(body).width === 0) {
        return;
      }
      const next = { width: panel?.offsetWidth ?? 0, height: panel?.offsetHeight ?? 0 };
      whole = isSameBox(whole, next) ? whole : next;
      const room = boxOf(body);
      box = isSameBox(box, room) ? box : room;
    };
    measure();
    return whenResized(
      [panel, body].filter((element) => element !== undefined),
      measure,
    );
  });

  // The icons of the figures are read before the figures come, so that drawing one waits for no file.
  // They are the same for every panel: the first one of the page reads them for all.
  $effect(() =>
    document.querySelector("[data-panel-state]") === panel
      ? readyIcons(afterMovement, FIGURE_ICONS.map(iconAddress))
      : undefined,
  );

  /** The text of each reason why figures are not current (DSH-7.4). */
  const REASONS = {
    publication_gone: "panel.not_current.publication_gone",
    model_changed: "panel.not_current.model_changed",
    past_only: "panel.not_current.past_only",
  } as const satisfies Record<string, TextKey>;

  /** The one way out of no results: the last filter that was put. */
  function lastOf(filters: readonly AppliedFilter[]): AppliedFilter | undefined {
    return filters.at(-1);
  }
</script>

<div class="place">
  <div
    class="panel ceyx-panel"
    data-panel-state={now.kind}
    data-size-class={sizeClass}
    data-surface={isDeep ? "deep" : undefined}
    aria-busy={now.kind === "first_load" || now.kind === "updating" ? "true" : undefined}
    bind:this={panel}
  >
    {#if now.kind === "updating"}
      <span class="progress ceyx-advances" data-part="progress"></span>
      <span class="ceyx-hidden">{textIn(catalog, "panel.updating")}</span>
    {/if}
    {#if now.kind === "not_current"}
      <PanelBand
        icon="clock"
        tone="warning"
        title={textIn(catalog, "panel.not_current")}
        text={dataAsOf}
        detail={textIn(catalog, REASONS[now.reason])}
      >
        <IconButton
          text="panel.update"
          icon="refresh-cw"
          emphasis="quiet"
          tooltip="end"
          onActivate={acts.onUpdate}
        />
      </PanelBand>
    {:else if waited !== undefined}
      <PanelBand
        icon="clock"
        title={textIn(catalog, { key: "panel.waited", arguments: { count: countOf(waited) } })}
      >
        <IconButton
          text="panel.cancel"
          icon="x"
          emphasis="quiet"
          tooltip="end"
          onActivate={acts.onCancel}
        />
      </PanelBand>
    {/if}
    <div class="body" bind:this={body}>
      {#if now.kind === "first_load"}
        <span class="ceyx-hidden">
          {textIn(catalog, { key: "panel.loading", arguments: { title } })}
        </span>
        {@render skeleton(sizeClass)}
      {:else if now.kind === "no_results"}
        {@const filter = lastOf(now.filters)}
        <PanelMessage
          icon="funnel"
          title={now.text ??
            textIn(catalog, filter === undefined ? "panel.no_results.none" : "panel.no_results")}
        >
          {#if now.filters.length > 0}
            <ul class="filters">
              {#each now.filters as { id, name, value } (id)}
                <li>
                  {textIn(catalog, {
                    key: "panel.no_results.filter",
                    arguments: { filter: name, value },
                  })}
                </li>
              {/each}
            </ul>
          {/if}
          {#if filter !== undefined}
            <Button
              text={{ key: "panel.no_results.remove", arguments: { filter: filter.name } }}
              onActivate={() => acts.onRemoveFilter(filter.id)}
            />
          {/if}
        </PanelMessage>
      {:else if now.kind === "waiting_for_filter"}
        {@const { id, name } = now.filter}
        <PanelMessage
          icon="funnel"
          title={textIn(catalog, { key: "panel.waiting", arguments: { filter: name } })}
        >
          <Button text="panel.waiting.choose" onActivate={() => acts.onChoose(id)} />
        </PanelMessage>
      {:else if now.kind === "error"}
        {@const said = saidOf(now.failure)}
        <PanelMessage
          icon="circle-exclamation-point"
          tone="negative"
          title={textIn(catalog, said.title)}
          text={said.action && textIn(catalog, said.action)}
        >
          <Button text="common.retry" icon="refresh-cw" onActivate={acts.onRetry} />
          {#if said.requestId !== undefined}
            <p class="details">
              <span>{textIn(catalog, "common.details")}</span>
              <Identifier value={said.requestId} />
            </p>
          {/if}
        </PanelMessage>
      {:else if data !== undefined && box.width > 0}
        {@render figures(data, {
          box,
          whole,
          sizeClass,
          isDimmed: now.kind === "updating",
          isCurrent: now.kind !== "not_current",
        })}
      {/if}
    </div>
  </div>
  <span class="shadow" aria-hidden="true"></span>
</div>

<style>
  .place {
    position: relative;
    inline-size: 100%;
    block-size: 100%;
    min-block-size: 0;
  }

  .shadow {
    display: none;
  }

  /*
   * WebKit, the one engine with this property, blurs a shadow again each time that anything beside it
   * is painted, which made a card take more than twice its time. There the shadow is a layer of its
   * own, painted once, and over the panel, so that nothing of the panel needs a layer to stand on it.
   * An engine that comes to have the property draws the same.
   */
  @supports (hanging-punctuation: first) {
    .shadow {
      position: absolute;
      inset: 0;
      display: block;
      border-radius: var(--radius-panel);
      box-shadow: var(--shadow-panel);
      pointer-events: none;
      will-change: transform;
    }

    .place > .panel {
      box-shadow: none;
    }
  }

  .panel {
    display: flex;
    flex-direction: column;
    inline-size: 100%;
    block-size: 100%;
    min-block-size: 0;
    overflow: hidden;
    font-family: var(--font-size-text-font-family);
    font-size: var(--font-size-text-font-size);
    line-height: var(--font-size-text-line-height);
  }

  /*
   * The deep surface of a highlighted panel (KPI-2.2, DSG-12.1). What opens over it, such as a menu or
   * its detail window, has its own; high contrast and forced colors keep the border of a panel.
   */
  .panel[data-surface="deep"] {
    border: 0;
    background-color: var(--color-hero-surface);
  }

  /* The figures stand where those of a plain panel do, whose border takes this room. */
  .panel[data-surface="deep"] > .body {
    margin: var(--stroke-1);
  }

  :global([data-theme^="high-contrast"]) .panel[data-surface="deep"] {
    border: var(--stroke-1) solid var(--color-border-control);
  }

  :global([data-theme^="high-contrast"]) .panel[data-surface="deep"] > .body {
    margin: 0;
  }

  .panel[data-surface="deep"] .progress::before {
    background-color: var(--color-hero-text);
  }

  .panel[data-surface="deep"]
    :global(:is([data-part="value"], [role="application"]):focus-visible) {
    outline-color: var(--color-hero-text);
  }

  .panel[data-surface="deep"] :global(:is(.missing, .band[data-tone="quiet"]) .ceyx-control) {
    color: var(--color-hero-text);
    outline-color: var(--color-hero-text);
  }

  .panel[data-surface="deep"]
    :global(:is(.missing, .band[data-tone="quiet"]) .ceyx-control:hover:not(:disabled)) {
    border-color: var(--color-hero-text);
    background-color: color-mix(in srgb, var(--color-hero-text) 18%, transparent);
  }

  .body {
    position: relative;
    display: flex;
    flex: 1;
    flex-direction: column;
    min-inline-size: 0;
    min-block-size: 0;
  }

  .progress {
    position: absolute;
    inset-block-start: 0;
    inset-inline: 0;
    block-size: var(--stroke-2);
    overflow: hidden;
  }

  .progress::before {
    content: "";
    display: block;
    block-size: 100%;
    background-color: var(--color-action);
  }

  .filters {
    margin: 0;
    padding: 0;
    color: var(--color-text-muted);
    list-style: none;
    overflow-wrap: anywhere;
  }

  .details {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-8);
    margin: 0;
    color: var(--color-text-muted);
  }

  @media (forced-colors: active) {
    .panel[data-surface="deep"] {
      border: var(--stroke-1) solid CanvasText;
    }

    .panel[data-surface="deep"] > .body {
      margin: 0;
    }

    .progress::before {
      background-color: Highlight;
    }
  }
</style>

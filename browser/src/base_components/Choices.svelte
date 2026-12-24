<!--
  The choices of a screen that asks for one (REL-6.1): one card with a row for each, all alike. A
  row is one button as wide as the card: a square with the initials of its name, for decoration;
  the name, whole; and `chevron-right`. Pointed at or focused, it takes the one surface of the card,
  which slides from the row before (UXQ-5.1). Its act leaves the page: from the press until then it
  keeps the surface and turns the mark of waiting in place of its chevron, and the others are
  disabled. While a row has the surface a light stands behind the card at its height. What holds the
  choices is a stacking context of its own, so that the light passes under the words around them.
-->
<script lang="ts">
  import { untrack } from "svelte";

  import { Icon } from "../icons";
  import { initialsOf } from "./catalog/initials";
  import { showMark, slideMark, type LitRow, type Place } from "./movement";
  import Light from "./Light.svelte";
  import { PointedRow } from "./pointed.svelte";
  import { catalogInUse, shownIn, type Shown } from "./texts";

  /** One of the choices. */
  interface Choice {
    /** What tells it from the others. */
    readonly key: string;
    /** Its name, as it is shown. */
    readonly name: string;
    /** What a press does, the accessible name of its row. */
    readonly text: Shown;
  }

  /** The properties of the choices. */
  interface Properties {
    /** The choices, in their order. */
    choices: readonly Choice[];
    /** What a press on one does: it leaves the page. */
    onChoose: (key: string) => void;
    /** Whether none can be pressed now. */
    disabled?: boolean;
    /** Told of the row that has the surface, or of none, for a light somewhere else. */
    onLit?: (row: LitRow | undefined) => void;
  }

  const { choices, onChoose, disabled = false, onLit }: Properties = $props();

  const catalog = catalogInUse();
  const pointed = new PointedRow();
  let list: HTMLElement | null = $state(null);
  /** The rows drawn, by their keys. */
  const rows: Record<string, HTMLElement | null> = $state({});
  let litRow: LitRow | undefined = $state.raw();
  let pressed: string | undefined = $state();
  /** The row that has the surface. */
  const lit = $derived(disabled ? undefined : (pressed ?? pointed.key));
  /** The row where the surface is drawn, which it leaves with a fade. */
  let last: string | undefined = $state();
  let old: { readonly place: Place; readonly opacity: number } | undefined;

  /** The surface behind the row that has it. */
  function surface(): Element | undefined {
    return list?.querySelector(".mark") ?? undefined;
  }

  $effect.pre(() => {
    if (lit === undefined || lit === untrack(() => last)) {
      return;
    }
    const mark = untrack(surface);
    old =
      mark === undefined
        ? undefined
        : { place: mark.getBoundingClientRect(), opacity: Number(getComputedStyle(mark).opacity) };
    last = lit;
  });

  $effect(() => {
    void last;
    const mark = untrack(surface);
    if (mark === undefined) {
      return;
    }
    if (old !== undefined && old.opacity > 0) {
      slideMark(mark, old.place);
    }
    showMark(mark, old?.opacity ?? 0);
  });

  $effect(() => {
    const row = lit === undefined ? null : rows[lit];
    const now =
      list === null || row === null || row === undefined
        ? undefined
        : { list, middle: list.clientTop + row.offsetTop + row.offsetHeight / 2 };
    litRow = now;
    onLit?.(now);
  });

  /** Does the act of the choice `key`, once: the page is leaving after it. */
  function choose(key: string): void {
    if (pressed === undefined && !disabled) {
      pressed = key;
      onChoose(key);
    }
  }
</script>

<div class="ceyx-choosing">
  <Light at={litRow} place="card" />
  <ul
    class="ceyx-choices"
    bind:this={list}
    onpointermove={(event) => {
      pointed.move(event);
    }}
    onpointerleave={() => {
      pointed.leave();
    }}
  >
    {#each choices as { key, name, text } (key)}
      {@const waits = pressed === key}
      {@const isOut = disabled || (pressed !== undefined && !waits)}
      <li
        class="item"
        bind:this={rows[key]}
        data-lit={lit === key ? "" : undefined}
        onpointerenter={(event) => {
          pointed.enter(key, event);
        }}
        onfocusin={() => {
          pointed.focus(key);
        }}
        onfocusout={() => {
          pointed.blur();
        }}
      >
        {#if last === key}
          <span class="mark" aria-hidden="true"></span>
        {/if}
        <button
          type="button"
          class="choice ceyx-presses"
          data-component="button"
          data-busy={waits ? "" : undefined}
          aria-label={shownIn(catalog, text)}
          aria-busy={waits ? "true" : undefined}
          aria-disabled={isOut ? "true" : undefined}
          disabled={isOut}
          onclick={() => {
            choose(key);
          }}
        >
          <span class="ceyx-initials square" data-initials={initialsOf(name)} aria-hidden="true"
          ></span>
          <span class="name">{name}</span>
          <span class="end" aria-hidden="true">
            <span class="rest"><Icon name="chevron-right" size={20} /></span>
            <span class="led"><Icon name="chevron-right" size={20} /></span>
            {#if waits}
              <span class="waits ceyx-arrives">
                <span class="ceyx-turning"><Icon name="loader-circle" size={20} /></span>
              </span>
            {/if}
          </span>
        </button>
      </li>
    {/each}
  </ul>
</div>

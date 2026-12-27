<!--
  The menu of a Menu button (DSG-10.3), drawn the first time it opens: a `menu` of `menuitem`,
  acts and links, with their separators and icons, and the reason an act cannot be done now as its
  tooltip (NAV-18.4). It stands beside its button, `button`, and gives it the focus back. Its entries
  are made hidden, a few in each task, and shown by the next one, so that opening it is several short
  tasks and not a long one (PRF-3.26).
-->
<script lang="ts">
  import { Menu } from "@ark-ui/svelte";

  import { Icon } from "../icons";
  import { afterPaint, isLaidOut } from "./after_paint.svelte";
  import { linkOpening } from "./catalog/link";
  import { menuValueOf, type MenuAct, type MenuEntry } from "./menu";
  import { catalogInUse, shownIn, textIn } from "./texts";
  import Tooltip from "./Tooltip.svelte";

  /** The properties of the menu. */
  interface Properties {
    /** The identifier of its button. */
    button: string;
    /** What it stands beside: the place of its button, which a press does not shrink. */
    place: HTMLElement | null;
    /** The identifier of the menu. */
    id: string;
    /** Whether it is open. */
    open: boolean;
    /** What is done when it opens or closes by itself. */
    onOpen: (open: boolean) => void;
    /** What names the entry the keys are on, if any. */
    highlighted: string | null;
    /** The side of its button it starts from. */
    side: "start" | "end";
    /** The acts and the links, in their order. */
    acts: readonly MenuEntry[];
    /** What is done when an act is chosen, by its value. */
    onAct: ((value: string) => void) | undefined;
  }

  let {
    button,
    place,
    id,
    open,
    onOpen,
    highlighted = $bindable(),
    side,
    acts,
    onAct,
  }: Properties = $props();

  /** The most entries made in one task. */
  const ENTRIES_AT_ONCE = 4;

  const catalog = catalogInUse();
  let made = $state(isLaidOut() ? ENTRIES_AT_ONCE : Infinity);

  $effect(() =>
    made < acts.length
      ? afterPaint(() => {
          made += ENTRIES_AT_ONCE;
        })
      : undefined,
  );

  const links = $derived(new Set(acts.flatMap((item) => ("href" in item ? [item.href] : []))));
</script>

{#snippet words(item: MenuAct)}
  {#if item.icon !== undefined}<Icon name={item.icon} />{/if}
  <span>{textIn(catalog, item.text)}</span>
{/snippet}

<Menu.Root
  open={open && made >= acts.length}
  onOpenChange={(details) => onOpen(details.open)}
  highlightedValue={highlighted}
  onHighlightChange={(details) => (highlighted = details.highlightedValue)}
  ids={{ trigger: button, content: id }}
  positioning={{ placement: `bottom-${side}`, gutter: 4, getAnchorElement: () => place }}
  onSelect={(details) => {
    if (!links.has(details.value)) {
      // The menu goes first: what the act changes, such as a list and the bar, is a task of its own.
      afterPaint(() => onAct?.(details.value));
    }
  }}
>
  <Menu.Positioner>
    <Menu.Content class="ceyx-layer ceyx-grows ceyx-menu" data-component="menu">
      {#each acts.slice(0, made) as item (menuValueOf(item))}
        {#if "href" in item}
          {@const opening = linkOpening(item.href, location.origin)}
          <Menu.Item class="ceyx-option" value={item.href}>
            {#snippet asChild(properties)}
              <a
                {...properties()}
                href={item.href}
                target={opening.tab === "new" ? "_blank" : undefined}
                rel={opening.tab === "new" ? opening.rel : undefined}
              >
                {#if item.icon !== undefined}<Icon name={item.icon} />{/if}
                <span>{shownIn(catalog, item.text)}</span>
              </a>
            {/snippet}
          </Menu.Item>
        {:else}
          {#if item.separated === true}
            <Menu.Separator class="ceyx-line separator" />
          {/if}
          {#if item.disabled === true && item.why !== undefined}
            <Tooltip text={item.why}>
              {#snippet trigger(describedBy)}
                <Menu.Item
                  class="ceyx-option"
                  value={item.value}
                  disabled={true}
                  aria-describedby={describedBy}
                >
                  {@render words(item)}
                </Menu.Item>
              {/snippet}
            </Tooltip>
          {:else}
            <Menu.Item
              class="ceyx-option"
              value={item.value}
              disabled={item.disabled ?? false}
              data-removes={item.removes === true ? "" : undefined}
            >
              {@render words(item)}
            </Menu.Item>
          {/if}
        {/if}
      {/each}
    </Menu.Content>
  </Menu.Positioner>
</Menu.Root>

<style>
  /* Over the bars and over the headers of the lists that come after it. */
  :global([data-scope="menu"][data-part="positioner"]) {
    --z-index: var(--layer-2) !important;
  }

  :global(.ceyx-menu) {
    flex-direction: column;
    gap: var(--space-2);
    min-inline-size: calc(var(--space-48) * 5);
    max-inline-size: calc(100dvw - var(--space-24));
    max-block-size: calc(100dvh - var(--space-48));
    padding: var(--space-8);
    overflow-y: auto;
  }

  :global(.ceyx-menu:not([hidden])) {
    display: flex;
  }

  :global(.ceyx-menu:focus-visible) {
    outline: none;
  }

  :global(.ceyx-menu .separator) {
    flex: none;
    margin-block: var(--space-4);
  }

  :global(.ceyx-menu .tooltip-holder) {
    display: flex;
  }

  :global(.ceyx-menu .ceyx-option) {
    flex: 1 0 auto;
    gap: var(--space-12);
  }
</style>

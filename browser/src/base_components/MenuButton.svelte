<!--
  Menu button and Menu (DSG-10.3): a short list of acts that need no room on the screen. The
  button has the role `button` with `aria-haspopup="menu"` and `aria-expanded`, and its text;
  Enter, Space or Arrow down open the menu at its first item. The menu is a `menu` of
  `menuitem`: the arrow keys, Home and End move, a letter jumps, Enter acts, and Escape closes
  only the menu, giving the focus back to its button (NAV-10.2, DSG-5.8). A `menuitem` may be a
  link, an `a` with `href` that opens as a Link does: Enter follows it, and the menu closes with
  the focus back on its button. A menu button may be its icon alone, named by its text, which is
  also its tooltip (DSG-8.1); its acts may stand after a separator, and an act that cannot be done
  now says why in its tooltip (NAV-18.4). The screen may open it, as Shift+F10 on a row does. An
  item may have an icon before its text, and the act that removes is in the color of what removes
  (DSG-12.6). The button is standard, Quiet in a row or on a card (DSG-11.1), an item of the bar of a
  phone (DSG-11.5), or the initials of the person (NAV-21.1). The menu itself (`MenuItems.svelte`)
  is a chunk of its own, made when it is first opened, so that a list with a menu in each row scrolls
  at the rate of the screen (UXQ-6.3).
-->
<script lang="ts">
  import { Icon, type IconName } from "../icons";
  import { Following, afterPaint } from "./after_paint.svelte";
  import { firstMenuValue, type MenuEntry } from "./menu";
  import { catalogInUse, textIn, type Text } from "./texts";
  import Tooltip from "./Tooltip.svelte";

  /**
   * How the button is drawn: a control with its text; quiet, with its icon alone; an item of the bar
   * of a phone, its icon over its text; or the initials of the person.
   */
  type Look = "control" | "quiet" | "bottom" | "person";

  /** The properties of a menu button. */
  interface Properties {
    /** The text of the button. */
    text: Text;
    /** The acts and the links of the menu, in their order. */
    acts: readonly MenuEntry[];
    /** What is done when an act is chosen, by its value; a menu of links alone has none. */
    onAct?: (value: string) => void;
    /** The icon the button shows alone, its text being its name and its tooltip. */
    icon?: IconName | undefined;
    /** How the button is drawn. */
    look?: Look;
    /** The initials the button shows, when it is drawn as the person. */
    initials?: string;
    /** Whether a place its menu leads to is the one shown (DSG-11.4). */
    current?: boolean;
  }

  const {
    text,
    acts,
    onAct,
    icon,
    look = "control",
    initials = "",
    current = false,
  }: Properties = $props();

  const catalog = catalogInUse();
  const id = $props.id();
  let open = $state(false);
  let highlighted: string | null = $state(null);
  /** The menu, once its chunk is there: made a task apart from drawing what it holds. */
  let MenuItems: typeof import("./opened").MenuItems | undefined = $state.raw();
  const made = $derived(MenuItems !== undefined);
  let isAsked = false;
  /** The place of the button, which stays as it is while a press shrinks the button. */
  let place: HTMLElement | null = $state(null);
  const drawn = new Following(() => made && open);

  /** Makes the menu, when it is not, after the answer to the press is seen. */
  function make(): void {
    if (isAsked) {
      return;
    }
    isAsked = true;
    afterPaint(() => {
      import("./opened").then(
        (chunk) => (MenuItems = chunk.MenuItems),
        () => {
          // The next press asks for it again.
          isAsked = false;
          open = false;
        },
      );
    });
  }

  /** Opens the menu at its first item, as Shift+F10 or the Menu key on its row asks (NAV-18.4). */
  export function openMenu(): void {
    highlighted = firstMenuValue(acts);
    open = true;
    make();
  }

  /** Opens the menu, or closes it: at its first item when a key pressed the button. */
  function onClick(event: MouseEvent): void {
    if (open) {
      open = false;
      return;
    }
    openMenu();
    if (event.detail > 0) {
      highlighted = null;
    }
  }

  /** Arrow down opens the menu too. */
  function onKeyDown(event: KeyboardEvent): void {
    if (event.key === "ArrowDown") {
      event.preventDefault();
      openMenu();
    }
  }

  /** The pointer leaves the focus where it is, and the menu is made while it is down. */
  function onPointerDown(event: PointerEvent): void {
    event.preventDefault();
    make();
  }

  /** What the button is drawn as, in each look. */
  const drawnAs = $derived.by(() => {
    if (look === "bottom") {
      return "ceyx-place ceyx-presses bottom";
    }
    if (look === "person") {
      return "ceyx-control ceyx-presses person";
    }
    return icon === undefined
      ? "ceyx-control ceyx-button ceyx-presses"
      : "ceyx-control ceyx-icon-button ceyx-presses";
  });
  const isNamedByText = $derived(look === "bottom" || (look !== "person" && icon === undefined));
</script>

{#snippet button()}
  <button
    id={`${id}-button`}
    type="button"
    class={drawnAs}
    data-place={look === "bottom" ? "bottom" : undefined}
    data-emphasis={look === "person" || look === "quiet" ? "quiet" : undefined}
    aria-label={isNamedByText ? undefined : textIn(catalog, text)}
    aria-haspopup="menu"
    aria-expanded={open}
    aria-controls={made ? `${id}-menu` : undefined}
    aria-current={current ? "true" : undefined}
    onclick={onClick}
    onkeydown={onKeyDown}
    onpointerdown={onPointerDown}
  >
    {#if look === "person"}
      <span class="ceyx-initials" data-size="small" data-initials={initials} aria-hidden="true"
      ></span>
      <Icon name="chevron-down" size={16} />
    {:else if icon === undefined}
      <span>{textIn(catalog, text)}</span>
      <Icon name="chevron-down" />
    {:else}
      <Icon name={icon} />
      {#if look === "bottom"}<span class="text">{textIn(catalog, text)}</span>{/if}
    {/if}
  </button>
{/snippet}

<span class="menu-button" data-look={look} data-component="menu-button" bind:this={place}>
  {#if isNamedByText}
    {@render button()}
  {:else}
    <Tooltip {text} joining="names" side={look === "control" ? "start" : "end"} trigger={button} />
  {/if}
  {#if MenuItems !== undefined}
    <MenuItems
      button={`${id}-button`}
      {place}
      id={`${id}-menu`}
      open={drawn.current && open}
      onOpen={(isOpen) => (open = isOpen)}
      bind:highlighted
      side={look === "control" ? "start" : "end"}
      {acts}
      {onAct}
    />
  {/if}
</span>

<style>
  .menu-button {
    display: inline-flex;
  }

  .menu-button[data-look="bottom"] {
    display: flex;
    flex: 1;
    min-inline-size: 0;
  }

  .menu-button .bottom {
    inline-size: 100%;
    margin: 0;
    cursor: pointer;
  }

  .menu-button .bottom:not([aria-current]) {
    background-color: transparent;
  }

  .menu-button .person {
    padding-inline: var(--space-4) var(--space-8);
    border-radius: var(--radius-full);
  }
</style>

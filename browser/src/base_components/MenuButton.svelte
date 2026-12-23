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
  phone (DSG-11.5), or the initials of the person (NAV-21.1).
-->
<script lang="ts">
  import { Menu } from "@ark-ui/svelte";

  import { Icon, type IconName } from "../icons";
  import { linkOpening } from "./catalog/link";
  import { catalogInUse, shownIn, textIn, type Shown, type Text } from "./texts";
  import Tooltip from "./Tooltip.svelte";

  /** An act of the menu. */
  interface MenuAct {
    /** What names the act to the code. */
    readonly value: string;
    /** Its text, a verb. */
    readonly text: Text;
    /** Whether it cannot be done now. */
    readonly disabled?: boolean;
    /** Why it cannot be done now, its tooltip while it is disabled. */
    readonly why?: Text;
    /** Whether a separator stands before it. */
    readonly separated?: boolean;
    /** The icon before its text. */
    readonly icon?: IconName;
    /** Whether it takes something away (DSG-12.6). */
    readonly removes?: boolean;
  }

  /** A link of the menu, which goes to an address and does no act. */
  interface MenuLink {
    /** The address it goes to. */
    readonly href: string;
    /** Its text, which names where it goes: of the catalog, or content such as a name (NAV-16.2). */
    readonly text: Shown;
    /** The icon before its text. */
    readonly icon?: IconName;
  }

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
    acts: readonly (MenuAct | MenuLink)[];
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
  let open = $state(false);

  /** Opens the menu at its first item, as Shift+F10 or the Menu key on its row asks (NAV-18.4). */
  export function openMenu(): void {
    open = true;
  }
  const links = $derived(new Set(acts.flatMap((item) => ("href" in item ? [item.href] : []))));
</script>

{#snippet words(item: MenuAct)}
  {#if item.icon !== undefined}<Icon name={item.icon} />{/if}
  <span>{textIn(catalog, item.text)}</span>
{/snippet}

<span class="menu-button" data-look={look} data-component="menu-button">
  <Menu.Root
    {open}
    onOpenChange={(details) => (open = details.open)}
    positioning={{ placement: look === "control" ? "bottom-start" : "bottom-end", gutter: 4 }}
    onSelect={(details) => {
      if (!links.has(details.value)) {
        onAct?.(details.value);
      }
    }}
  >
    {#if look === "bottom" && icon !== undefined}
      <Menu.Trigger
        class="ceyx-place ceyx-presses bottom"
        data-place="bottom"
        aria-current={current ? "true" : undefined}
      >
        <Icon name={icon} />
        <span class="text">{textIn(catalog, text)}</span>
      </Menu.Trigger>
    {:else if look === "person"}
      <Tooltip {text} joining="names" side="end">
        {#snippet trigger()}
          <Menu.Trigger
            class="ceyx-control ceyx-presses person"
            data-emphasis="quiet"
            aria-label={textIn(catalog, text)}
          >
            <span
              class="ceyx-initials"
              data-size="small"
              data-initials={initials}
              aria-hidden="true"
            ></span>
            <Icon name="chevron-down" size={16} />
          </Menu.Trigger>
        {/snippet}
      </Tooltip>
    {:else if icon === undefined}
      <Menu.Trigger class="ceyx-control ceyx-button ceyx-presses">
        <span>{textIn(catalog, text)}</span>
        <Icon name="chevron-down" />
      </Menu.Trigger>
    {:else}
      <Tooltip {text} joining="names" side={look === "quiet" ? "end" : "start"}>
        {#snippet trigger()}
          <Menu.Trigger
            class="ceyx-control ceyx-icon-button ceyx-presses"
            data-emphasis={look === "quiet" ? "quiet" : undefined}
            aria-label={textIn(catalog, text)}
          >
            <Icon name={icon} />
          </Menu.Trigger>
        {/snippet}
      </Tooltip>
    {/if}
    <Menu.Positioner>
      <Menu.Content class="ceyx-layer ceyx-grows menu" data-component="menu">
        {#each acts as item ("href" in item ? item.href : item.value)}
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

  .menu-button :global(.bottom) {
    inline-size: 100%;
    margin: 0;
    cursor: pointer;
  }

  .menu-button :global(.bottom:not([aria-current])) {
    background-color: transparent;
  }

  .menu-button :global(.person) {
    padding-inline: var(--space-4) var(--space-8);
    border-radius: var(--radius-full);
  }

  .menu-button :global(.menu) {
    flex-direction: column;
    gap: var(--space-2);
    min-inline-size: calc(var(--space-48) * 5);
    max-inline-size: calc(100dvw - var(--space-24));
    max-block-size: calc(100dvh - var(--space-48));
    padding: var(--space-8);
    overflow-y: auto;
  }

  .menu-button :global(.menu:not([hidden])) {
    display: flex;
  }

  .menu-button :global(.menu:focus-visible) {
    outline: none;
  }

  .menu-button :global(.separator) {
    flex: none;
    margin-block: var(--space-4);
  }

  .menu-button :global(.menu .tooltip-holder) {
    display: flex;
  }

  .menu-button :global(.menu .ceyx-option) {
    flex: 1 0 auto;
    gap: var(--space-12);
  }
</style>

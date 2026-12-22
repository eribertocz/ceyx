<!--
  Menu button and Menu (DSG-10.3): a short list of acts that need no room on the screen. The
  button has the role `button` with `aria-haspopup="menu"` and `aria-expanded`, and its text;
  Enter, Space or Arrow down open the menu at its first item. The menu is a `menu` of
  `menuitem`: the arrow keys, Home and End move, a letter jumps, Enter acts, and Escape closes
  only the menu, giving the focus back to its button (NAV-10.2, DSG-5.8). A `menuitem` may be a
  link, an `a` with `href` that opens as a Link does: Enter follows it, and the menu closes with
  the focus back on its button. A menu button may be its icon alone, named by its text, which is
  also its tooltip (DSG-8.1); its acts may stand after a separator, and an act that cannot be done
  now says why in its tooltip (NAV-18.4). The screen may open it, as Shift+F10 on a row does.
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
  }

  /** A link of the menu, which goes to an address and does no act. */
  interface MenuLink {
    /** The address it goes to. */
    readonly href: string;
    /** Its text, which names where it goes: of the catalog, or content such as a name (NAV-16.2). */
    readonly text: Shown;
  }

  /** The properties of a menu button. */
  interface Properties {
    /** The text of the button. */
    text: Text;
    /** The acts and the links of the menu, in their order. */
    acts: readonly (MenuAct | MenuLink)[];
    /** What is done when an act is chosen, by its value; never for a link. */
    onAct: (value: string) => void;
    /** The icon the button shows alone, its text being its name and its tooltip. */
    icon?: IconName | undefined;
  }

  const { text, acts, onAct, icon }: Properties = $props();

  const catalog = catalogInUse();
  let open = $state(false);

  /** Opens the menu at its first item, as Shift+F10 or the Menu key on its row asks (NAV-18.4). */
  export function openMenu(): void {
    open = true;
  }
  const links = $derived(new Set(acts.flatMap((item) => ("href" in item ? [item.href] : []))));
</script>

<span class="menu-button" data-component="menu-button">
  <Menu.Root
    {open}
    onOpenChange={(details) => (open = details.open)}
    positioning={{ placement: "bottom-start" }}
    onSelect={(details) => {
      if (!links.has(details.value)) {
        onAct(details.value);
      }
    }}
  >
    {#if icon === undefined}
      <Menu.Trigger class="ceyx-control">
        <span>{textIn(catalog, text)}</span>
        <Icon name="chevron-down" />
      </Menu.Trigger>
    {:else}
      <Tooltip {text} joining="names">
        {#snippet trigger()}
          <Menu.Trigger class="ceyx-control ceyx-icon-button" aria-label={textIn(catalog, text)}>
            <Icon name={icon} />
          </Menu.Trigger>
        {/snippet}
      </Tooltip>
    {/if}
    <Menu.Positioner>
      <Menu.Content class="ceyx-layer menu" data-component="menu">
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
                  {shownIn(catalog, item.text)}
                </a>
              {/snippet}
            </Menu.Item>
          {:else}
            {#if item.separated === true}
              <Menu.Separator class="separator" />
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
                    {textIn(catalog, item.text)}
                  </Menu.Item>
                {/snippet}
              </Tooltip>
            {:else}
              <Menu.Item class="ceyx-option" value={item.value} disabled={item.disabled ?? false}>
                {textIn(catalog, item.text)}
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

  .menu-button :global(.menu:not([hidden])) {
    min-inline-size: var(--space-48);
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    padding: var(--space-8);
  }

  .menu-button :global(.menu:focus-visible) {
    outline: none;
  }

  .menu-button :global(.separator) {
    margin: 0;
    border: 0;
    border-block-start: var(--stroke-1) solid var(--color-border);
  }

  .menu-button :global(.menu .tooltip-holder) {
    display: flex;
  }
</style>

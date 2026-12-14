<!--
  Menu button and Menu (DSG-10.3): a short list of acts that need no room on the screen. The
  button has the role `button` with `aria-haspopup="menu"` and `aria-expanded`, and its text;
  Enter, Space or Arrow down open the menu at its first item. The menu is a `menu` of
  `menuitem`: the arrow keys, Home and End move, a letter jumps, Enter acts, and Escape closes
  only the menu, giving the focus back to its button (NAV-10.2, DSG-5.8).
-->
<script lang="ts">
  import { Menu } from "@ark-ui/svelte";

  import { Icon } from "../icons";
  import { catalogInUse, textIn, type Text } from "./texts";

  /** An act of the menu. */
  interface MenuAct {
    /** What names the act to the code. */
    readonly value: string;
    /** Its text, a verb. */
    readonly text: Text;
    /** Whether it cannot be done now. */
    readonly disabled?: boolean;
  }

  /** The properties of a menu button. */
  interface Properties {
    /** The text of the button. */
    text: Text;
    /** The acts of the menu, in their order. */
    acts: readonly MenuAct[];
    /** What is done when an act is chosen, by its value. */
    onAct: (value: string) => void;
  }

  const { text, acts, onAct }: Properties = $props();

  const catalog = catalogInUse();
</script>

<span class="menu-button" data-component="menu-button">
  <Menu.Root
    positioning={{ placement: "bottom-start" }}
    onSelect={(details) => {
      onAct(details.value);
    }}
  >
    <Menu.Trigger class="ceyx-control">
      <span>{textIn(catalog, text)}</span>
      <Icon name="chevron-down" />
    </Menu.Trigger>
    <Menu.Positioner>
      <Menu.Content class="ceyx-layer menu" data-component="menu">
        {#each acts as act (act.value)}
          <Menu.Item class="ceyx-option" value={act.value} disabled={act.disabled ?? false}>
            {textIn(catalog, act.text)}
          </Menu.Item>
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
</style>

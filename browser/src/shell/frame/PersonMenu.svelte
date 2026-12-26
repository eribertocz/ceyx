<!--
  The person's menu of the frame (NAV-1.5): Preferences, "Help" when a help address is configured,
  and "Sign out"; or the items given, such as those of 0.3.0 (NAV-16.2). On a screen with shortcuts,
  "Keyboard shortcuts" opens its dialog. Its button shows the initials of the person (NAV-21.1).
-->
<script lang="ts">
  import { MenuButton, initialsOf } from "../../base_components";
  import { personMenuOf, withShortcuts, type PersonMenuItem, type ScreenShortcut } from "./menu";
  import ShortcutsDialog from "./ShortcutsDialog.svelte";

  /** The properties of the person's menu. */
  interface Properties {
    /** The name of the person, whose initials the button shows; its text alone without one. */
    person: string | undefined;
    /** The help address of the configuration, if any. */
    help: string | undefined;
    /** What "Sign out" does. */
    onSignOut: () => void;
    /** The items of the menu; those of 0.2.0 when none are given. */
    items?: readonly PersonMenuItem[] | undefined;
    /** The shortcuts of the screen shown, if it has any. */
    shortcuts?: readonly ScreenShortcut[] | undefined;
  }

  const properties: Properties = $props();

  let shortcutsOpen = $state(false);
  const items = $derived(properties.items ?? personMenuOf(properties.help));
  const shortcuts = $derived(properties.shortcuts ?? []);

  /** Does the act `value` of the menu: "Keyboard shortcuts" or "Sign out". */
  function act(value: string): void {
    if (value === "shortcuts") {
      shortcutsOpen = true;
    } else {
      properties.onSignOut();
    }
  }
</script>

<MenuButton
  text="frame.menu.label"
  look={properties.person === undefined ? "control" : "person"}
  initials={initialsOf(properties.person ?? "")}
  acts={shortcuts.length === 0 ? items : withShortcuts(items)}
  onAct={act}
/>
{#if shortcuts.length > 0}
  <ShortcutsDialog open={shortcutsOpen} {shortcuts} onClose={() => (shortcutsOpen = false)} />
{/if}

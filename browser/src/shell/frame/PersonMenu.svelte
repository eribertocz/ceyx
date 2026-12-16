<!--
  The person's menu of the frame (NAV-1.5): Preferences, "Help" when a help address is configured,
  "Keyboard shortcuts", which opens its dialog, and "Sign out".
-->
<script lang="ts">
  import { MenuButton } from "../../base_components";
  import { personMenuOf } from "./menu";
  import ShortcutsDialog from "./ShortcutsDialog.svelte";

  /** The properties of the person's menu. */
  interface Properties {
    /** The help address of the configuration, if any. */
    help: string | undefined;
    /** What "Sign out" does. */
    onSignOut: () => void;
  }

  const properties: Properties = $props();

  let shortcutsOpen = $state(false);

  /** Does the act `value` of the menu: "Keyboard shortcuts" or "Sign out". */
  function act(value: string): void {
    if (value === "shortcuts") {
      shortcutsOpen = true;
    } else {
      properties.onSignOut();
    }
  }
</script>

<MenuButton text="frame.menu.label" acts={personMenuOf(properties.help)} onAct={act} />
<ShortcutsDialog open={shortcutsOpen} onClose={() => (shortcutsOpen = false)} />

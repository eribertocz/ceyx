<!--
  "Keyboard shortcuts" (NAV-1.5): a dialog titled with its name that lists the shortcuts of the
  current screen (NAV-10.6), each with its keys, and its Close.
-->
<script lang="ts">
  import { Button, Dialog, catalogInUse, textIn } from "../../base_components";
  import type { ScreenShortcut } from "./menu";

  /** The properties of the dialog. */
  interface Properties {
    /** Whether it is open. */
    open: boolean;
    /** The shortcuts of the screen. */
    shortcuts: readonly ScreenShortcut[];
    /** What is done when it closes. */
    onClose: () => void;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
</script>

<Dialog
  title="frame.menu.shortcuts"
  icon="keyboard"
  open={properties.open}
  onClose={properties.onClose}
>
  <ul class="ceyx-lines">
    {#each properties.shortcuts as shortcut (shortcut.keys)}
      <li>
        <span class="words">{textIn(catalog, shortcut.text)}</span>
        <kbd class="ceyx-strong">{shortcut.keys}</kbd>
      </li>
    {/each}
  </ul>
  {#snippet buttons()}
    <Button text="common.close" onActivate={properties.onClose} />
  {/snippet}
</Dialog>

<!--
  "Keyboard shortcuts" (NAV-1.5): a dialog titled with its name that lists the shortcuts of the
  current screen. No screen of 0.2.0 has one (NAV-10.6 enters later), so it shows the state Empty
  with `common.no_results`, and its Close.
-->
<script lang="ts">
  import { Button, Dialog, EmptyState } from "../../base_components";

  /** The properties of the dialog. */
  interface Properties {
    /** Whether it is open. */
    open: boolean;
    /** What is done when it closes. */
    onClose: () => void;
  }

  const properties: Properties = $props();
</script>

<Dialog
  title="frame.menu.shortcuts"
  icon="keyboard"
  open={properties.open}
  onClose={properties.onClose}
>
  <EmptyState place="dialog" />
  {#snippet buttons()}
    <Button text="common.close" onActivate={properties.onClose} />
  {/snippet}
</Dialog>

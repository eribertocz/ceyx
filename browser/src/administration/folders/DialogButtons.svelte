<!--
  The Buttons of a dialog of an item (NAV-19.1): `dialog.cancel`, which closes it without sending
  anything, and the Primary Button that names the act, in its loading state while the act is
  sent, so that a second press does nothing. A refusal that names no field stands above them.
-->
<script lang="ts">
  import { Button, type Text } from "../../base_components";
  import RefusalLine from "./RefusalLine.svelte";

  /** The properties of the Buttons of a dialog. */
  interface Properties {
    /** The text of the Primary Button, the act. */
    act: Text;
    /** Whether the act can be sent now. */
    enabled: boolean;
    /** Whether the act is being sent. */
    sending: boolean;
    /** The text of a refusal that names no field, if any. */
    refusal: Text | undefined;
    /** What the Primary Button does. */
    onAct: () => void;
    /** What Cancel does. */
    onCancel: () => void;
  }

  const properties: Properties = $props();
</script>

{#if properties.refusal !== undefined}
  <RefusalLine text={properties.refusal} />
{/if}
<div class="buttons">
  <Button text="dialog.cancel" onActivate={properties.onCancel} />
  <Button
    text={properties.act}
    emphasis="primary"
    status={properties.sending ? "loading" : properties.enabled ? "enabled" : "disabled"}
    onActivate={properties.onAct}
  />
</div>

<style>
  .buttons {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--space-8);
  }
</style>

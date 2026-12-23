<!--
  The Buttons of a dialog of an item (NAV-19.1): `dialog.cancel`, which closes it without sending
  anything, and the Primary Button that names the act, in its loading state while the act is
  sent, so that a second press does nothing. An act that takes something away is drawn as such, and
  the first focus of its dialog is on `dialog.cancel` (DSG-12.6). A refusal that names no field
  stands above them.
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
    /** Whether the act takes something away. */
    removes?: boolean;
    /** What the Primary Button does. */
    onAct: () => void;
    /** What Cancel does. */
    onCancel: () => void;
  }

  const properties: Properties = $props();
</script>

{#if properties.refusal !== undefined}
  <div class="refusal"><RefusalLine text={properties.refusal} /></div>
{/if}
<Button text="dialog.cancel" first={properties.removes === true} onActivate={properties.onCancel} />
<Button
  text={properties.act}
  emphasis={properties.removes === true ? "negative" : "primary"}
  status={properties.sending ? "loading" : properties.enabled ? "enabled" : "disabled"}
  onActivate={properties.onAct}
/>

<style>
  .refusal {
    flex: 1 0 100%;
  }
</style>

<!--
  The session warning (SGN-4.7): an alert dialog that takes the focus, named by the time left as
  text (NAV-1.6), with one action, "Continue". Escape does not close it.
-->
<script lang="ts">
  import { Button, Dialog } from "../../base_components";
  import type { Session } from "./session.svelte";

  /** The properties of the warning. */
  interface Properties {
    /** The session part whose warning is drawn. */
    session: Session;
  }

  const { session }: Properties = $props();

  const timeLeft = $derived(session.timeLeft);
</script>

{#if timeLeft !== undefined}
  <Dialog kind="alertdialog" title={timeLeft} open onClose={() => undefined}>
    <Button text="common.continue" onActivate={() => session.continue()} />
  </Dialog>
{/if}

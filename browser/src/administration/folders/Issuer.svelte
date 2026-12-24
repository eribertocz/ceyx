<!--
  Whose person someone is (REL-6.2): the host of their identity provider, in `text-muted`, under
  their name, where people sign in with several; nothing with one.
-->
<script lang="ts">
  import type { PersonIdentity } from "../../server_client/calls/index";
  import { hostOf } from "./issuer";
  import type { FolderPorts } from "./ports";

  /** The properties of the host. */
  interface Properties {
    /** The identity of the person. */
    id: PersonIdentity;
    /** What the screen is drawn with. */
    ports: Pick<FolderPorts, "severalIssuers">;
  }

  const { id, ports }: Properties = $props();
</script>

{#if ports.severalIssuers}
  <span class="ceyx-second" data-part="issuer">{hostOf(id)}</span>
{/if}

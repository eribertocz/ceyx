<!--
  The identity providers in Health when there are several (REL-6.2): one row for each, in the order
  of the configuration, with its name, when it was last read and its state.
-->
<script lang="ts">
  import { catalogInUse, textIn } from "../../base_components";
  import { momentText } from "../folders/dates";
  import State from "./State.svelte";
  import { providerState, type Provider } from "./view";

  /** The properties of the rows. */
  interface Properties {
    /** The identity providers. */
    providers: readonly Provider[];
    /** The person's formats. */
    formats: string;
  }

  const { providers, formats }: Properties = $props();

  const catalog = catalogInUse();
</script>

<ul class="ceyx-lines">
  {#each providers as provider (provider.id.text)}
    <li>
      <span class="words ceyx-stack">
        <span class="ceyx-strong">{provider.name}</span>
        <span class="ceyx-beside ceyx-second">
          <span>{textIn(catalog, "admin.health.checked_at")}</span>
          <span>{momentText(provider.checked_at, formats)}</span>
        </span>
      </span>
      <State state={providerState(provider)} />
    </li>
  {/each}
</ul>

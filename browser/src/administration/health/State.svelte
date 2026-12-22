<!--
  A state of Health (NAV-15.8, DSG-1.4): its icon in the color of the state, and its text, so that
  color alone never says it.
-->
<script lang="ts">
  import { catalogInUse, textIn } from "../../base_components";
  import { Icon } from "../../icons";
  import { STATE_ICONS, type HealthState } from "./view";

  /** The properties of a state. */
  interface Properties {
    /** The state. */
    state: HealthState;
  }

  const { state }: Properties = $props();

  const catalog = catalogInUse();
</script>

<span class="state" data-tone={state.tone}>
  <Icon name={STATE_ICONS[state.tone]} size={20} />
  <span class="text">{textIn(catalog, state.text)}</span>
</span>

<style>
  .state {
    display: inline-flex;
    align-items: center;
    gap: var(--space-8);
    min-inline-size: 0;
  }

  .text {
    overflow: hidden;
    color: var(--color-text);
    text-overflow: ellipsis;
  }

  .state[data-tone="positive"] {
    color: var(--color-positive);
  }

  .state[data-tone="warning"] {
    color: var(--color-warning);
  }

  .state[data-tone="negative"] {
    color: var(--color-negative);
  }
</style>

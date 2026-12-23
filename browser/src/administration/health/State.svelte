<!--
  A state of Health (NAV-15.8, DSG-1.4, DSG-12.5): a chip with its icon and its text, so that color
  alone never says it.
-->
<script lang="ts">
  import { Chip } from "../../base_components";
  import { STATE_ICONS, type HealthState } from "./view";

  /** The properties of a state. */
  interface Properties {
    /** The state. */
    state: HealthState;
  }

  const { state }: Properties = $props();
</script>

<Chip text={state.text} icon={STATE_ICONS[state.tone]} tone={state.tone} />

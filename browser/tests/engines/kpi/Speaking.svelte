<!-- A panel under a screen that hears what it says in the polite live region (NAV-6.9). -->
<script lang="ts">
  import type { ComponentProps } from "svelte";

  import { provideVoice, textIn } from "../../../src/base_components";
  import { Panel } from "../../../src/engines/types/kpi";
  import { catalogOf } from "../../../src/texts";

  /** What the panel is given, and who hears what it says. */
  type Properties = ComponentProps<typeof Panel> & { onSaid: (text: string) => void };

  const { onSaid, ...panel }: Properties = $props();

  provideVoice((text) => onSaid(textIn(catalogOf("en"), text)));
</script>

<Panel {...panel} />

<!--
  A refusal at the top of a dialog (NAV-19.1, DSG-6.4): in `negative`, with its icon and the word
  "Error", then the text of its code (ERR-5.10).
-->
<script lang="ts">
  import { catalogInUse, textIn, type Text } from "../../base_components";
  import { Icon } from "../../icons";

  /** The properties of the line of a refusal. */
  interface Properties {
    /** The text of the code. */
    text: Text;
  }

  const { text }: Properties = $props();

  const catalog = catalogInUse();
</script>

<p class="refusal">
  <Icon name="circle-exclamation-point" />
  <strong class="word">{textIn(catalog, "common.error")}</strong>
  <span>{textIn(catalog, text)}</span>
</p>

<style>
  .refusal {
    display: flex;
    align-items: center;
    gap: var(--space-8);
    margin: 0;
    color: var(--color-text);
  }

  .refusal > :global([data-icon]),
  .word {
    color: var(--color-negative);
  }
</style>

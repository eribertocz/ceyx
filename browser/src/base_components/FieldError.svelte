<!--
  The error under a field (DSG-6.4, ERR-5.4): in `negative`, with its icon and the word "Error",
  then what to change. A part of the Text field and of the File chooser, joined to their control
  by its `id`.
-->
<script lang="ts">
  import { Icon } from "../icons";
  import { catalogInUse, textIn, type Text } from "./texts";

  /** The properties of the error of a field. */
  interface Properties {
    /** The id that joins it to its control, when it has one. */
    id?: string | undefined;
    /** What happened and what to change. */
    message: Text;
  }

  const { id, message }: Properties = $props();

  const catalog = catalogInUse();
</script>

<p class="ceyx-field-error" {id}>
  <Icon name="circle-exclamation-point" />
  <span class="word">{textIn(catalog, "common.error")}</span>
  <span>{textIn(catalog, message)}</span>
</p>

<style>
  .ceyx-field-error {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    margin: 0;
    color: var(--color-negative);
    font-size: var(--font-size-label-font-size);
    line-height: var(--font-size-label-line-height);
  }

  .word {
    font-weight: var(--font-size-panel-title-font-weight);
  }
</style>

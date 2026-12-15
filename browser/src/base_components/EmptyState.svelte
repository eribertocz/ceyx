<!--
  The state Empty (DSG-6.3, DSG-6.4): "No results", its cause and one action. It is never drawn
  like an error: `text-muted`, and no state color.
-->
<script lang="ts">
  import Button from "./Button.svelte";
  import { catalogInUse, textIn, type Text } from "./texts";

  /** The properties of the state Empty. */
  interface Properties {
    /** Why there is nothing. */
    cause: Text;
    /** The text of its one action, a verb. */
    action: Text;
    /** What the action does. */
    onAction: () => void;
  }

  const { cause, action, onAction }: Properties = $props();

  const catalog = catalogInUse();
</script>

<div class="empty" data-state="empty">
  <p class="heading">{textIn(catalog, "common.no_results")}</p>
  <p class="cause">{textIn(catalog, cause)}</p>
  <Button text={action} onActivate={onAction} />
</div>

<style>
  .empty {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-8);
    color: var(--color-text-muted);
    font-family: var(--font-size-text-font-family);
    font-size: var(--font-size-text-font-size);
    line-height: var(--font-size-text-line-height);
  }

  .heading,
  .cause {
    margin: 0;
  }

  .heading {
    font-weight: var(--font-size-panel-title-font-weight);
  }
</style>

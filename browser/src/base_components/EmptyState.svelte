<!--
  The state Empty (DSG-6.3, DSG-6.4): "No results", its cause and one action; inside a dialog,
  "No results" alone, the Close of the dialog being the way out. It is never drawn like an error:
  `text-muted`, and no state color.
-->
<script lang="ts">
  import Button from "./Button.svelte";
  import { catalogInUse, textIn, type Text } from "./texts";

  /** The state Empty on a screen: its cause and its one action. */
  interface OnAScreen {
    /** Where it is drawn: on a screen, the place it has when none is given. */
    place?: "screen";
    /** Why there is nothing. */
    cause: Text;
    /** The text of its one action, a verb. */
    action: Text;
    /** What the action does. */
    onAction: () => void;
  }

  /** The state Empty inside a dialog: "No results" alone. */
  interface InADialog {
    /** Where it is drawn: inside a dialog. */
    place: "dialog";
  }

  /** The properties of the state Empty. */
  type Properties = OnAScreen | InADialog;

  const properties: Properties = $props();

  const catalog = catalogInUse();
</script>

<div class="empty" data-state="empty">
  <p class="heading">{textIn(catalog, "common.no_results")}</p>
  {#if properties.place !== "dialog"}
    <p class="cause">{textIn(catalog, properties.cause)}</p>
    <Button text={properties.action} onActivate={properties.onAction} />
  {/if}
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

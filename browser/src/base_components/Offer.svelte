<!--
  Offer (NAV-21.17): what the page could show now and does not until the person asks, such as what
  another person changed. It floats as a Notice does (DSG-10.3), with full rounded ends: an icon, one
  line, the Button that shows it and `common.close`, which Escape presses too (NAV-10.2). It takes no
  focus, does not leave by itself, and rises and goes as UXQ-5.1 says.
-->
<script lang="ts">
  import { Icon } from "../icons";
  import Button from "./Button.svelte";
  import IconButton from "./IconButton.svelte";
  import { riseMovement } from "./movement/rise";
  import { catalogInUse, textIn, type Text } from "./texts";

  /** The properties of an offer. */
  interface Properties {
    /** What is offered, in one line. */
    message: Text;
    /** The text of the Button that shows it. */
    act: Text;
    /** Shows it. */
    onTake: () => void;
    /** Closes the offer. */
    onClose: () => void;
  }

  const { message, act, onTake, onClose }: Properties = $props();

  const catalog = catalogInUse();

  /** Escape closes the offer while the focus is in it, and nothing else. */
  function onKeyDown(event: KeyboardEvent): void {
    if (event.key === "Escape") {
      event.stopPropagation();
      onClose();
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions: Escape is the offer's own key (NAV-10.2) and its close button is the control -->
<div class="offer ceyx-layer" data-component="offer" onkeydown={onKeyDown} use:riseMovement>
  <span class="kind"><Icon name="refresh-cw" /></span>
  <p class="message">{textIn(catalog, message)}</p>
  <Button text={act} emphasis="quiet" onActivate={onTake} />
  <IconButton text="common.close" icon="x" emphasis="quiet" tooltip="end" onActivate={onClose} />
</div>

<style>
  .offer {
    display: flex;
    align-items: center;
    gap: var(--space-8);
    min-block-size: calc(var(--row-comfortable) + var(--space-8));
    padding-block: var(--space-4);
    padding-inline: var(--space-16) var(--space-4);
    border-radius: var(--radius-full);
  }

  /* Its controls follow its ends. */
  .offer :global(.ceyx-control) {
    border-radius: var(--radius-full);
  }

  .kind {
    display: inline-flex;
    color: var(--color-action);
  }

  .message {
    margin: 0;
  }
</style>

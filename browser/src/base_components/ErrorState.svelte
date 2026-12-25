<!--
  The state Error (DSG-6.3, DSG-6.4, ERR-1.7): the cause, the request identifier and "Retry". It
  is never drawn like empty: `negative`, with its icon and the word "Error". A failure that got no
  answer has no request identifier, and its line is left out. The identifier is one for machines
  (DSG-11.6).
-->
<script lang="ts">
  import { Icon } from "../icons";
  import Button from "./Button.svelte";
  import Identifier from "./Identifier.svelte";
  import { catalogInUse, textIn, type Text } from "./texts";

  /** The properties of the state Error. */
  interface Properties {
    /** What went wrong. */
    cause: Text;
    /** The identifier of the request that failed; none when no answer came. */
    requestId?: string | undefined;
    /** What "Retry" does. */
    onRetry: () => void;
  }

  const { cause, requestId, onRetry }: Properties = $props();

  const catalog = catalogInUse();
</script>

<div class="error ceyx-panel" data-state="error">
  <p class="word ceyx-strong">
    <Icon name="circle-exclamation-point" />{textIn(catalog, "common.error")}
  </p>
  <p class="ceyx-text">{textIn(catalog, cause)}</p>
  {#if requestId !== undefined}
    <p class="request ceyx-second">
      <span>{textIn(catalog, { key: "common.request_id", arguments: { id: "" } }).trim()}</span>
      <Identifier value={requestId} />
    </p>
  {/if}
  <Button text="common.retry" icon="refresh-cw" onActivate={onRetry} />
</div>

<style>
  .error {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-12);
    padding: var(--space-24);
  }

  .word {
    display: inline-flex;
    align-items: center;
    gap: var(--space-8);
    margin: 0;
    color: var(--color-negative);
  }

  .request {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-8);
  }
</style>

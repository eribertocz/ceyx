<!--
  The state Error (DSG-6.3, DSG-6.4, ERR-1.7): the cause, the request identifier and "Retry". It
  is never drawn like empty: `negative`, with its icon and the word "Error". A failure that got no
  answer has no request identifier, and its line is left out.
-->
<script lang="ts">
  import { Icon } from "../icons";
  import Button from "./Button.svelte";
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

<div class="error" data-state="error">
  <p class="word"><Icon name="circle-exclamation-point" />{textIn(catalog, "common.error")}</p>
  <p class="cause">{textIn(catalog, cause)}</p>
  {#if requestId !== undefined}
    <p class="request">
      {textIn(catalog, { key: "common.request_id", arguments: { id: requestId } })}
    </p>
  {/if}
  <Button text="common.retry" onActivate={onRetry} />
</div>

<style>
  .error {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-8);
    color: var(--color-text);
    font-family: var(--font-size-text-font-family);
    font-size: var(--font-size-text-font-size);
    line-height: var(--font-size-text-line-height);
  }

  .word,
  .cause,
  .request {
    margin: 0;
  }

  .word {
    display: inline-flex;
    align-items: center;
    gap: var(--space-8);
    color: var(--color-negative);
    font-weight: var(--font-size-panel-title-font-weight);
  }

  .request {
    color: var(--color-text-muted);
    font-size: var(--font-size-label-font-size);
  }
</style>

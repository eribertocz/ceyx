<!--
  The notice of a failed sign-in inside the card (NAV-13.2, SGN-10.1, ERR-5.2): "Could not sign
  in" in `negative`, with its icon and the word `common.error`, the sentence of what to do and the
  request identifier under `common.details`; "Too many attempts" in `warning`, with the seconds
  left (`signin.wait`) while there are any; "No role" in `text-muted`, with the icon `lock`. It
  never shows the code (ERR-5.5) and never takes the focus.
-->
<script lang="ts">
  import { catalogInUse, textIn } from "../../base_components";
  import { Icon } from "../../icons";
  import type { SignInNotice } from "./notice";
  import { waitText } from "./screen";

  /** The properties of the notice. */
  interface Properties {
    /** What happened. */
    notice: SignInNotice;
    /** The seconds left of the wait of "Too many attempts". */
    seconds: number;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
</script>

<div class="notice" data-part="notice" data-kind={properties.notice.kind}>
  {#if properties.notice.kind === "could-not-sign-in"}
    <span class="tone"><Icon name="circle-exclamation-point" /></span>
    <div class="body">
      <p class="title">
        <span>{textIn(catalog, "common.error")}</span>
        <span>{textIn(catalog, "error.sign_failed.title")}</span>
      </p>
      <p>{textIn(catalog, "error.sign_failed.action")}</p>
      {#if properties.notice.request !== undefined}
        <p class="details">{textIn(catalog, "common.details")}</p>
        <p class="request">
          {textIn(catalog, {
            key: "common.request_id",
            arguments: { id: properties.notice.request },
          })}
        </p>
      {/if}
    </div>
  {:else if properties.notice.kind === "too-many-attempts"}
    <span class="tone"><Icon name="triangle-exclamation-point" /></span>
    <div class="body">
      <p class="title">{textIn(catalog, "error.sign_too_many_attempts.title")}</p>
      {#if properties.seconds > 0}
        <p data-part="wait">
          {textIn(catalog, waitText(catalog, properties.seconds))}
        </p>
      {/if}
    </div>
  {:else}
    <span class="tone"><Icon name="lock" /></span>
    <div class="body">
      <p class="title">{textIn(catalog, "error.sign_no_role.title")}</p>
    </div>
  {/if}
</div>

<style>
  .notice {
    display: flex;
    align-items: flex-start;
    gap: var(--space-12);
    padding: var(--space-16);
    border-radius: var(--radius-control);
    font-size: var(--font-size-text-font-size);
    line-height: var(--font-size-text-line-height);
    text-align: start;
  }

  .notice[data-kind="could-not-sign-in"] {
    background-color: var(--color-negative-surface);
  }

  .notice[data-kind="too-many-attempts"] {
    background-color: var(--color-warning-surface);
  }

  .notice[data-kind="no-role"] {
    border: var(--stroke-1) solid var(--color-border);
    background-color: var(--color-surface-sunken);
  }

  .notice[data-kind="could-not-sign-in"] .tone,
  .notice[data-kind="could-not-sign-in"] .title {
    color: var(--color-negative);
  }

  .notice[data-kind="too-many-attempts"] .tone,
  .notice[data-kind="too-many-attempts"] .title {
    color: var(--color-warning);
  }

  .notice[data-kind="no-role"] .tone {
    color: var(--color-text-muted);
  }

  .tone {
    display: inline-flex;
  }

  .body {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    color: var(--color-text);
  }

  p {
    margin: 0;
  }

  .title {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-4);
    font-weight: var(--font-size-panel-title-font-weight);
  }

  .details,
  .request {
    color: var(--color-text-muted);
    font-size: var(--font-size-label-font-size);
    line-height: var(--font-size-label-line-height);
  }
</style>

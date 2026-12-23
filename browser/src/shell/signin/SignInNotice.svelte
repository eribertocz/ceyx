<!--
  The notice of a failed sign-in in the form (NAV-13.2, SGN-10.1, ERR-5.2): "Could not sign
  in" under its icon and the word `common.error` in `negative`, the sentence of what to do and the
  request identifier under `common.details`; "Too many attempts" in `warning`, with the icon `clock` and the seconds
  left (`signin.wait`) while there are any; "No role" in `text-muted`, with the icon `lock`. It
  never shows the code (ERR-5.5) and never takes the focus.
-->
<script lang="ts">
  import { Identifier, catalogInUse, textIn } from "../../base_components";
  import { Icon, type IconName } from "../../icons";
  import type { SignInNotice } from "./notice";
  import { titleOf, waitText } from "./screen";

  /** The properties of the notice. */
  interface Properties {
    /** What happened. */
    notice: SignInNotice;
    /** The seconds left of the wait of "Too many attempts". */
    seconds: number;
  }

  const properties: Properties = $props();

  /** The icon of each notice. */
  const ICONS: Readonly<Record<SignInNotice["kind"], IconName>> = {
    "could-not-sign-in": "circle-exclamation-point",
    "too-many-attempts": "clock",
    "no-role": "lock",
  };

  /** The tone of each notice. */
  const TONES: Readonly<Record<SignInNotice["kind"], "negative" | "warning" | "none">> = {
    "could-not-sign-in": "negative",
    "too-many-attempts": "warning",
    "no-role": "none",
  };

  const catalog = catalogInUse();
  const kind = $derived(properties.notice.kind);
</script>

<div class="notice ceyx-told" data-part="notice" data-kind={kind} data-tone={TONES[kind]}>
  <span class="tone"><Icon name={ICONS[kind]} /></span>
  <div class="ceyx-stack body">
    {#if kind === "could-not-sign-in"}
      <p class="title ceyx-strong tone">{textIn(catalog, "common.error")}</p>
    {/if}
    <p class={kind === "could-not-sign-in" ? "title ceyx-strong" : "title ceyx-strong tone"}>
      {textIn(catalog, titleOf(properties.notice))}
    </p>
    {#if properties.notice.kind === "could-not-sign-in"}
      <p class="ceyx-text">{textIn(catalog, "error.sign_failed.action")}</p>
      {#if properties.notice.request !== undefined}
        <p class="ceyx-second">{textIn(catalog, "common.details")}</p>
        <p class="ceyx-second ceyx-beside">
          <span>{textIn(catalog, { key: "common.request_id", arguments: { id: "" } }).trim()}</span>
          <Identifier value={properties.notice.request} />
        </p>
      {/if}
    {:else if properties.notice.kind === "too-many-attempts" && properties.seconds > 0}
      <p class="ceyx-text ceyx-changing" data-part="wait">
        {textIn(catalog, waitText(catalog, properties.seconds))}
      </p>
    {/if}
  </div>
</div>

<style>
  .notice {
    display: flex;
    align-items: flex-start;
    gap: var(--space-12);
    padding: var(--space-16);
  }

  .notice > .tone {
    display: inline-flex;
  }

  .body {
    gap: var(--space-4);
  }

  .title {
    margin: 0;
  }
</style>

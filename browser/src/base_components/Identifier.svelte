<!--
  An identifier for machines (DSG-11.6): an identity, a hash, a request identifier. Its first 8
  characters in the typeface of code, never cut with an ellipsis; whole for a screen reader and, on
  focus, in the tooltip of its quiet Button, `common.copy`, which copies it whole. Once copied, the
  icon of the Button is `check` for 2 s, and the polite live region says `common.copied`.
-->
<script lang="ts">
  import { onDestroy } from "svelte";

  import { shortIdentifier } from "./catalog/identifier";
  import IconButton from "./IconButton.svelte";
  import { voiceInUse } from "./voice";

  /** How long the Button shows that the identifier was copied, in milliseconds (DSG-11.6). */
  const COPIED = 2000;

  /** The properties of an identifier. */
  interface Properties {
    /** The identifier, whole. */
    value: string;
  }

  const { value }: Properties = $props();

  const say = voiceInUse();
  let isCopied = $state(false);
  let ending: ReturnType<typeof setTimeout> | undefined;

  onDestroy(() => {
    clearTimeout(ending);
  });

  /** Copies the identifier whole; a browser that refuses leaves the Button as it was. */
  async function copy(): Promise<void> {
    try {
      await navigator.clipboard.writeText(value);
    } catch {
      return;
    }
    say("common.copied");
    isCopied = true;
    clearTimeout(ending);
    ending = setTimeout(() => {
      isCopied = false;
    }, COPIED);
  }
</script>

<span class="ceyx-identifier">
  <span aria-hidden="true">{shortIdentifier(value)}</span>
  <span class="ceyx-hidden">{value}</span>
  <IconButton
    text={{ key: "common.copy", arguments: { name: value } }}
    icon={isCopied ? "check" : "copy"}
    emphasis="quiet"
    tooltip="end"
    onActivate={() => void copy()}
  />
</span>

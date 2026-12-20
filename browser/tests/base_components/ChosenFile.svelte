<!--
  A File chooser that keeps the file chosen, for the tests of the chooser: ZIP files of up to
  5 MB, in the formats `en-US`.
-->
<script lang="ts">
  import { FileChooser } from "../../src/base_components";

  interface Properties {
    disabled?: boolean;
  }

  const { disabled = false }: Properties = $props();

  let chosen = $state<File | undefined>(undefined);
</script>

<FileChooser
  label="preferences.language"
  kinds={{ endings: [".zip"], shown: "ZIP" }}
  largestBytes={5_000_000}
  formats="en-US"
  {chosen}
  {disabled}
  onChoose={(file) => (chosen = file)}
/>

<!--
  A refusal at the top of the Buttons of a dialog (NAV-19.1, DSG-6.4): in `negative`, with its icon
  and the word "Error", then the text of its code (ERR-5.10).
-->
<script lang="ts">
  import { FieldError, type Text } from "../../base_components";

  /** The properties of the line of a refusal. */
  interface Properties {
    /** The text of the code. */
    text: Text;
  }

  const { text }: Properties = $props();
</script>

<FieldError message={text} />

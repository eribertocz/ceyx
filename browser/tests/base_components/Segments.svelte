<!-- A Segmented control of three options, whose value follows what is chosen. -->
<script lang="ts">
  import { SegmentedControl } from "../../src/base_components";

  /** The properties of the control of a test. */
  interface Properties {
    /** Told each option chosen. */
    onChoose: (value: string) => void;
  }

  const { onChoose }: Properties = $props();

  let value: "list" | "cards" | "open" = $state("cards");
</script>

<SegmentedControl
  label="folders.view"
  options={[
    { value: "list", text: "folders.view.list", icon: "list" },
    { value: "cards", text: "folders.view.cards" },
    { value: "open", text: "admin.library.open_folder", disabled: true },
  ]}
  {value}
  onChoose={(chosen) => {
    value = chosen;
    onChoose(chosen);
  }}
/>

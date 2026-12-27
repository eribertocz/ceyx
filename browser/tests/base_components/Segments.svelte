<!-- A Segmented control of three options, whose value follows what is chosen. -->
<script lang="ts">
  import { SegmentedControl } from "../../src/base_components";

  /** The properties of the control of a test. */
  interface Properties {
    /** Told each option chosen. */
    onChoose: (value: string) => void;
  }

  const { onChoose }: Properties = $props();

  type View = "list" | "cards" | "open";

  /** What the screen holds, made anew when anything of it changes, as the Shell does. */
  let around: { readonly value: View } = $state.raw({ value: "cards" });
</script>

<SegmentedControl
  label="folders.view"
  options={[
    { value: "list", text: "folders.view.list", icon: "list" },
    { value: "cards", text: "folders.view.cards" },
    { value: "open", text: "admin.library.open_folder", disabled: true },
  ]}
  value={around.value}
  onChoose={(chosen) => {
    around = { value: chosen };
    onChoose(chosen);
  }}
/>
<button type="button" onclick={() => (around = { ...around })}>Change what is around it</button>

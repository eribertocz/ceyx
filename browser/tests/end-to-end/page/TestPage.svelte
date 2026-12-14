<!--
  The page made only for the tests in a real browser (TST-2.5 kinds 9 to 11): a main landmark
  with one button, which shows its `label` as its name, and a status that shows how many times
  it was pressed. It proves
  that a check presses a control by pointer, by touch and by keyboard, and checks its role, its
  name and the rules of WCAG 2.2 AA, until the application mounts its own screens.
-->
<script lang="ts">
  /** The properties of the page. */
  interface Properties {
    /** The text and the accessible name of the button. */
    label: string;
  }

  const { label }: Properties = $props();

  let presses = $state(0);
</script>

<main>
  <button type="button" onclick={() => (presses += 1)}>{label}</button>
  <output>{presses}</output>
</main>

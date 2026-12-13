<!--
  A component made only for the unit tests of components (CIN-1.4): a button named by its
  `label` that counts its presses and shows the count. It proves that a test mounts a Svelte
  component in the document, presses it and reads what it draws.
-->
<script lang="ts">
  /** The properties of the component. */
  interface Properties {
    /** The accessible name of the button. */
    label: string;
  }

  const { label }: Properties = $props();

  let presses = $state(0);
</script>

<button type="button" aria-label={label} onclick={() => (presses += 1)}>{presses}</button>

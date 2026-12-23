<!--
  The initials of a person in a circle (NAV-14.2, NAV-21.11): decoration, since the name stands
  beside it.
-->
<script lang="ts">
  import { initialsOf } from "./catalog/initials";

  /** The properties of the initials. */
  interface Properties {
    /** The name of the person. */
    name: string;
  }

  const { name }: Properties = $props();
</script>

<span class="ceyx-initials" aria-hidden="true">{initialsOf(name)}</span>

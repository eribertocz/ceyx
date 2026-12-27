<!-- The person's menu of a screen that has a shortcut (NAV-1.5), which no screen has yet. -->
<script lang="ts">
  import { provideCatalog } from "../../../src/base_components";
  import PersonMenu from "../../../src/shell/frame/PersonMenu.svelte";
  import { catalogOf } from "../../../src/texts";

  /** The properties of the menu. */
  interface Properties {
    /** What "Sign out" does. */
    onSignOut: () => void;
  }

  const { onSignOut }: Properties = $props();

  provideCatalog(catalogOf("en"));
</script>

<PersonMenu
  person="Mariana Rojas"
  help={undefined}
  shortcuts={[{ text: "frame.search", keys: "Ctrl+K" }]}
  {onSignOut}
/>

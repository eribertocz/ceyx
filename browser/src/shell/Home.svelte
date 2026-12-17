<!--
  The screen Home of 0.2.0 (NAV-1.1): its title, the `h1` of the screen (NAV-6.6), the one key
  `screen.home` (NAV-1.6). What it lists enters with NAV-12.
-->
<script lang="ts">
  import { catalogInUse, textIn } from "../base_components";

  const catalog = catalogInUse();
</script>

<h1 class="title">{textIn(catalog, "screen.home")}</h1>

<style>
  .title {
    margin: 0;
    font-size: var(--font-size-title-font-size);
    font-weight: var(--font-size-title-font-weight);
    line-height: var(--font-size-title-line-height);
  }
</style>

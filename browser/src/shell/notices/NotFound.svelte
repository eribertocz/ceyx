<!--
  The notice screen "Not found" (NAV-1.1, NAV-1.3): one screen, with one text, for an address that
  names no screen and for an item that does not exist, that the person may not view or that is in
  the trash bin, so that the existence of an item is never revealed (PRI-8). What happened, as the
  `h1` of the screen; what to do; and the Link `notice.go_home` to `/` (NAV-1.7).
-->
<script lang="ts">
  import { Link, Tile, catalogInUse, textIn } from "../../base_components";

  const catalog = catalogInUse();
</script>

<div class="notice ceyx-panel">
  <Tile icon="search" size="large" tone="folder" />
  <h1 class="ceyx-title">{textIn(catalog, "notice.not_found.title")}</h1>
  <p class="ceyx-muted">{textIn(catalog, "notice.not_found.action")}</p>
  <p class="ceyx-text"><Link text="notice.go_home" href="/" /></p>
</div>

<style>
  .notice {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-12);
    padding: var(--space-48) var(--space-24);
    text-align: center;
  }
</style>

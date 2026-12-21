<!--
  The notice screen "Not found" (NAV-1.1, NAV-1.3): one screen, with one text, for an address that
  names no screen and for an item that does not exist, that the person may not view or that is in
  the trash bin, so that the existence of an item is never revealed (PRI-8). What happened, as the
  `h1` of the screen; what to do; and the Link `notice.go_home` to `/` (NAV-1.7).
-->
<script lang="ts">
  import { Link, catalogInUse, textIn } from "../../base_components";

  const catalog = catalogInUse();
</script>

<h1 class="title">{textIn(catalog, "notice.not_found.title")}</h1>
<p>{textIn(catalog, "notice.not_found.action")}</p>
<p><Link text="notice.go_home" href="/" /></p>

<style>
  .title {
    margin: 0;
    font-size: var(--font-size-title-font-size);
    font-weight: var(--font-size-title-font-weight);
    line-height: var(--font-size-title-line-height);
  }
</style>

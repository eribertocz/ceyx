<!--
  The line of a server that is read-only (REL-6.3): the icon `lock` and `frame.read_only`, in the
  look of a warning. It cannot be closed and never takes the focus; the live region of the screen
  says it (NAV-6.9), so it is no live region of its own.
-->
<script lang="ts">
  import { catalogInUse, textIn } from "../../base_components";
  import { Icon } from "../../icons";

  const catalog = catalogInUse();
</script>

<p class="line ceyx-told ceyx-text ceyx-arrives" data-tone="warning" data-component="read-only">
  <span class="tone"><Icon name="lock" /></span>
  <span>{textIn(catalog, "frame.read_only")}</span>
</p>

<style>
  .line {
    display: flex;
    align-items: center;
    gap: var(--space-12);
    box-sizing: border-box;
    min-block-size: var(--row-comfortable);
    margin: 0;
    padding: var(--space-8) var(--space-16);
  }

  .tone {
    display: inline-flex;
  }
</style>

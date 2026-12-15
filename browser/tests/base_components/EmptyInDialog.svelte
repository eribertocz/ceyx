<!--
  A dialog that holds the state Empty, for design-system test case 42: "No results" alone, and the
  Close of the dialog, which closes it.
-->
<script lang="ts">
  import { Button, Dialog, EmptyState } from "../../src/base_components";

  let open = $state(true);
</script>

<Dialog title="screen.preferences" {open} onClose={() => (open = false)}>
  <EmptyState place="dialog" />
  <Button text="common.close" onActivate={() => (open = false)} />
</Dialog>

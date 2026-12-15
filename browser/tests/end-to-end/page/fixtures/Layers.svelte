<!--
  Layers inside layers, for Escape (NAV-10.2) and the focus when a layer closes (DSG-5.8): a
  dialog that holds a menu, and the alert dialog of the session warning (SGN-4.7).
-->
<script lang="ts">
  import { Button, Dialog, MenuButton } from "../../../../src/base_components";

  let dialogOpen = $state(false);
  let alertOpen = $state(false);
  let last = $state("");
</script>

<output data-testid="last">{last}</output>
<Button text="screen.preferences" onActivate={() => (dialogOpen = true)} />
<Button text="frame.menu.sign_out" onActivate={() => (alertOpen = true)} />
<Dialog title="screen.preferences" open={dialogOpen} onClose={() => (dialogOpen = false)}>
  <MenuButton
    text="frame.more"
    acts={[
      { value: "help", text: "frame.menu.help" },
      { value: "shortcuts", text: "frame.menu.shortcuts" },
    ]}
    onAct={(value) => (last = value)}
  />
  <Button text="common.close" onActivate={() => (dialogOpen = false)} />
</Dialog>
<Dialog
  kind="alertdialog"
  title={{ key: "session.ending.minutes", arguments: { minutes: { count: 2, shown: "2" } } }}
  open={alertOpen}
  onClose={() => (alertOpen = false)}
>
  <Button text="common.continue" onActivate={() => (alertOpen = false)} />
</Dialog>

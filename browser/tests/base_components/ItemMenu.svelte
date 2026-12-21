<!--
  An item menu of NAV-18.4 for its tests: the icon alone, a separator before Rename and Delete, a
  disabled Pin with its reason, and a button that opens the menu as Shift+F10 on a row does.
-->
<script lang="ts">
  import { MenuButton } from "../../src/base_components";

  let menu: MenuButton | undefined = $state();
  let acted = $state("");
</script>

<output data-testid="acted">{acted}</output>
<button type="button" onclick={() => menu?.openMenu()}>Open from the row</button>
<MenuButton
  bind:this={menu}
  text={{ key: "item.menu", arguments: { name: "Budget review" } }}
  icon="ellipsis"
  acts={[
    { value: "favorite", text: "item.favorite.add" },
    { value: "pin", text: "item.pin.add", disabled: true, why: "item.pin.full" },
    { value: "rename", text: "item.rename", separated: true },
    { value: "delete", text: "item.delete", separated: true },
  ]}
  onAct={(value) => (acted = value)}
/>

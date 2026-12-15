<!--
  A list whose items each remove themselves, for where the focus goes after a removal (DSG-5.8).
-->
<script lang="ts">
  import { tick } from "svelte";

  import { Button, catalogInUse, focusAfterRemoval, textIn } from "../../../../src/base_components";

  const catalog = catalogInUse();
  let items = $state([0, 1, 2]);

  async function remove(item: number): Promise<void> {
    const holder = document.activeElement?.closest("li") ?? null;
    const target = holder === null ? null : focusAfterRemoval(holder);
    items = items.filter((kept) => kept !== item);
    await tick();
    target?.focus();
  }
</script>

<section>
  <h2>{textIn(catalog, "screen.home")}</h2>
  <ul>
    {#each items as item (item)}
      <li>
        <Button
          text={{ key: "common.request_id", arguments: { id: String(item) } }}
          onActivate={() => remove(item)}
        />
      </li>
    {/each}
  </ul>
</section>

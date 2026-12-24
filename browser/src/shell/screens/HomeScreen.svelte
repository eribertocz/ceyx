<!--
  Home (NAV-17, NAV-21.3) as a screen of the frame, with the menus of its items, their dialogs and
  their stars, from the view of folders (NAV-18.4, NAV-19, NAV-21.5).
-->
<script lang="ts">
  import { onDestroy } from "svelte";

  import { ItemActions, type DialogDone } from "../../administration/folders/actions.svelte";
  import DialogHost from "../../administration/folders/DialogHost.svelte";
  import { noticeDeleted, saidAfter } from "../../administration/folders/done";
  import type { LibraryItem } from "../../administration/folders/items";
  import ItemMenu from "../../administration/folders/ItemMenu.svelte";
  import type { ItemAct } from "../../administration/folders/menu";
  import type { FolderPorts } from "../../administration/folders/ports";
  import { touchedBy } from "../../administration/folders/touched";
  import type { HomeItem } from "../home";
  import Home from "../home/Home.svelte";
  import { homeSource } from "../home/source";
  import type { ScreenProperties } from "./context";

  const { context }: ScreenProperties = $props();

  let round = $state(0);
  /** What the menu of an item acts with, once the person and what they may do are read. */
  const acting = $derived(
    context.ports === undefined
      ? undefined
      : {
          ports: context.ports,
          actions: new ItemActions(context.ports, () => (round += 1)),
          folders: context.visit.folders(context.ports),
        },
  );

  /** An act of the menu of an item; the dialogs that need the folders ask for them. */
  function act(item: HomeItem, chosen: ItemAct): void {
    if (chosen === "move" || chosen === "access") {
      void acting?.folders.open(undefined, true);
    }
    acting?.actions.act(item, chosen);
  }

  /** The dialog closed: no more folders are asked for. */
  function close(): void {
    acting?.folders.leave();
    acting?.actions.close();
  }

  onDestroy(() => {
    acting?.folders.leave();
  });

  /** A dialog did its act: it is said, and Home reads its items again (NAV-19.1). */
  function done(ports: FolderPorts, finished: DialogDone, before: LibraryItem): void {
    void acting?.folders.touched(touchedBy(before, finished.item));
    close();
    const said = saidAfter(finished);
    if (said === undefined) {
      noticeDeleted(ports, finished.item, () => (round += 1));
    } else {
      ports.voice.done(said);
    }
    round += 1;
  }
</script>

{#snippet menu(item: HomeItem)}
  <ItemMenu {item} parentMay={[]} lists={context.lists} onAct={act} />
{/snippet}

<Home
  source={homeSource(context)}
  {round}
  {menu}
  onStar={(item) => acting?.actions.act(item, "unfavorite")}
/>
{#if acting?.actions.dialog !== undefined}
  <DialogHost
    dialog={acting.actions.dialog}
    tree={acting.folders.drawn}
    onOpenLevel={(folder) => void acting.folders.foldersOf(folder)}
    ports={acting.ports}
    onDone={(finished, before) => done(acting.ports, finished, before)}
    onClose={close}
  />
{/if}

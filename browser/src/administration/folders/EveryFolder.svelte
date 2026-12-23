<!--
  Every folder of the installation (NAV-21.10), as a List with columns in the order of the tree,
  each with its depth as an indent, who has access to it, and its menu; a personal folder says so,
  and its menu gives it to another person (NAV-15.4). Choosing the name of a folder opens it in the
  place of the list. Under 640 px who has access stands under the name.
-->
<script lang="ts">
  import { onDestroy, untrack } from "svelte";

  import {
    Button,
    ListWithColumns,
    MenuButton,
    Tile,
    catalogInUse,
    textIn,
  } from "../../base_components";
  import type { FolderDocument } from "../../server_client/calls/index";
  import { LEVEL_TEXTS } from "./grants";
  import Issuer from "./Issuer.svelte";
  import ItemMenu from "./ItemMenu.svelte";
  import { folderItem, iconOf, type LibraryItem } from "./items";
  import { rowMenuButton } from "./keys";
  import type { ItemAct } from "./menu";
  import type { FolderPorts } from "./ports";
  import { foldersInOrder, type FolderTree, type PlacedFolder } from "./tree";
  import { FolderAccess } from "./who.svelte";

  /** A column of the list. */
  type Column = "name" | "who";

  /** The properties of the list. */
  interface Properties {
    /** The tree of every folder; none while it is read. */
    tree: FolderTree | undefined;
    /** What the area is drawn with. */
    ports: FolderPorts;
    /** Whether who has access stands under the name (under 640 px). */
    narrow: boolean;
    /** What choosing the name of a folder does. */
    onOpen: (folder: FolderDocument) => void;
    /** What is done when an act of a menu is chosen. */
    onAct: (item: LibraryItem, act: ItemAct) => void;
    /** What `admin.people.reassign` does on a personal folder. */
    onReassign: (folder: FolderDocument) => void;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  const access = new FolderAccess(untrack(() => properties.ports.calls));
  const rows = $derived(properties.tree === undefined ? [] : foldersInOrder(properties.tree));
  const columns = $derived([
    { key: "name" as const, header: "folders.name" as const },
    ...(properties.narrow ? [] : [{ key: "who" as const, header: "admin.folders.who" as const }]),
  ]);

  $effect.pre(() => {
    const { tree } = properties;
    if (tree !== undefined) {
      untrack(() => {
        access.follow(tree);
      });
    }
  });

  onDestroy(() => {
    access.stop();
  });

  /** The actions the parent of `folder` holds, or the person's capabilities at the top. */
  function parentMayOf(folder: FolderDocument): readonly string[] {
    const parent = folder.parent?.text;
    const above = parent === undefined ? undefined : properties.tree?.byId.get(parent);
    return above?.may ?? properties.ports.may;
  }

  /** Who has access to `folder`, as a list of the person's language; none while it is read. */
  function whoText(folder: FolderDocument): string | undefined {
    if (folder.kind === "personal") {
      return textIn(catalog, "folders.personal");
    }
    const grants = access.of(folder);
    if (grants === undefined || grants.length === 0) {
      return grants === undefined ? undefined : textIn(catalog, "admin.folders.nobody");
    }
    const levels = grants.map(({ group, level }) =>
      textIn(catalog, {
        key: "admin.folders.level",
        arguments: { group, level: textIn(catalog, LEVEL_TEXTS[level]) },
      }),
    );
    return new Intl.ListFormat(catalog.pluralLanguage, { type: "conjunction" }).format(levels);
  }

  /** Opens the menu of the row of the event's target, as Shift+F10 and the Menu key ask. */
  function onKeyDown(event: KeyboardEvent): void {
    const button = rowMenuButton(event);
    if (button !== undefined) {
      event.preventDefault();
      button.click();
    }
  }
</script>

{#snippet who(folder: FolderDocument)}
  {@const text = whoText(folder)}
  {#if text === undefined}
    <span class="ceyx-skeleton line"></span>
  {:else}
    <span class="ceyx-second ceyx-arrives">{text}</span>
  {/if}
{/snippet}

<!-- svelte-ignore a11y_no_static_element_interactions: Shift+F10 and the Menu key open the menu of the row, whose button is the control (NAV-18.4) -->
<div class="folders" onkeydown={onKeyDown}>
  <ListWithColumns
    label="admin.area.folders"
    {columns}
    items={rows}
    keyOf={({ folder }: PlacedFolder) => folder.id.text}
    levelOf={({ level }: PlacedFolder) => level}
    loading={properties.tree === undefined}
    lines={properties.narrow && properties.ports.severalIssuers ? 3 : 2}
    empty={{ cause: "folders.empty", icon: "folder-open" }}
    onView={(inView: readonly PlacedFolder[]) => access.view(inView.map(({ folder }) => folder))}
  >
    {#snippet lead({ folder }: PlacedFolder)}
      <Tile icon={iconOf(folderItem(folder))} tone="folder" />
    {/snippet}
    {#snippet acts({ folder }: PlacedFolder)}
      {#if folder.kind === "personal"}
        <MenuButton
          text={{ key: "item.menu", arguments: { name: folder.name } }}
          icon="ellipsis"
          look="quiet"
          acts={[{ value: "reassign", text: "admin.people.reassign", icon: "folder-output" }]}
          onAct={() => properties.onReassign(folder)}
        />
      {:else}
        <ItemMenu
          item={folderItem(folder)}
          parentMay={parentMayOf(folder)}
          lists={properties.ports.lists()}
          onAct={properties.onAct}
        />
      {/if}
    {/snippet}
    {#snippet cell({ folder, level }: PlacedFolder, column: Column)}
      {#if column === "name"}
        <span class="ceyx-stack" data-item={folder.id.text}>
          <Button
            text={{ content: folder.name }}
            emphasis="name"
            onActivate={() => properties.onOpen(folder)}
          />
          <span class="ceyx-hidden">
            {textIn(catalog, { key: "admin.folders.depth", arguments: { level: String(level) } })}
          </span>
          {#if folder.owner !== undefined}
            <Issuer id={folder.owner} ports={properties.ports} />
          {/if}
          {#if properties.narrow}{@render who(folder)}{/if}
        </span>
      {:else}
        {@render who(folder)}
      {/if}
    {/snippet}
  </ListWithColumns>
</div>

<style>
  .folders {
    min-inline-size: 0;
  }

  .line {
    inline-size: calc(var(--space-48) * 3);
    max-inline-size: 100%;
    /* The line of the text it stands for, so that nothing moves when the text comes (UXQ-1.2). */
    block-size: var(--space-12);
    margin-block: var(--space-4);
  }
</style>

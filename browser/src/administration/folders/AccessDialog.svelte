<!--
  Who can view, edit and manage (NAV-19.6, ROL-3.7, ADM-1.3): a List with columns of the folder's
  `effective` grants (group, level, where it comes from), then its own `grants`, each with a Select
  of the level and an Icon button `access.remove`, then the Text field `access.group`, a Select
  `access.level` and the Button `access.add`. The Primary Button `dialog.access.check` tries the
  whole list and shows what it would change (NAV-19.7); then `dialog.access.confirm` sends it. Any
  change to the list goes back to `dialog.access.check`. Under 640 px the list shows the group with
  the level under it (NAV-19.10).
-->
<script lang="ts">
  import { untrack } from "svelte";

  import {
    Button,
    Dialog,
    IconButton,
    ListWithColumns,
    Select,
    TextField,
    catalogInUse,
    textIn,
  } from "../../base_components";
  import { widthOf } from "../../design_layer";
  import type { AccessPreviewDocument, Grant, GrantLevel } from "../../server_client/calls/index";
  import { setGrants, tryGrants } from "./acts";
  import DialogButtons from "./DialogButtons.svelte";
  import {
    GRANT_LEVELS,
    LEVEL_TEXTS,
    MOST_GRANTS,
    chosenLevel,
    effectiveRows,
    grantsOf,
    withGrant,
    withLevel,
    withoutGrant,
    type EffectiveRow,
  } from "./grants";
  import { nameOf, nothingToDo, type LibraryItem } from "./items";
  import type { FolderPorts } from "./ports";
  import PreviewLists from "./PreviewLists.svelte";
  import { sayPreview, shownPreview } from "./preview";
  import { ActRun } from "./run.svelte";
  import { folderNameIn, type FolderTree } from "./tree";

  /** The properties of the dialog of access. */
  interface Properties {
    /** The shared folder. */
    item: LibraryItem;
    /** The tree of folders, for the names of the folders grants come from. */
    tree: FolderTree;
    /** What the dialog is drawn with. */
    ports: FolderPorts;
    /** Reads the item again after a refusal because it changed, in the place of `item`. */
    readAgain: () => Promise<void>;
    /** What is done once the grants are changed, with the folder after it. */
    onDone: (item: LibraryItem) => void;
    /** What is done when it closes without the change. */
    onClose: () => void;
  }

  const properties: Properties = $props();

  /** The Empty state of the list, never drawn: its line takes the place of the list. */
  const EMPTY_STATE = {
    empty: { cause: "preview.none", action: "dialog.cancel", onAction: nothingToDo },
  } as const;

  const catalog = catalogInUse();
  let viewportWidth = $state(globalThis.innerWidth);
  let grants: readonly Grant[] = $state(untrack(() => grantsOf(properties.item)));
  let group = $state("");
  let level: GrantLevel = $state("view");
  let preview: AccessPreviewDocument | undefined = $state();
  const run = new ActRun(
    ["grants"],
    untrack(() => properties.readAgain),
  );

  const narrow = $derived(widthOf(viewportWidth) === "narrow");
  const full = $derived(grants.length >= MOST_GRANTS);
  const levelOptions = GRANT_LEVELS.map((each) => ({ value: each, text: LEVEL_TEXTS[each] }));
  const effective = $derived(
    effectiveRows(properties.item, (id) => properties.tree.byId.get(id)?.name),
  );
  const columns = $derived(
    narrow
      ? [{ key: "group" as const, header: "access.group" as const }]
      : [
          { key: "group" as const, header: "access.group" as const },
          { key: "level" as const, header: "access.level" as const },
          { key: "from" as const, header: "access.source" as const },
        ],
  );
  const shown = $derived(
    preview === undefined
      ? undefined
      : shownPreview(preview, {
          nameOf: (id) => folderNameIn(properties.tree, id),
          levelName: (each) => textIn(catalog, LEVEL_TEXTS[each]),
          formats: properties.ports.formats,
        }),
  );

  /** Changes the list to `next`, going back to the check. */
  function change(next: readonly Grant[]): void {
    grants = next;
    preview = undefined;
    run.clear();
  }

  /** Checks the list, then, once checked, sends it. */
  async function act(): Promise<void> {
    if (preview === undefined) {
      preview = await run.send(() => tryGrants(properties.ports.calls, properties.item, grants));
      if (shown !== undefined) {
        sayPreview(shown, properties.ports.voice.say);
      }
      return;
    }
    const done = await run.send(() => setGrants(properties.ports.calls, properties.item, grants));
    if (done !== undefined) {
      properties.onDone(done);
    }
  }
</script>

<svelte:window bind:innerWidth={viewportWidth} />

<Dialog
  title={{ key: "dialog.access.title", arguments: { name: nameOf(properties.item) } }}
  open={true}
  onClose={properties.onClose}
>
  {#if effective.length > 0}
    <ListWithColumns
      label={{ key: "dialog.access.title", arguments: { name: nameOf(properties.item) } }}
      {columns}
      items={effective}
      keyOf={(row: EffectiveRow) => `${row.group} ${row.level}`}
      rowsInView={5}
      {...EMPTY_STATE}
    >
      {#snippet cell(row: EffectiveRow, column: "group" | "level" | "from")}
        {#if column === "group"}
          <span class="stack">
            <span>{row.group}</span>
            {#if narrow}<span class="under">{textIn(catalog, LEVEL_TEXTS[row.level])}</span>{/if}
          </span>
        {:else if column === "level"}
          {textIn(catalog, LEVEL_TEXTS[row.level])}
        {:else if row.from.kind === "here"}
          {textIn(catalog, "access.here")}
        {:else}
          {textIn(catalog, { key: "access.from", arguments: { name: row.from.name } })}
        {/if}
      {/snippet}
    </ListWithColumns>
  {/if}
  <ul class="grants">
    {#each grants as grant (grant.group)}
      <li class="grant">
        <span class="group">{grant.group}</span>
        <Select
          label="access.level"
          options={levelOptions}
          value={grant.level}
          onChoose={(value) =>
            change(withLevel(grants, grant.group, chosenLevel(value, grant.level)))}
        />
        <IconButton
          text={{ key: "access.remove", arguments: { name: grant.group } }}
          icon="x"
          onActivate={() => change(withoutGrant(grants, grant.group))}
        />
      </li>
    {/each}
  </ul>
  <div class="new">
    <TextField
      label="access.group"
      value={group}
      status={full ? "disabled" : "enabled"}
      error={run.under("grants")}
      onInput={(value) => {
        group = value;
      }}
    />
    <Select
      label="access.level"
      options={levelOptions}
      value={level}
      disabled={full}
      onChoose={(value) => (level = chosenLevel(value, level))}
    />
    <Button
      text="access.add"
      status={full ? "disabled" : "enabled"}
      onActivate={() => {
        change(withGrant(grants, group, level));
        group = "";
      }}
    />
  </div>
  {#if full}
    <p class="line">{textIn(catalog, "access.full")}</p>
  {/if}
  {#if shown !== undefined}
    <PreviewLists preview={shown} />
  {/if}
  <DialogButtons
    act={preview === undefined ? "dialog.access.check" : "dialog.access.confirm"}
    enabled={true}
    sending={run.sending}
    refusal={run.atTop}
    onAct={() => void act()}
    onCancel={properties.onClose}
  />
</Dialog>

<style>
  .grants {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .grant,
  .new {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--space-8);
  }

  .group {
    flex: 1;
    align-self: center;
  }

  .new > :global(:first-child) {
    flex: 1;
  }

  .stack {
    display: flex;
    flex-direction: column;
  }

  .under,
  .line {
    margin: 0;
    color: var(--color-text-muted);
  }
</style>

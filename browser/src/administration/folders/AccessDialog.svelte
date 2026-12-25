<!--
  Who can view, edit and manage (NAV-19.6, ROL-3.7, ADM-1.3): a List with columns of the folder's
  `effective` grants (group, level, where it comes from), then its own `grants`, each with a Select
  of the level and an Icon button `access.remove`, then the Text field `access.group`, a Select
  `access.level` and the Button `access.add`. Each change to the list
  asks by itself what it would change and shows it (NAV-19.7, NAV-21.7); the Primary Button
  `dialog.access.confirm`, disabled until the answer to exactly that list is on screen, sends it. Under 640 px the list shows the group with
  the level under it (NAV-19.10).
-->
<script lang="ts">
  import { onDestroy, untrack } from "svelte";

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
  import { nameOf, type LibraryItem } from "./items";
  import type { FolderPorts } from "./ports";
  import PreviewLists from "./PreviewLists.svelte";
  import { sayPreview, shownPreview, type ShownPreview } from "./preview";
  import { ActRun } from "./run.svelte";
  import { TriedAct } from "./tried.svelte";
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

  const catalog = catalogInUse();
  let viewportWidth = $state(globalThis.innerWidth);
  let grants: readonly Grant[] = $state(untrack(() => grantsOf(properties.item)));
  let group = $state("");
  let level: GrantLevel = $state("view");
  const run = new ActRun(
    ["grants"],
    untrack(() => properties.readAgain),
  );
  const tried = new TriedAct<AccessPreviewDocument>(
    ["grants"],
    untrack(() => properties.readAgain),
    (answer) => {
      sayPreview(previewOf(answer), properties.ports.voice.say);
    },
  );

  const narrow = $derived(widthOf(viewportWidth) === "narrow");
  /** The refusal of what was tried that names the group, under its field. */
  const underGroup = $derived(tried.refusal?.field === undefined ? undefined : tried.refusal.text);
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
  const shown = $derived(tried.answer === undefined ? undefined : previewOf(tried.answer));

  /** What the dialog shows of `answer`. */
  function previewOf(answer: AccessPreviewDocument): ShownPreview {
    return shownPreview(answer, {
      nameOf: (id) => folderNameIn(properties.tree, id),
      levelName: (each) => textIn(catalog, LEVEL_TEXTS[each]),
      formats: properties.ports.formats,
    });
  }

  /** Changes the list to `next`, and asks what it would change. */
  function change(next: readonly Grant[]): void {
    if (next !== grants) {
      grants = next;
      run.clear();
      ask();
    }
  }

  /** Adds the group typed, at the level chosen. */
  function add(): void {
    change(withGrant(grants, group, level));
    group = "";
  }

  /** Asks what the list would change. */
  function ask(): void {
    tried.choose(() => tryGrants(properties.ports.calls, properties.item, grants));
  }

  onDestroy(() => {
    tried.stop();
  });

  /** Sends the list; refused because the folder changed, what it would change is asked again. */
  async function act(): Promise<void> {
    const done = await run.send(() => setGrants(properties.ports.calls, properties.item, grants));
    if (done !== undefined) {
      properties.onDone(done);
    } else if (run.refusal?.changed === true) {
      ask();
    }
  }
</script>

<svelte:window bind:innerWidth={viewportWidth} />

<Dialog
  title={{ key: "dialog.access.title", arguments: { name: nameOf(properties.item) } }}
  icon="users"
  open={true}
  onClose={properties.onClose}
>
  {#if effective.length > 0}
    <ListWithColumns
      label={{ key: "dialog.access.title", arguments: { name: nameOf(properties.item) } }}
      look="inside"
      {columns}
      items={effective}
      keyOf={(row: EffectiveRow) => `${row.group} ${row.level}`}
    >
      {#snippet cell(row: EffectiveRow, column: "group" | "level" | "from")}
        {#if column === "group"}
          <span class="ceyx-stack">
            <span class="ceyx-strong">{row.group}</span>
            {#if narrow}<span class="ceyx-second">
                {textIn(catalog, LEVEL_TEXTS[row.level])}
              </span>{/if}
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
        <span class="group ceyx-strong">{grant.group}</span>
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
          emphasis="quiet"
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
      error={run.under("grants") ?? underGroup}
      onInput={(value) => {
        group = value;
      }}
      onEnter={add}
    />
    <Select
      label="access.level"
      options={levelOptions}
      value={level}
      disabled={full}
      onChoose={(value) => (level = chosenLevel(value, level))}
    />
    <Button text="access.add" status={full ? "disabled" : "enabled"} onActivate={add} />
  </div>
  {#if full}
    <p class="ceyx-muted">{textIn(catalog, "access.full")}</p>
  {/if}
  {#if tried.isWaiting || shown !== undefined}
    <PreviewLists preview={shown} />
  {/if}
  {#snippet buttons()}
    <DialogButtons
      act="dialog.access.confirm"
      enabled={shown !== undefined && group.trim() === ""}
      sending={run.sending}
      refusal={run.atTop ?? (underGroup === undefined ? tried.refusal?.text : undefined)}
      onAct={() => void act()}
      onCancel={properties.onClose}
    />
  {/snippet}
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
    flex: 1 1 calc(var(--space-48) * 4);
  }
</style>

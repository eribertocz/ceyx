<!--
  Tags (NAV-19.4): the tags of the entry as a `list`, each with an Icon button
  `dialog.tags.remove` (icon `x`); the Text field `dialog.tags.new` and the Button
  `dialog.tags.add`; with 20 tags the field is disabled, with the line `dialog.tags.full` under it.
  The Primary Button `dialog.tags.save` sends `set_tags` with the whole list.
-->
<script lang="ts">
  import { untrack } from "svelte";

  import {
    Button,
    Chip,
    Dialog,
    IconButton,
    TextField,
    catalogInUse,
    textIn,
  } from "../../base_components";
  import { setTags } from "./acts";
  import DialogButtons from "./DialogButtons.svelte";
  import { nameOf, type LibraryItem } from "./items";
  import type { FolderPorts } from "./ports";
  import { ActRun } from "./run.svelte";
  import { LONGEST_TAG, tagsFull, tagsOf, withTag, withoutTag } from "./tags";

  /** The properties of the dialog of tags. */
  interface Properties {
    /** The entry. */
    item: LibraryItem;
    /** What the dialog is drawn with. */
    ports: FolderPorts;
    /** Reads the item again after a refusal because it changed, in the place of `item`. */
    readAgain: () => Promise<void>;
    /** What is done once the tags are saved, with the entry after it. */
    onDone: (item: LibraryItem) => void;
    /** What is done when it closes without saving. */
    onClose: () => void;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  let tags: readonly string[] = $state(untrack(() => tagsOf(properties.item)));
  let typed = $state("");
  const full = $derived(tagsFull(tags));
  const run = new ActRun(
    ["tags"],
    untrack(() => properties.readAgain),
  );

  /** Adds the tag typed, when it can be added. */
  function add(): void {
    tags = withTag(tags, typed);
    typed = "";
    run.clear();
  }

  /** Sends the whole list, with the tag typed and not added yet: nothing typed is lost (UXQ-1.6). */
  async function save(): Promise<void> {
    tags = withTag(tags, typed);
    typed = "";
    const done = await run.send(() => setTags(properties.ports.calls, properties.item, tags));
    if (done !== undefined) {
      properties.onDone(done);
    }
  }
</script>

<Dialog
  title={{ key: "dialog.tags.title", arguments: { name: nameOf(properties.item) } }}
  icon="tag"
  open={true}
  onClose={properties.onClose}
>
  {#if tags.length > 0}
    <ul class="tags">
      {#each tags as tag (tag)}
        <li>
          <Chip text={{ content: tag }} tone="tag">
            <IconButton
              text={{ key: "dialog.tags.remove", arguments: { name: tag } }}
              icon="x"
              emphasis="quiet"
              onActivate={() => {
                tags = withoutTag(tags, tag);
              }}
            />
          </Chip>
        </li>
      {/each}
    </ul>
  {/if}
  <div class="new">
    <TextField
      label="dialog.tags.new"
      first
      value={typed}
      limit={LONGEST_TAG}
      status={full ? "disabled" : "enabled"}
      error={run.under("tags")}
      onInput={(value) => {
        typed = value;
      }}
      onEnter={add}
    />
    <Button text="dialog.tags.add" status={full ? "disabled" : "enabled"} onActivate={add} />
  </div>
  {#if full}
    <p class="ceyx-muted">{textIn(catalog, "dialog.tags.full")}</p>
  {/if}
  {#snippet buttons()}
    <DialogButtons
      act="dialog.tags.save"
      enabled={true}
      sending={run.sending}
      refusal={run.atTop}
      onAct={() => void save()}
      onCancel={properties.onClose}
    />
  {/snippet}
</Dialog>

<style>
  .tags {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-8);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .new {
    display: flex;
    align-items: flex-end;
    gap: var(--space-8);
  }

  .new > :global(:first-child) {
    flex: 1;
  }
</style>

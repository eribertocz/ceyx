<!--
  The toolbar of the open folder (NAV-18.2, NAV-18.6): the Button `folders.new_folder` (icon
  `folder-plus`) when the folder's `may` holds `folders`, and at the top for an administrator; the
  Button `folders.import` (icon `file-up`) when its `may` holds `create`; the Segmented control
  `folders.view`; and, under 1 024 px, the Link `screen.trash` at its end. Under 640 px its Buttons
  are Icon buttons with their tooltips.
-->
<script lang="ts">
  import { Button, IconButton, Link, SegmentedControl } from "../../base_components";
  import { Icon } from "../../icons";

  /** How the items are drawn. */
  type View = "list" | "cards";

  /** The properties of the toolbar. */
  interface Properties {
    /** Whether "New folder" is drawn. */
    newFolder: boolean;
    /** Whether "Import" is drawn. */
    importing: boolean;
    /** How the items are drawn. */
    view: View;
    /** Whether the Buttons are Icon buttons (under 640 px). */
    narrow: boolean;
    /** The address of the Trash bin, when its Link is in the toolbar. */
    trash: string | undefined;
    /** What "New folder" does. */
    onNewFolder: () => void;
    /** What "Import" does. */
    onImport: () => void;
    /** What is done when the view is chosen. */
    onView: (view: View) => void;
  }

  const properties: Properties = $props();
</script>

<div class="toolbar">
  {#if properties.newFolder}
    {#if properties.narrow}
      <IconButton
        text="folders.new_folder"
        icon="folder-plus"
        onActivate={properties.onNewFolder}
      />
    {:else}
      <Button text="folders.new_folder" icon="folder-plus" onActivate={properties.onNewFolder} />
    {/if}
  {/if}
  {#if properties.importing}
    {#if properties.narrow}
      <IconButton text="folders.import" icon="file-up" onActivate={properties.onImport} />
    {:else}
      <Button text="folders.import" icon="file-up" onActivate={properties.onImport} />
    {/if}
  {/if}
  <SegmentedControl
    label="folders.view"
    options={[
      { value: "list", text: "folders.view.list" },
      { value: "cards", text: "folders.view.cards" },
    ]}
    value={properties.view}
    onChoose={properties.onView}
  />
  {#if properties.trash !== undefined}
    <span class="trash">
      <Icon name="trash" />
      <Link text="screen.trash" href={properties.trash} />
    </span>
  {/if}
</div>

<style>
  .toolbar {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--space-8);
  }

  .trash {
    display: inline-flex;
    align-items: center;
    gap: var(--space-8);
    margin-inline-start: auto;
  }
</style>

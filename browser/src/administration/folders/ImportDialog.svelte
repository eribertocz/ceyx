<!--
  Import (NAV-19.9): the File chooser `dialog.import.title`, which takes one `.zip` file, shown as
  `ZIP`, of at most 20 000 000 bytes (EXP-7.4); the line `dialog.import.into` with the open
  folder; and the Primary Button `dialog.import.confirm`, enabled once a file is chosen, which
  sends `POST /entries` with the file (EXP-7.8). Refused, the text of the code is under the File
  chooser.
-->
<script lang="ts">
  import { Dialog, FileChooser, catalogInUse, textIn } from "../../base_components";
  import type { Identifier } from "../../contracts";
  import { importFile } from "./acts";
  import DialogButtons from "./DialogButtons.svelte";
  import type { EntryDocument } from "../../server_client/calls/index";
  import type { FolderPorts } from "./ports";
  import { ActRun } from "./run.svelte";

  /** The kinds of a dashboard file (EXP-7). */
  const KINDS = { endings: [".zip"], shown: "ZIP" } as const;

  /** The largest dashboard file, in bytes: 20 MB compressed (EXP-7.4). */
  const LARGEST_BYTES = 20_000_000;

  /** The properties of the dialog of an import. */
  interface Properties {
    /** The folder the file goes into. */
    folder: Identifier;
    /** Its name. */
    folderName: string;
    /** What the dialog is drawn with. */
    ports: FolderPorts;
    /** What is done once imported, with the new draft. */
    onDone: (entry: EntryDocument) => void;
    /** What is done when it closes without importing. */
    onClose: () => void;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  let chosen: File | undefined = $state();
  const run = new ActRun([]);

  /** Sends the file chosen, once. */
  async function act(): Promise<void> {
    const done = await run.sendWith(chosen, async (file) =>
      importFile(
        properties.ports.calls,
        new Uint8Array(await file.arrayBuffer()),
        properties.folder,
      ),
    );
    if (done !== undefined) {
      properties.onDone(done);
    }
  }
</script>

<Dialog title="dialog.import.title" icon="file-up" open={true} onClose={properties.onClose}>
  <FileChooser
    label="dialog.import.title"
    kinds={KINDS}
    largestBytes={LARGEST_BYTES}
    formats={properties.ports.formats}
    {chosen}
    error={run.refusal?.text}
    onChoose={(file) => {
      chosen = file;
      run.clear();
    }}
  />
  <p class="ceyx-muted">
    {textIn(catalog, { key: "dialog.import.into", arguments: { name: properties.folderName } })}
  </p>
  {#snippet buttons()}
    <DialogButtons
      act="dialog.import.confirm"
      enabled={chosen !== undefined}
      sending={run.sending}
      refusal={undefined}
      onAct={() => void act()}
      onCancel={properties.onClose}
    />
  {/snippet}
</Dialog>

<!--
  New folder and Rename (NAV-19.2, NAV-19.3): the Text field `dialog.name`, empty for a new folder
  and with the current name for a rename, and the Primary Button of the act. A refusal that names
  the name is under the field; another at the top of the dialog (NAV-19.1).
-->
<script lang="ts">
  import { untrack } from "svelte";

  import { Dialog, TextField, type Text } from "../../base_components";
  import type { IconName } from "../../icons";
  import DialogButtons from "./DialogButtons.svelte";
  import { ActRun } from "./run.svelte";
  import type { Called } from "../../server_client/calls/index";
  import type { LibraryItem } from "./items";

  /** The longest name of a folder or an entry (CON-16.2). */
  const LONGEST_NAME = 200;

  /** The properties of the dialog of a name. */
  interface Properties {
    /** Its title, the act and the name of the item. */
    title: Text;
    /** The icon of its act. */
    icon: IconName;
    /** The text of its Primary Button. */
    act: Text;
    /** The name the field holds when it opens. */
    initial: string;
    /** Sends the act with the name typed. */
    send: (name: string) => Promise<Called<LibraryItem>>;
    /** Reads the item again after a refusal because it changed; nothing for a new folder. */
    readAgain?: (() => Promise<void>) | undefined;
    /** What is done once the act is done, with the item after it. */
    onDone: (item: LibraryItem) => void;
    /** What is done when it closes without the act. */
    onClose: () => void;
  }

  const properties: Properties = $props();

  let name = $state(untrack(() => properties.initial));
  const run = new ActRun(
    ["name"],
    untrack(() => properties.readAgain),
  );
  const typed = $derived(name.trim());

  /** Sends the act, once, by its Primary Button or by Enter; only with a name. */
  async function act(): Promise<void> {
    if (typed === "") {
      return;
    }
    const done = await run.send(() => properties.send(typed));
    if (done !== undefined) {
      properties.onDone(done);
    }
  }
</script>

<Dialog icon={properties.icon} title={properties.title} open={true} onClose={properties.onClose}>
  <TextField
    label="dialog.name"
    value={name}
    limit={LONGEST_NAME}
    error={run.under("name")}
    onInput={(value) => {
      name = value;
      run.clear();
    }}
    onEnter={() => void act()}
  />
  {#snippet buttons()}
    <DialogButtons
      act={properties.act}
      enabled={typed !== ""}
      sending={run.sending}
      refusal={run.atTop}
      onAct={() => void act()}
      onCancel={properties.onClose}
    />
  {/snippet}
</Dialog>

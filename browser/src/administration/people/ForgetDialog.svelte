<!--
  Forget a person (NAV-15.4, CON-19.3): an `alertdialog`, which Escape does not close, that says
  `admin.people.forget.what` and acts only by its Button `admin.people.forget.confirm`,
  drawn as what takes something away, under the host of their identity provider where there are
  several (REL-6.2), with the first focus on Cancel (DSG-12.6).
-->
<script lang="ts">
  import { Dialog, catalogInUse, textIn } from "../../base_components";
  import { PersonName } from "../../server_client/calls/index";
  import DialogButtons from "../folders/DialogButtons.svelte";
  import Issuer from "../folders/Issuer.svelte";
  import type { FolderPorts } from "../folders/ports";
  import { ActRun } from "../folders/run.svelte";
  import { personText, type AdminPerson } from "./person";

  /** The properties of the dialog. */
  interface Properties {
    /** The person. */
    person: AdminPerson;
    /** What the dialog is drawn with. */
    ports: FolderPorts;
    /** What is done once they are forgotten. */
    onDone: () => void;
    /** What is done when it closes without forgetting them. */
    onClose: () => void;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  const run = new ActRun([]);
  const name = $derived(personText(properties.person));

  /** Forgets the person, once. */
  async function forget(): Promise<void> {
    const administration = properties.ports.calls.administration();
    const done = await run.sendWith(PersonName.parse(properties.person.person), (person) =>
      administration.forget(person, "act"),
    );
    if (done !== undefined) {
      properties.onDone();
    }
  }
</script>

<Dialog title="admin.people.forget" icon="user-x" removes={true} open={true} kind="alertdialog">
  <p class="ceyx-muted">
    {textIn(catalog, { key: "admin.people.forget.what", arguments: { name } })}
  </p>
  <Issuer id={properties.person.id} ports={properties.ports} />
  {#snippet buttons()}
    <DialogButtons
      removes={true}
      act={{ key: "admin.people.forget.confirm", arguments: { name } }}
      enabled={true}
      sending={run.sending}
      refusal={run.atTop}
      onAct={() => void forget()}
      onCancel={properties.onClose}
    />
  {/snippet}
</Dialog>

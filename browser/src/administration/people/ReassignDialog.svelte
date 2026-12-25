<!--
  Reassign a personal folder (NAV-15.4, ROL-8): the people in pages, but its owner, with a Search
  field that reads the pages left and keeps those whose name or e-mail holds the text, and a List
  with columns whose rows are chosen, one at a time. Where there are several identity providers, the
  host of each person's is with their e-mail, and that of the owner over the list (REL-6.2). The Primary Button names the person chosen.
-->
<script lang="ts">
  import { onMount, untrack } from "svelte";

  import {
    Checkbox,
    Dialog,
    EmptyState,
    ErrorState,
    Initials,
    ListWithColumns,
    LoadMore,
    SearchField,
  } from "../../base_components";
  import { countOf } from "../folders/dates";
  import { hostOf } from "../folders/issuer";
  import Issuer from "../folders/Issuer.svelte";
  import DialogButtons from "../folders/DialogButtons.svelte";
  import { PAGE_SIZE } from "../folders/paged.svelte";
  import type { FolderPorts } from "../folders/ports";
  import { ActRun } from "../folders/run.svelte";
  import type { KnownPeople } from "./known.svelte";
  import { candidates, peopleList, readEveryPage } from "./listing.svelte";
  import { personKey } from "./menu";
  import { personText, type AdminPerson, type PersonalFolder } from "./person";
  import { reassign } from "./reassign";

  /** The properties of the dialog. */
  interface Properties {
    /** The personal folder. */
    folder: PersonalFolder;
    /** What the dialog is drawn with. */
    ports: FolderPorts;
    /** The people whose names Administration knows. */
    known: KnownPeople;
    /** What is done when it closes, and whether the folder was reassigned. */
    onClose: (changed: boolean) => void;
  }

  const properties: Properties = $props();

  const formats = $derived(properties.ports.formats);
  const people = untrack(() => peopleList(properties.ports.calls, "name", properties.known));
  const run = new ActRun([]);
  let text = $state("");
  let searching = $state(false);
  let chosen: AdminPerson | undefined = $state();
  const rows = $derived(candidates(people, properties.folder.owner.id, text));

  onMount(() => {
    void people.load();
  });

  /** Searches `wanted` among everyone, reading the pages left first. */
  async function search(wanted: string): Promise<void> {
    searching = true;
    await readEveryPage(people);
    searching = false;
    text = wanted;
  }

  /**
   * Keeps Escape for the Search field while it has the focus: there it clears the field, then
   * leaves it, and only the innermost layer hears it (DSG-10.3, NAV-10.2). The dialog closes for
   * no key already prevented, and hears it on the document, after the window.
   */
  function keepEscape(event: KeyboardEvent): void {
    const { target } = event;
    if (event.key === "Escape" && target instanceof Element && target.closest("[role='search']")) {
      event.preventDefault();
    }
  }

  /** What tells `person` from another of the same name: their e-mail, and whose they are. */
  function detailOf(person: AdminPerson): string | undefined {
    const parts = [
      person.name === undefined ? undefined : person.email,
      properties.ports.severalIssuers ? hostOf(person.id) : undefined,
    ].filter((part) => part !== undefined);
    return parts.length === 0 ? undefined : parts.join(" · ");
  }

  /** Gives the folder to the person chosen, once. */
  async function act(): Promise<void> {
    const done = await run.sendWith(chosen, (person) =>
      reassign(properties.ports.calls, properties.folder, person.id),
    );
    if (done !== undefined) {
      properties.onClose(true);
    }
  }
</script>

<svelte:window onkeydowncapture={keepEscape} />

<Dialog
  title={{
    key: "admin.people.reassign.title",
    arguments: { name: personText(properties.folder.owner) },
  }}
  icon="folder-output"
  open={true}
  onClose={() => properties.onClose(false)}
>
  <Issuer id={properties.folder.owner.id} ports={properties.ports} />
  <SearchField
    label="admin.people.reassign.search"
    value={text}
    loading={searching}
    onSearch={(wanted) => void search(wanted)}
    onClear={() => (text = "")}
  />
  {#if people.failure !== undefined}
    <ErrorState
      cause={people.failure.cause}
      requestId={people.failure.requestId}
      onRetry={() => void people.load()}
    />
  {:else if people.state === "ready" && rows.length === 0 && people.after === undefined}
    <EmptyState place="dialog" />
  {:else}
    <ListWithColumns
      label="admin.area.people"
      look="inside"
      columns={[{ key: "name", header: "admin.people.name" }]}
      items={rows}
      keyOf={personKey}
      selected={chosen === undefined ? [] : [personKey(chosen)]}
      marksChosen={false}
      loading={people.state === "loading"}
    >
      {#snippet lead(person: AdminPerson)}<Initials name={personText(person)} />{/snippet}
      {#snippet cell(person: AdminPerson)}
        <Checkbox
          label={{ content: personText(person) }}
          detail={detailOf(person)}
          checked={chosen?.person === person.person}
          onChange={(checked) => (chosen = checked ? person : undefined)}
        />
      {/snippet}
    </ListWithColumns>
    {#if people.after !== undefined}
      <LoadMore
        count={countOf(PAGE_SIZE, formats)}
        onLoad={async () => countOf(await people.more(), formats)}
        announce={(words) => properties.ports.voice.say({ kind: "heading", heading: words })}
      />
    {/if}
  {/if}
  {#snippet buttons()}
    <DialogButtons
      act={chosen === undefined
        ? "admin.people.reassign"
        : { key: "admin.people.reassign.confirm", arguments: { name: personText(chosen) } }}
      enabled={chosen !== undefined}
      sending={run.sending}
      refusal={run.atTop}
      onAct={() => void act()}
      onCancel={() => properties.onClose(false)}
    />
  {/snippet}
</Dialog>

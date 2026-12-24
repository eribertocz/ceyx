<!--
  The area People of Administration (NAV-15.4, NAV-15.9, ADM-3.7): the List with columns of the
  people, then the section of the personal folders. A person's menu opens the dialog of their
  sessions, their activity in the area Activity, or the alert dialog that forgets them. After an
  act that changed a list, the lists are read again.
-->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";

  import { widthOf } from "../../design_layer";
  import type { PeopleOrder } from "../../server_client/calls/administration";
  import AreaHead from "../areas/AreaHead.svelte";
  import type { AdministrationMemory } from "../areas/memory.svelte";
  import type { AdministrationPorts } from "../areas/ports";
  import { focusRow } from "./focus";
  import ForgetDialog from "./ForgetDialog.svelte";
  import { peopleList, personalFolderList } from "./listing.svelte";
  import { folderKey, personKey, type PersonAct } from "./menu";
  import PeopleList from "./PeopleList.svelte";
  import type { AdminPerson, PersonalFolder } from "./person";
  import PersonalFolders from "./PersonalFolders.svelte";
  import ReassignDialog from "./ReassignDialog.svelte";
  import SessionsDialog from "./SessionsDialog.svelte";

  /** The dialog open. */
  type OpenDialog =
    | { readonly kind: "sessions" | "forget"; readonly person: AdminPerson }
    | { readonly kind: "reassign"; readonly folder: PersonalFolder };

  /** The properties of the area People. */
  interface Properties {
    /** What the area is drawn with. */
    ports: AdministrationPorts;
    /** The memory of Administration. */
    memory: AdministrationMemory;
  }

  const properties: Properties = $props();

  const ports = untrack(() => properties.ports);
  const memory = untrack(() => properties.memory);
  let order: PeopleOrder = $state("name");
  let people = $state(peopleList(ports.calls, "name", memory.people));
  const folders = personalFolderList(ports.calls);
  let dialog: OpenDialog | undefined = $state();
  let area: HTMLElement | undefined = $state();
  let viewportWidth = $state(globalThis.innerWidth);
  const narrow = $derived(widthOf(viewportWidth) === "narrow");

  // The personal folders stand under the people, however many they are: drawn once those are there,
  // they never move (UXQ-1.2).
  let isPeopleRead = $state(false);
  $effect(() => {
    isPeopleRead ||= people.state !== "loading";
  });

  onMount(() => {
    void people.load();
    void folders.load();
  });

  /** Sorts the people by `next`, reading their first page again. */
  function sort(next: PeopleOrder): void {
    if (next !== order) {
      order = next;
      people = peopleList(ports.calls, next, memory.people);
      void people.load();
    }
  }

  /** Does `act`, chosen in the menu of `person`. */
  function choose(person: AdminPerson, act: PersonAct): void {
    if (act === "activity") {
      memory.person = person;
      ports.open(ports.areaHref("activity"));
    } else {
      dialog = { kind: act, person };
    }
  }

  /** Closes the dialog of the row `key`, reading the lists again when it `changed` them. */
  async function close(key: string, changed: boolean): Promise<void> {
    dialog = undefined;
    if (changed) {
      await Promise.all([people.load(), folders.load()]);
    }
    await tick();
    focusRow(area, key);
  }

  /** The person forgotten: their name is forgotten here too (CON-19.3). */
  function forgotten(person: AdminPerson): void {
    memory.people.forget(person.id);
    void close(personKey(person), true);
  }
</script>

<svelte:window bind:innerWidth={viewportWidth} />

<div class="ceyx-screen" bind:this={area}>
  <div class="ceyx-part">
    <AreaHead area="people" />
    <PeopleList list={people} {order} {narrow} {ports} onOrder={sort} onAct={choose} />
  </div>
  {#if isPeopleRead}
    <PersonalFolders
      list={folders}
      {narrow}
      {ports}
      onReassign={(folder) => (dialog = { kind: "reassign", folder })}
    />
  {/if}
</div>

{#if dialog?.kind === "sessions"}
  {@const { person } = dialog}
  <SessionsDialog {person} {ports} onClose={(changed) => void close(personKey(person), changed)} />
{:else if dialog?.kind === "forget"}
  {@const { person } = dialog}
  <ForgetDialog
    {person}
    {ports}
    onDone={() => forgotten(person)}
    onClose={() => void close(personKey(person), false)}
  />
{:else if dialog?.kind === "reassign"}
  {@const { folder } = dialog}
  <ReassignDialog
    {folder}
    {ports}
    known={memory.people}
    onClose={(changed) => void close(folderKey(folder), changed)}
  />
{/if}

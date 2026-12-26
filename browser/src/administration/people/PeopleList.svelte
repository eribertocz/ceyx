<!--
  The people of the area People (NAV-15.4, NAV-15.9): a List with columns, name with the e-mail
  under it, role, groups, last sign-in and sessions alive; the headers name and last sign-in sort.
  Under the name, where there are several identity providers, the host of the person's (REL-6.2).
  Each row starts with the initials of the person, has their role as a chip (NAV-21.11) and
  ends with its menu. With no one, `admin.people.empty`. Under 640 px a row is
  the name with the role under it, and the menu keeps only its acts.
-->
<script lang="ts">
  import {
    Chip,
    EmptyState,
    ErrorState,
    Initials,
    ListWithColumns,
    LoadMore,
    MenuButton,
    catalogInUse,
    textIn,
  } from "../../base_components";
  import type { PeopleOrder } from "../../server_client/calls/administration";
  import type { AdministrationPorts } from "../areas/ports";
  import { countOf } from "../folders/dates";
  import { PAGE_SIZE, type PagedList } from "../folders/paged.svelte";
  import Issuer from "../folders/Issuer.svelte";
  import { orderOf, sortOf, type PeopleColumn } from "./listing.svelte";
  import { personKey, personMenu, whenPersonAct, type PersonAct } from "./menu";
  import { daysIn, groupsIn, personText, roleText, type AdminPerson } from "./person";

  /** The properties of the list of people. */
  interface Properties {
    /** The people, read in pages. */
    list: PagedList<AdminPerson>;
    /** Their order. */
    order: PeopleOrder;
    /** Whether a row is the name with the role under it (under 640 px). */
    narrow: boolean;
    /** What the area is drawn with. */
    ports: AdministrationPorts;
    /** What is done when a header sorts. */
    onOrder: (order: PeopleOrder) => void;
    /** What is done when an act of a menu is chosen. */
    onAct: (person: AdminPerson, act: PersonAct) => void;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  const formats = $derived(properties.ports.formats);
  const day = $derived(daysIn(formats));
  const groups = $derived(groupsIn(catalog.pluralLanguage));
  const name = {
    key: "name",
    header: "admin.people.name",
    sortable: true,
    width: "wide",
  } as const;
  const columns = $derived(
    properties.narrow
      ? [name]
      : [
          name,
          { key: "role" as const, header: "admin.people.role" as const },
          { key: "groups" as const, header: "admin.people.groups" as const },
          {
            key: "last_sign_in" as const,
            header: "admin.people.last_sign_in" as const,
            hasFigures: true,
            width: "narrow" as const,
            sortable: true,
          },
          {
            key: "sessions" as const,
            header: "admin.people.sessions_alive" as const,
            width: "narrow" as const,
            isNumber: true,
          },
        ],
  );
</script>

{#if properties.list.state === "failed" && properties.list.failure !== undefined}
  <ErrorState
    cause={properties.list.failure.cause}
    requestId={properties.list.failure.requestId}
    onRetry={() => void properties.list.load()}
  />
{:else if properties.list.state === "ready" && properties.list.items.length === 0}
  <EmptyState place="list" icon="users" cause="admin.people.empty" />
{:else}
  <div class="ceyx-part">
    <ListWithColumns
      label="admin.area.people"
      {columns}
      items={properties.list.items}
      keyOf={personKey}
      sort={sortOf(properties.order)}
      onSort={(next) => properties.onOrder(orderOf(next.column))}
      loading={properties.list.state === "loading"}
      lines={properties.ports.severalIssuers ? 3 : 2}
    >
      {#snippet lead(person: AdminPerson)}<Initials name={personText(person)} />{/snippet}
      {#snippet acts(person: AdminPerson)}
        <MenuButton
          text={{ key: "admin.people.menu", arguments: { name: personText(person) } }}
          icon="ellipsis"
          look="quiet"
          acts={personMenu(properties.ports.areas)}
          onAct={(value) => whenPersonAct(value, (act) => properties.onAct(person, act))}
        />
      {/snippet}
      {#snippet cell(person: AdminPerson, column: PeopleColumn)}
        {#if column === "name"}
          <span class="ceyx-stack">
            <span class="ceyx-strong">{personText(person)}</span>
            <Issuer id={person.id} ports={properties.ports} />
            {#if properties.narrow}
              <span class="ceyx-second">{textIn(catalog, roleText(person))}</span>
            {:else if person.name !== undefined && person.email !== undefined}
              <span class="ceyx-second">{person.email}</span>
            {/if}
          </span>
        {:else if column === "role"}
          <Chip text={roleText(person)} />
        {:else if column === "groups"}
          <span class="ceyx-second">{groups(person)}</span>
        {:else if column === "last_sign_in"}
          <span class="ceyx-second">{day(person.last_sign_in)}</span>
        {:else}
          <span class="ceyx-second">{countOf(person.sessions_alive, formats).shown}</span>
        {/if}
      {/snippet}
    </ListWithColumns>
    {#if properties.list.after !== undefined && properties.list.state === "ready"}
      <LoadMore
        count={countOf(PAGE_SIZE, formats)}
        onLoad={async () => countOf(await properties.list.more(), formats)}
        announce={(words) => properties.ports.voice.say({ kind: "heading", heading: words })}
      />
    {/if}
  </div>
{/if}

<!--
  The people of the area People (NAV-15.4, NAV-15.9): a List with columns, name with the e-mail
  under it, role, groups, last sign-in and sessions alive; the headers name and last sign-in sort.
  Each row ends its name with its menu. With no one, `admin.people.empty`. Under 640 px a row is
  the name with the role under it, and the menu keeps only its acts.
-->
<script lang="ts">
  import {
    ErrorState,
    ListWithColumns,
    LoadMore,
    MenuButton,
    catalogInUse,
    textIn,
  } from "../../base_components";
  import type { PeopleOrder } from "../../server_client/calls/administration";
  import type { AdministrationPorts } from "../areas/ports";
  import { countOf } from "../folders/dates";
  import { nothingToDo } from "../folders/items";
  import { PAGE_SIZE, type PagedList } from "../folders/paged.svelte";
  import { orderOf, sortOf, type PeopleColumn } from "./listing.svelte";
  import { personKey, personMenu, whenPersonAct, type PersonAct } from "./menu";
  import { dayText, groupsText, personText, roleText, type AdminPerson } from "./person";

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

  /** The Empty state of the list, never drawn: its line takes the place of the list. */
  const EMPTY_STATE = {
    empty: { cause: "admin.people.empty", action: "common.retry", onAction: nothingToDo },
  } as const;

  const catalog = catalogInUse();
  const formats = $derived(properties.ports.formats);
  const name = { key: "name", header: "admin.people.name", sortable: true } as const;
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
            sortable: true,
          },
          { key: "sessions" as const, header: "admin.people.sessions_alive" as const },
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
  <p class="line">{textIn(catalog, "admin.people.empty")}</p>
{:else}
  <div class="list">
    <ListWithColumns
      label="admin.area.people"
      {columns}
      items={properties.list.items}
      keyOf={personKey}
      sort={sortOf(properties.order)}
      onSort={(next) => properties.onOrder(orderOf(next.column))}
      loading={properties.list.state === "loading"}
      {...EMPTY_STATE}
    >
      {#snippet cell(person: AdminPerson, column: PeopleColumn)}
        {#if column === "name"}
          <span class="name" data-row={personKey(person)}>
            <span class="text">
              <span class="short">{personText(person)}</span>
              {#if properties.narrow}
                <span class="under short">{textIn(catalog, roleText(person))}</span>
              {:else if person.name !== undefined && person.email !== undefined}
                <span class="under short">{person.email}</span>
              {/if}
            </span>
            <MenuButton
              text={{ key: "admin.people.menu", arguments: { name: personText(person) } }}
              icon="ellipsis"
              acts={personMenu(properties.ports.areas)}
              onAct={(value) => whenPersonAct(value, (act) => properties.onAct(person, act))}
            />
          </span>
        {:else if column === "role"}
          {textIn(catalog, roleText(person))}
        {:else if column === "groups"}
          <span class="short">{groupsText(person, catalog.pluralLanguage)}</span>
        {:else if column === "last_sign_in"}
          {dayText(person.last_sign_in, formats)}
        {:else}
          {countOf(person.sessions_alive, formats).shown}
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

<style>
  .list {
    display: flex;
    flex-direction: column;
    gap: var(--space-16);
    min-inline-size: 0;
  }

  .name {
    display: flex;
    flex: 1;
    align-items: center;
    gap: var(--space-8);
    min-inline-size: 0;
  }

  .text {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-inline-size: 0;
  }

  .short {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .under,
  .line {
    margin: 0;
    color: var(--color-text-muted);
  }

  .under {
    font-size: var(--font-size-label-font-size);
    line-height: var(--font-size-label-line-height);
  }
</style>

<!--
  The results of a search (NAV-21.4, NAV-17.3, NAV-17.4): the `h2` `search.results` with how many
  are shown, then a List with columns of the answer: name, a Link to its place (NAV-16.3), with the
  part that matches marked; kind; folder; and last published; with "Load more" for the next page.
  They stay on screen while the next ones are read. With no result, `search.empty`. Under 640 px a
  row is the name with the folder under it.
-->
<script lang="ts">
  import { untrack } from "svelte";

  import {
    EmptyState,
    ErrorState,
    Link,
    ListWithColumns,
    LoadMore,
    Tile,
    catalogInUse,
    textIn,
  } from "../../base_components";
  import type { EntryDocument } from "../../server_client/calls/index";
  import { homeHref, homeIcon, homeKind, type HomeItem } from "../home/items";
  import { HomeFolderNames, placeText } from "../home/names.svelte";
  import type { HomeSource } from "../home/source";
  import { matchIn } from "./match";
  import { RESULTS_PAGE, type Search } from "./live.svelte";

  /** A column of the results. */
  type Column = "name" | "kind" | "folder" | "published";

  /** The properties of the results. */
  interface Properties {
    /** The search of the screen. */
    search: Search;
    /** What the screen is drawn from. */
    source: HomeSource;
    /** Whether a row is the name with the folder under it (under 640 px). */
    narrow: boolean;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  const source = untrack(() => properties.source);
  const names = new HomeFolderNames(source.calls);
  const answer = $derived(properties.search.answer);
  const columns = $derived(
    properties.narrow
      ? [{ key: "name" as const, header: "folders.name" as const }]
      : [
          { key: "name" as const, header: "folders.name" as const, width: "wide" as const },
          { key: "kind" as const, header: "folders.kind" as const, width: "narrow" as const },
          { key: "folder" as const, header: "admin.library.folder" as const },
          { key: "published" as const, header: "folders.last_published" as const },
        ],
  );

  /** `count` as a count of a message, in the person's formats. */
  function countOf(count: number) {
    return { count, shown: new Intl.NumberFormat(source.formats).format(count) };
  }

  /** The entry as an item of Home. */
  function itemOf(entry: EntryDocument): HomeItem {
    return { kind: "entry", entry };
  }

  /** The place of `entry`, the name of its folder. */
  function placeOf(entry: EntryDocument): string {
    return placeText(itemOf(entry), names, textIn(catalog, "folders.top"));
  }
</script>

{#snippet list(items: readonly EntryDocument[], text: string, loading: boolean)}
  <ListWithColumns
    label={{ key: "search.results", arguments: { text } }}
    {columns}
    {items}
    keyOf={(entry: EntryDocument) => entry.id.text}
    {loading}
  >
    {#snippet lead(entry: EntryDocument)}<Tile icon={homeIcon(itemOf(entry))} />{/snippet}
    {#snippet cell(entry: EntryDocument, column: Column)}
      {#if column === "name"}
        <span class="name">
          <Link
            text={{ content: entry.name }}
            href={homeHref(itemOf(entry))}
            names="row"
            match={matchIn(entry.name, text)}
          />
          {#if properties.narrow}<span class="ceyx-second">{placeOf(entry)}</span>{/if}
        </span>
      {:else if column === "kind"}
        <span class="ceyx-second">{textIn(catalog, homeKind(itemOf(entry)))}</span>
      {:else if column === "folder"}
        <span class="ceyx-second">{placeOf(entry)}</span>
      {:else}
        <span class="ceyx-second">{textIn(catalog, "folders.never_published")}</span>
      {/if}
    {/snippet}
  </ListWithColumns>
{/snippet}

{#if answer === undefined}
  {#if properties.search.isRunning}
    {@render list([], properties.search.text, true)}
  {/if}
{:else if answer.failure !== undefined}
  <ErrorState
    cause={answer.failure.cause}
    requestId={answer.failure.requestId}
    onRetry={() => properties.search.again()}
  />
{:else if answer.items.length === 0}
  <EmptyState
    place="list"
    icon="search"
    cause={{ key: "search.empty", arguments: { text: answer.text } }}
  />
{:else}
  <section class="results">
    <div class="head">
      <h2 class="ceyx-heading">
        {textIn(catalog, { key: "search.results", arguments: { text: answer.text } })}
      </h2>
      <span class="ceyx-second ceyx-changing">
        {textIn(catalog, {
          key: "search.count",
          arguments: { count: countOf(answer.items.length) },
        })}
      </span>
    </div>
    {@render list(answer.items, answer.text, false)}
    {#if answer.after !== undefined}
      <LoadMore
        count={countOf(RESULTS_PAGE)}
        onLoad={async () => countOf(await properties.search.more())}
        announce={(words) => source.say({ kind: "heading", heading: words })}
      />
    {/if}
  </section>
{/if}

<style>
  .results {
    display: flex;
    flex-direction: column;
    gap: var(--space-16);
  }

  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--space-4) var(--space-12);
  }

  .name {
    display: flex;
    flex-direction: column;
    min-inline-size: 0;
  }
</style>

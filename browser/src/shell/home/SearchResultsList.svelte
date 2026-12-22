<!--
  The results of a search on Home (NAV-17.3, NAV-17.4): the `h2` `search.results`, then a List with
  columns of the answer of `POST /search`: name with the icon of its kind, a Link to its place
  (NAV-16.3); kind; folder; and last published; with "Load more" for the next page. The polite
  live region says `search.count` when a page arrives. With no result, `search.empty` and the Link
  `search.back` to `/`. Under 640 px a row is the name with the folder under it.
-->
<script lang="ts">
  import { onMount, untrack } from "svelte";

  import {
    ErrorState,
    Link,
    ListWithColumns,
    LoadMore,
    catalogInUse,
    textIn,
  } from "../../base_components";
  import { Icon } from "../../icons";
  import type { EntryDocument } from "../../server_client/calls/index";
  import { homeHref, homeKind, type HomeItem } from "./items";
  import { HomeFolderNames, placeText } from "./names.svelte";
  import { RESULTS_PAGE, SearchResults } from "./search.svelte";
  import type { HomeSource } from "./source";

  /** A column of the results. */
  type Column = "name" | "kind" | "folder" | "published";

  /** The properties of the results. */
  interface Properties {
    /** What Home is drawn from. */
    source: HomeSource;
    /** The text searched. */
    text: string;
    /** Whether a row is the name with the folder under it (under 640 px). */
    narrow: boolean;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  const source = untrack(() => properties.source);
  const results = new SearchResults(
    source.calls,
    untrack(() => properties.text),
  );
  const names = new HomeFolderNames(source.calls);
  const columns = $derived(
    properties.narrow
      ? [{ key: "name" as const, header: "folders.name" as const }]
      : [
          { key: "name" as const, header: "folders.name" as const },
          { key: "kind" as const, header: "folders.kind" as const },
          { key: "folder" as const, header: "admin.library.folder" as const },
          { key: "published" as const, header: "folders.last_published" as const },
        ],
  );

  onMount(reload);

  /** Reads the first page of the results again, and says how many arrived. */
  function reload(): void {
    void results.load().then(sayCount);
  }

  /** `count` as a count of a message, in the person's formats. */
  function countOf(count: number) {
    return { count, shown: new Intl.NumberFormat(source.formats).format(count) };
  }

  /** Says how many results are shown, once a page arrived (NAV-17.3). */
  function sayCount(): void {
    if (results.state === "ready" && results.items.length > 0) {
      source.say({ key: "search.count", arguments: { count: countOf(results.items.length) } });
    }
  }

  /** The entry as an item of Home. */
  function itemOf(entry: EntryDocument): HomeItem {
    return { kind: "entry", entry };
  }
</script>

<section class="results">
  <h2 class="heading">
    {textIn(catalog, { key: "search.results", arguments: { text: results.text } })}
  </h2>
  {#if results.state === "failed" && results.failure !== undefined}
    <ErrorState
      cause={results.failure.cause}
      requestId={results.failure.requestId}
      onRetry={reload}
    />
  {:else if results.state === "ready" && results.items.length === 0}
    <p class="empty">
      {textIn(catalog, { key: "search.empty", arguments: { text: results.text } })}
    </p>
    <p class="back"><Link text="search.back" href="/" /></p>
  {:else}
    <ListWithColumns
      label={{ key: "search.results", arguments: { text: results.text } }}
      {columns}
      items={results.items}
      keyOf={(entry: EntryDocument) => entry.id.text}
      loading={results.state === "loading"}
      empty={{ cause: "search.back", action: "common.retry", onAction: reload }}
    >
      {#snippet cell(entry: EntryDocument, column: Column)}
        {#if column === "name"}
          <span class="name">
            <Icon name="layout-dashboard" />
            <span class="text">
              <Link text={{ content: entry.name }} href={homeHref(itemOf(entry))} />
              {#if properties.narrow}<span class="under">
                  {placeText(itemOf(entry), names, textIn(catalog, "folders.top"))}
                </span>{/if}
            </span>
          </span>
        {:else if column === "kind"}
          {textIn(catalog, homeKind(itemOf(entry)))}
        {:else if column === "folder"}
          {placeText(itemOf(entry), names, textIn(catalog, "folders.top"))}
        {:else}
          {textIn(catalog, "folders.never_published")}
        {/if}
      {/snippet}
    </ListWithColumns>
    {#if results.after !== undefined && results.state === "ready"}
      <LoadMore
        count={countOf(RESULTS_PAGE)}
        onLoad={async () => {
          const added = await results.more();
          sayCount();
          return countOf(added);
        }}
        announce={(words) => source.say({ kind: "heading", heading: words })}
      />
    {/if}
  {/if}
</section>

<style>
  .results {
    display: flex;
    flex-direction: column;
    gap: var(--space-16);
  }

  .heading {
    margin: 0;
    font-size: var(--font-size-panel-title-font-size);
    font-weight: var(--font-size-panel-title-font-weight);
    line-height: var(--font-size-panel-title-line-height);
  }

  .name {
    display: flex;
    align-items: center;
    gap: var(--space-8);
    min-inline-size: 0;
  }

  .text {
    display: flex;
    flex-direction: column;
    min-inline-size: 0;
  }

  .text > :global(.ceyx-link) {
    block-size: var(--space-24);
  }

  .under {
    color: var(--color-text-muted);
    font-size: var(--font-size-label-font-size);
    line-height: var(--font-size-label-line-height);
  }

  .empty,
  .back {
    margin: 0;
  }

  .empty {
    color: var(--color-text-muted);
  }
</style>

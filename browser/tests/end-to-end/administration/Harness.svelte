<!--
  The screens of 0.3.0 on the test page, each over its invented library (`scenes.ts`): inside the
  frame with the bars of 0.3.0, with the one polite live region of the screen, the person's lists
  kept in memory and the addresses of the router. An address opened is written on the body as
  `data-opened`, so that a test reads where a Link or an act led.
-->
<script lang="ts">
  import { untrack } from "svelte";

  import {
    AREAS,
    Administration,
    OwnActivity,
    type AdministrationPorts,
    type Area,
  } from "../../../src/administration";
  import FolderView from "../../../src/administration/folders/FolderView.svelte";
  import ItemMenu from "../../../src/administration/folders/ItemMenu.svelte";
  import { ItemActions } from "../../../src/administration/folders/actions.svelte";
  import DialogHost from "../../../src/administration/folders/DialogHost.svelte";
  import TrashView from "../../../src/administration/folders/TrashView.svelte";
  import { VisitView } from "../../../src/administration/folders/visit.svelte";
  import { provideCatalog, type Text } from "../../../src/base_components";
  import { parseIdentifier, type Identifier } from "../../../src/contracts";
  import { hrefOf, placeOfEntry } from "../../../src/router";
  import { ServerCalls, type PersonChange } from "../../../src/server_client/calls/index";
  import { Announcer, LiveRegion, type Words } from "../../../src/shell/announce";
  import Bar030 from "../../../src/shell/frame/Bar030.svelte";
  import Frame from "../../../src/shell/frame/Frame.svelte";
  import { currentOf030 } from "../../../src/shell/frame/items030";
  import { personMenuOf030 } from "../../../src/shell/frame/menu";
  import { PinnedItems } from "../../../src/shell/frame/pinned.svelte";
  import TopSearch from "../../../src/shell/frame/TopSearch.svelte";
  import type { HomeItem } from "../../../src/shell/home";
  import Home from "../../../src/shell/Home.svelte";
  import type { Catalog } from "../../../src/texts";
  import { PERSON } from "../../administration/library";
  import { PINNED, favoritesOf, libraryOf, type Scene } from "./scenes";

  /** The properties of the harness. */
  interface Properties {
    /** The scene drawn. */
    scene: Scene;
    /** The catalog of the browser's language. */
    catalog: Catalog;
    /** The person's formats. */
    formats: string;
  }

  const properties: Properties = $props();

  provideCatalog(untrack(() => properties.catalog));

  const scene = untrack(() => properties.scene);
  const formats = untrack(() => properties.formats);
  const library = libraryOf(scene);
  const calls = new ServerCalls(library.ports());
  const announcer = new Announcer(() => undefined);
  const pinned = new PinnedItems(calls);
  const visit = new VisitView();

  /** The identifiers of `texts`. */
  function idsOf(texts: readonly string[]): Identifier[] {
    return texts.flatMap((text) => parseIdentifier(text) ?? []);
  }

  let favorites: readonly Identifier[] = $state(idsOf(favoritesOf(scene)));
  let pinnedIds: readonly Identifier[] = $state(idsOf(PINNED));

  const PATHS: Readonly<Record<Scene, string>> = {
    home: "/",
    "home-empty": "/",
    search: "/",
    "search-empty": "/",
    folders: "/folders/f_sales",
    "folders-top": "/folders",
    "folders-empty": "/folders/f_south",
    "folders-failed": "/folders/f_sales",
    place: "/folders/f_sales",
    trash: "/trash",
    "trash-empty": "/trash",
    "admin-folders": "/admin/folders",
    "admin-library": "/admin/library",
    "admin-people": "/admin/people",
    "admin-people-loading": "/admin/people",
    "admin-people-empty": "/admin/people",
    "admin-people-failed": "/admin/people",
    "admin-activity": "/admin/activity",
    "admin-activity-person": "/admin/people",
    "admin-activity-loading": "/admin/activity",
    "admin-activity-empty": "/admin/activity",
    "admin-activity-failed": "/admin/activity",
    "admin-health": "/admin/health",
    "admin-health-trouble": "/admin/health",
    "admin-health-loading": "/admin/health",
    "admin-health-failed": "/admin/health",
    activity: "/activity",
  };

  /** The area of Administration the scene opens; none for another screen. */
  let area: Area | undefined = $state(areaOf(PATHS[scene]));

  /** The area whose address is `href`, if any. */
  function areaOf(href: string): Area | undefined {
    return AREAS.find((each) => href === `/admin/${each}`);
  }

  /** Writes `href` on the body, as the address a Link or an act opened, and shows its area. */
  function open(href: string): void {
    document.body.dataset["opened"] = href;
    area = areaOf(href) ?? area;
  }

  /** Says `said` in the live region. */
  const say = (said: Text | Words): void => announcer.say(said);

  const ports: AdministrationPorts = {
    calls,
    self: PERSON,
    lists: () => ({ favorites, pinned: pinnedIds }),
    changePerson: (change: PersonChange) => {
      favorites = change.favorites ?? favorites;
      pinnedIds = change.pinned ?? pinnedIds;
    },
    voice: {
      say,
      notice: (notice) => announcer.notice(notice),
    },
    places: {
      folder: (folder) =>
        hrefOf(folder === undefined ? { screen: "folders" } : { screen: "folders", folder }),
      entry: (entry) => {
        const place = placeOfEntry(entry);
        return place === undefined ? "/folders" : hrefOf(place);
      },
      trash: "/trash",
    },
    open,
    may: ["view", "favorites", "delete", "folders"],
    formats,
    areas: AREAS,
    areaHref: (area) => hrefOf({ screen: "administration", area }),
    now: () => Date.UTC(2026, 11, 18, 10),
  };

  const homeActions = new ItemActions(ports, () => undefined);

  /** The folder `id` and the entry `entryId` of the library, as the router reads them. */
  async function placeOf(id: string, entryId?: string) {
    const folderId = parseIdentifier(id);
    const placed = entryId === undefined ? undefined : parseIdentifier(entryId);
    const folderRead =
      folderId === undefined ? undefined : await calls.library().folder(folderId, "act");
    const entryRead = placed === undefined ? undefined : await calls.library().entry(placed, "act");
    return {
      folder: folderRead?.kind === "document" ? folderRead.value : undefined,
      entry: entryRead?.kind === "document" ? entryRead.value : undefined,
    };
  }

  const FOLDERS: Partial<Record<Scene, [string, string?]>> = {
    folders: ["f_sales"],
    "folders-empty": ["f_south"],
    "folders-failed": ["f_sales"],
    place: ["f_sales", "d_margin"],
  };

  $effect(() => {
    void pinned.read(untrack(() => pinnedIds));
  });
</script>

{#snippet bar(
  place: "left" | "bottom",
  width: "collapsed" | "expanded",
  onWidth: (width: "collapsed" | "expanded") => void,
)}
  <Bar030
    {place}
    {width}
    areas={ports.areas}
    pinned={pinned.state}
    current={currentOf030(PATHS[scene])}
    {onWidth}
    onSearch={() => open("/")}
    onRetryPinned={() => void pinned.read(pinnedIds)}
  />
{/snippet}

{#snippet search()}
  <TopSearch search={scene === "search" ? "store" : undefined} onOpen={open} />
{/snippet}

{#snippet menu(item: HomeItem)}
  <ItemMenu
    {item}
    parentMay={[]}
    lists={ports.lists()}
    onAct={(chosen, act) => homeActions.act(chosen, act)}
  />
{/snippet}

<Frame
  brand={{ kind: "name", name: "Andina Retail" }}
  help={undefined}
  development={false}
  connection="current"
  onSignOut={() => undefined}
  {bar}
  {search}
  menuItems={personMenuOf030(undefined)}
>
  {#if scene === "home" || scene === "home-empty"}
    <Home
      source={{
        calls,
        favorites: () => favorites,
        search: undefined,
        formats,
        say,
        open,
      }}
      {menu}
    />
  {:else if scene === "search" || scene === "search-empty"}
    <Home
      source={{
        calls,
        favorites: () => favorites,
        search: scene === "search" ? "store" : "nothing",
        formats,
        say,
        open,
      }}
      {menu}
    />
  {:else if scene === "folders-top"}
    <FolderView {ports} {visit} />
  {:else if scene === "trash" || scene === "trash-empty"}
    <TrashView {ports} />
  {:else if area !== undefined}
    <Administration {ports} {area} />
  {:else if scene === "activity"}
    <OwnActivity {ports} />
  {:else}
    {@const [folderId, entryId] = FOLDERS[scene] ?? ["f_sales"]}
    {#await placeOf(folderId, entryId) then read}
      <FolderView {ports} folder={read.folder} placed={read.entry} {visit} />
    {/await}
  {/if}
  {#if homeActions.dialog !== undefined}
    <DialogHost
      dialog={homeActions.dialog}
      tree={{ kind: "loading" }}
      {ports}
      onDone={() => homeActions.close()}
      onClose={() => homeActions.close()}
    />
  {/if}
  <LiveRegion {announcer} />
</Frame>

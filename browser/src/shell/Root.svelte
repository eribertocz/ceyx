<!--
  The root of the Shell (NAV-1.1): it composes the screens. Not signed in, it draws the Sign-in
  screen in place of the frame (NAV-1.8, NAV-13). Signed in, it draws the frame around the screen
  the address names, as the router reads it (NAV-1.7, NAV-16.1): Home (NAV-17), Preferences
  (NAV-14) once the person's record can be read, Folders (NAV-18), the Trash bin (NAV-20),
  Administration (NAV-15) and one's own activity, the last two loaded only when one of their
  addresses opens (NAV-15.10); or the notice screen "Not found" (NAV-1.3), also for a screen the
  person's capabilities do not hold (NAV-1.2). A read of an address that fails shows the Error
  state in the place of its screen. The bars are those of 0.3.0 (NAV-16.2) with the pinned items
  (NAV-16.4), and the one polite live region is under the screen (NAV-6.9); Preferences draws its own. After a navigation the
  focus goes to the heading of the new screen (NAV-6.2). Over it, the session warning (SGN-4.7),
  and the reload offer, when an answer carried another version (ADM-11.2). The catalog is the one
  it is first given; a catalog that follows the language redraws each text in place, without a
  reload (DSG-9.2).
-->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";

  import type { AdministrationPorts } from "../administration";
  import { ItemActions, type DialogDone } from "../administration/folders/actions.svelte";
  import DialogHost from "../administration/folders/DialogHost.svelte";
  import { noticeDeleted, saidAfter } from "../administration/folders/done";
  import FolderView from "../administration/folders/FolderView.svelte";
  import ItemMenu from "../administration/folders/ItemMenu.svelte";
  import { FolderListing } from "../administration/folders/listing.svelte";
  import type { FolderPorts, PersonLists } from "../administration/folders/ports";
  import TrashView from "../administration/folders/TrashView.svelte";
  import { VisitView } from "../administration/folders/visit.svelte";
  import { ErrorState, provideCatalog } from "../base_components";
  import { addressOf } from "../router";
  import type { PersonChange } from "../server_client/calls/index";
  import { LiveRegion, watchConnection } from "./announce";
  import Bar030 from "./frame/Bar030.svelte";
  import type { BarPlace, BarWidth } from "./frame/bars";
  import { brandOf } from "./frame/brand";
  import { connectionOf } from "./frame/connection";
  import Frame from "./frame/Frame.svelte";
  import { currentOf030 } from "./frame/items030";
  import { personMenuOf030 } from "./frame/menu";
  import { PinnedItems } from "./frame/pinned.svelte";
  import { areaOf, searchOf } from "./frame/screens";
  import TopSearch from "./frame/TopSearch.svelte";
  import type { HomeItem } from "./home";
  import { shownHomeFailure } from "./home/failure";
  import Home from "./Home.svelte";
  import { NotFound } from "./notices";
  import Preferences from "./preferences/Preferences.svelte";
  import { screenPorts, type RootProperties } from "./properties";
  import { ReloadNotice } from "./reload";
  import { WarningDialog } from "./session";
  import { SignIn } from "./signin";

  /** The part of Home the bars lead to (NAV-16.2). */
  const FAVORITES = "#favorites";

  /** The search field of Home. */
  const SEARCH_FIELD = '[role="search"] input';

  const properties: RootProperties = $props();

  provideCatalog(untrack(() => properties.catalog));

  const signedIn = untrack(() => properties.signedIn);
  const visit = new VisitView();
  /** What the bars of a person signed in are drawn with; none for the frame alone. */
  const bars =
    signedIn === undefined ? undefined : { signedIn, pinned: new PinnedItems(signedIn.calls) };
  let changed: PersonChange = $state({});
  let homeRound = $state(0);
  let seeksSearch = false;

  const address = $derived(addressOf(properties.path, properties.query));
  const searched = $derived(searchOf(address));
  const formats = $derived(
    properties.person?.preferences.formats ?? properties.installation.locale,
  );
  const lists: PersonLists = $derived({
    favorites: changed.favorites ?? properties.person?.favorites ?? [],
    pinned: changed.pinned ?? properties.person?.pinned ?? [],
  });
  const homeKey = $derived(
    searched === undefined
      ? `${String(homeRound)} ${lists.favorites.map((id) => id.text).join(" ")}`
      : `${String(homeRound)}?${searched}`,
  );
  const pinnedNow = $derived(lists.pinned.map((id) => id.text).join(" "));
  const areas = $derived(properties.held?.areas ?? []);
  const area = $derived(areaOf(address, areas));
  const ports = $derived(
    signedIn === undefined || properties.person === undefined || properties.held === undefined
      ? undefined
      : screenPorts(signedIn, {
          person: properties.person,
          held: properties.held,
          lists: () => lists,
          changePerson,
          formats,
        }),
  );
  /** What the menu of an item of Home acts with, once the person and what they may do are read. */
  const onHome = $derived(
    ports === undefined
      ? undefined
      : {
          ports,
          actions: new ItemActions(ports, () => (homeRound += 1)),
          tree: new FolderListing(ports, undefined),
        },
  );
  const frame = $derived({
    brand: brandOf(properties.installation, properties.theme),
    help: properties.installation.help,
    development: properties.installation.development,
    connection: connectionOf(properties.protocol),
    onSignOut: properties.onSignOut,
  });
  const screen = $derived.by(() => {
    const isUnknown =
      address.screen === "administration" && properties.held !== undefined && area === undefined;
    return properties.shown?.kind === "not-found" || isUnknown ? "not-found" : address.screen;
  });

  /** Changes a list of the person: on screen at once, then in their record (CON-19.8). */
  function changePerson(change: PersonChange): void {
    changed = { ...changed, ...change };
    signedIn?.changePerson(change);
  }

  /** Whether the lists `held` and `shown` name the same items in the same order. */
  function isSame(held: PersonLists["pinned"], shown: PersonLists["pinned"] | undefined): boolean {
    return (
      shown !== undefined && held.map((id) => id.text).join() === shown.map((id) => id.text).join()
    );
  }

  $effect(() => {
    const { favorites = [], pinned: held = [] } = properties.person ?? {};
    untrack(() => {
      const next = { ...changed };
      if (isSame(favorites, changed.favorites)) {
        delete next.favorites;
      }
      if (isSame(held, changed.pinned)) {
        delete next.pinned;
      }
      changed = next;
    });
  });

  $effect(() => {
    void pinnedNow;
    if (properties.person !== undefined) {
      untrack(() => void bars?.pinned.read(lists.pinned));
    }
  });

  onMount(() =>
    signedIn === undefined
      ? undefined
      : watchConnection(window, navigator.onLine, (event) => signedIn.announcer.connection(event)),
  );

  let isFirst = true;
  $effect(() => {
    if (properties.shown === undefined || signedIn === undefined) {
      return;
    }
    const isNavigation = !isFirst;
    isFirst = false;
    const isSearch = seeksSearch;
    seeksSearch = false;
    const isFavorites = untrack(() => properties.fragment) === FAVORITES;
    void arrive(isSearch ? SEARCH_FIELD : isFavorites ? FAVORITES : undefined, isNavigation);
  });

  /**
   * The screen shown is drawn: the focus goes to `sought`, what the person asked for (NAV-16.2),
   * or, after a navigation, to the heading of the screen (NAV-6.2).
   */
  async function arrive(sought: string | undefined, isNavigation: boolean): Promise<void> {
    await tick();
    const main = document.querySelector("main");
    if (sought !== undefined) {
      main?.querySelector<HTMLElement>(sought)?.focus();
    } else if (isNavigation && main !== null) {
      signedIn?.announcer.navigated(main);
    }
  }

  /** Search of the bottom bar: Home opens with the focus in its search field (NAV-16.2). */
  function openSearch(): void {
    seeksSearch = true;
    signedIn?.open("/");
  }

  /** An act of the menu of an item of Home; the dialogs that need the tree read it first. */
  function actOnHome(item: HomeItem, act: Parameters<ItemActions["act"]>[1]): void {
    if (act === "move" || act === "access") {
      void onHome?.tree.readTree();
    }
    onHome?.actions.act(item, act);
  }

  /** A dialog of Home did its act: it is said, and Home reads its items again (NAV-19.1). */
  function doneOnHome(dialogPorts: FolderPorts, done: DialogDone): void {
    onHome?.actions.close();
    const said = saidAfter(done);
    if (said === undefined) {
      noticeDeleted(dialogPorts, done.item, () => (homeRound += 1));
    } else {
      dialogPorts.voice.say(said);
    }
    homeRound += 1;
  }
</script>

{#snippet homeMenu(item: HomeItem)}
  <ItemMenu {item} parentMay={[]} {lists} onAct={actOnHome} />
{/snippet}

{#snippet home()}
  {#if signedIn === undefined}
    <Home />
  {:else}
    {#key homeKey}
      <Home
        source={{
          calls: signedIn.calls,
          favorites: () => lists.favorites,
          search: searched,
          formats,
          say: (said) => signedIn.announcer.say(said),
          open: signedIn.open,
        }}
        menu={homeMenu}
      />
    {/key}
    {#if onHome?.actions.dialog !== undefined}
      <DialogHost
        dialog={onHome.actions.dialog}
        tree={onHome.tree.tree}
        ports={onHome.ports}
        onDone={(done) => doneOnHome(onHome.ports, done)}
        onClose={() => onHome.actions.close()}
      />
    {/if}
  {/if}
{/snippet}

{#snippet administration(screens: AdministrationPorts)}
  {#await import("../administration/areas") then { Administration, OwnActivity }}
    {#if area !== undefined}
      <Administration ports={screens} {area} />
    {:else}
      <OwnActivity ports={screens} />
    {/if}
  {:catch}
    <ErrorState cause="connection.lost" onRetry={() => location.reload()} />
  {/await}
{/snippet}

{#snippet content()}
  {#if screen === "home"}
    {@render home()}
  {:else if screen === "preferences"}
    {#if properties.preferences !== undefined}
      <Preferences source={properties.preferences} />
    {/if}
  {:else if screen === "not-found"}
    <NotFound />
  {:else if properties.shown?.kind === "failed"}
    {@const failure = shownHomeFailure(properties.shown.failure)}
    <ErrorState
      cause={failure.cause}
      requestId={failure.requestId}
      onRetry={() => signedIn?.again()}
    />
  {:else if ports !== undefined && properties.shown?.kind === "screen"}
    {#key properties.shown}
      {#if screen === "folders"}
        <FolderView
          {ports}
          folder={properties.shown.folder}
          placed={properties.shown.entry}
          {visit}
        />
      {:else if screen === "trash"}
        <TrashView {ports} />
      {:else}
        {@render administration(ports)}
      {/if}
    {/key}
  {/if}
  {#if signedIn !== undefined && screen !== "preferences"}
    <LiveRegion announcer={signedIn.announcer} />
  {/if}
{/snippet}

{#if properties.signIn !== undefined}
  <SignIn
    installation={properties.installation}
    theme={properties.theme}
    values={properties.signIn}
  />
{:else if bars === undefined}
  <Frame {...frame}>{@render content()}</Frame>
{:else}
  <Frame {...frame} menuItems={personMenuOf030(properties.installation.help)}>
    {#snippet bar(place: BarPlace, width: BarWidth, onWidth: (width: BarWidth) => void)}
      <Bar030
        {place}
        {width}
        {areas}
        pinned={bars.pinned.state}
        current={currentOf030(properties.path, properties.fragment)}
        {onWidth}
        onSearch={openSearch}
        onRetryPinned={() => void bars.pinned.read(lists.pinned)}
      />
    {/snippet}
    {#snippet search()}
      <TopSearch search={searched} onOpen={(href) => bars.signedIn.open(href)} />
    {/snippet}
    {@render content()}
  </Frame>
{/if}
{#if properties.session !== undefined}
  <WarningDialog session={properties.session} />
{/if}
{#if properties.reload !== undefined}
  <ReloadNotice offer={properties.reload} />
{/if}

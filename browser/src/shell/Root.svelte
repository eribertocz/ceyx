<!--
  The root of the Shell (NAV-1.1): it composes the screens. Not signed in, it draws the Sign-in
  screen in place of the frame (NAV-1.8, NAV-13). Signed in, it draws the frame around the screen
  the address names, as the router reads it (NAV-1.7, NAV-16.1), each a chunk loaded when it first
  opens (UXQ-6.3); or the notice screen "Not found" (NAV-1.3), also for a screen the person's
  capabilities do not hold (NAV-1.2). A read of an address that fails shows the Error state in the
  place of its screen; until an address is read, the screen before it stays. The bars hold the
  pinned items (NAV-16.4), and the one polite live region is under the screen (NAV-6.9).
  While the server is read-only the frame says so on every screen, and the
  live region says it once (REL-6.3). After a navigation the content of the new screen comes in (UXQ-5.1)
  and the focus goes to its heading (NAV-6.2), or to the field of Search (NAV-21.4). Over it, the
  session warning (SGN-4.7), and the reload offer, when an answer carried another version
  (ADM-11.2). The catalog is the one it is first given; a catalog that follows the language redraws
  each text in place, without a reload (DSG-9.2).
-->
<script lang="ts">
  import { onDestroy, onMount, tick, untrack } from "svelte";

  import { AREA_TEXTS } from "../administration/areas/areas";
  import { VisitView } from "../administration/folders/visit.svelte";
  import {
    ErrorState,
    afterMovement,
    afterPaint,
    prepareLayers,
    provideCatalog,
    provideVoice,
    screenArrives,
    type PathFolder,
    type Shown,
  } from "../base_components";
  import { readyIcons } from "../icons";
  import { addressOf } from "../router";
  import { LiveRegion, watchConnection } from "./announce";
  import type { BarContents } from "./frame/bars";
  import { barBrandOf, brandOf } from "./frame/brand";
  import { connectionOf } from "./frame/connection";
  import Frame from "./frame/Frame.svelte";
  import { BOTTOM_ITEMS, HOME_ALONE, currentOf, leftItems, moreItems } from "./frame/items";
  import { personMenuOf030 } from "./frame/menu";
  import { PinnedItems } from "./frame/pinned.svelte";
  import { areaOf, searchOf, type FramedScreen } from "./frame/screens";
  import { placeOf } from "./frame/place";
  import TopSearch from "./frame/TopSearch.svelte";
  import { shownHomeFailure } from "./home/failure";
  import HomeOfNobody from "./HomeOfNobody.svelte";
  import { NotFound } from "./notices";
  import { screenPorts, type RootProperties } from "./properties";
  import { ReloadNotice } from "./reload";
  import type { ScreenContext } from "./screens/context";
  import { ScreenChunks } from "./screens/loading.svelte";
  import { WarningDialog } from "./session";

  /** The part of Home the bars lead to (NAV-16.2). */
  const FAVORITES = "#favorites";

  /** The Search field of Search. */
  const SEARCH_FIELD = 'main [role="search"] input';

  const properties: RootProperties = $props();

  provideCatalog(untrack(() => properties.catalog));

  const signedIn = untrack(() => properties.signedIn);
  if (signedIn !== undefined) {
    const { announcer } = signedIn;
    provideVoice((said) => {
      announcer.say(said);
    });
  }
  const visit = new VisitView();
  const chunks = new ScreenChunks();
  const pinned = signedIn === undefined ? undefined : new PinnedItems(signedIn.calls);
  let path: readonly PathFolder<Shown>[] = $state.raw([]);

  const address = $derived(addressOf(properties.path, properties.query));
  const formats = $derived(
    properties.person?.preferences.formats ?? properties.installation.locale,
  );
  const lists = $derived(signedIn?.lists.now ?? { favorites: [], pinned: [] });
  const pinnedNow = $derived(lists.pinned.map((id) => id.text).join(" "));
  const areas = $derived(properties.held?.areas ?? []);
  const area = $derived(areaOf(address, properties.held?.areas));
  const reach = $derived({
    areas,
    isTrashOpen: properties.held?.may.includes("delete") ?? false,
  });
  const ports = $derived(
    signedIn === undefined || properties.person === undefined || properties.held === undefined
      ? undefined
      : screenPorts(signedIn, {
          person: properties.person,
          held: properties.held,
          formats,
          severalIssuers: (properties.installation.issuers?.length ?? 0) > 1,
          showPath: (shown) => (path = shown),
        }),
  );
  const contents: BarContents = $derived({
    left: signedIn === undefined ? HOME_ALONE : leftItems(reach),
    bottom: signedIn === undefined ? HOME_ALONE : BOTTOM_ITEMS,
    more: signedIn === undefined ? [] : moreItems(reach),
    // They stand under Administration, so they wait until it is known whether it is there: nothing
    // that came later moves what is drawn (UXQ-1.2).
    pinned: properties.held === undefined ? undefined : pinned?.state,
    current: currentOf(properties.path, properties.query, properties.fragment),
    address: `${properties.path}${properties.query ?? ""}`,
    onRetryPinned: () => void pinned?.read(lists.pinned),
  });
  const screen = $derived.by(() => {
    const isUnknown =
      address.screen === "administration" && properties.held !== undefined && area === undefined;
    return properties.shown?.kind === "not-found" || isUnknown ? "not-found" : address.screen;
  });
  const frame = $derived({
    brand: brandOf(properties.installation, properties.theme),
    barBrand: barBrandOf(properties.installation, properties.theme),
    contents,
    place: placeOf(screen, area === undefined ? undefined : AREA_TEXTS[area], path),
    person: properties.person?.name ?? properties.person?.email,
    help: properties.installation.help,
    development: properties.installation.development,
    connection: connectionOf(properties.protocol),
    readOnly: properties.readOnly?.shown ?? false,
    onSignOut: properties.onSignOut,
  });
  /** What the address read, when it is what it names now. */
  const read = $derived(
    properties.shown?.kind === "screen" && properties.shown.address.screen === address.screen
      ? properties.shown
      : undefined,
  );

  $effect(() => {
    if (properties.readOnly?.shown === true) {
      untrack(() => signedIn?.announcer.say("frame.read_only"));
    }
  });

  $effect.pre(() => {
    const { person } = properties;
    if (person !== undefined) {
      untrack(() => signedIn?.lists.held(person));
    }
  });

  $effect(() => {
    void pinnedNow;
    if (properties.person !== undefined) {
      untrack(() => void pinned?.read(lists.pinned));
    }
  });

  onMount(() => signedIn?.news.hear((folder) => visit.changed(folder)));

  onMount(() => {
    // What a press may need later is made ready once the first screen came in and nothing moves.
    const stops: (() => void)[] = [];
    const afterFirstScreen = (): void => {
      prepareLayers();
      stops.push(readyIcons(afterMovement));
    };
    stops.push(afterPaint(() => stops.push(afterMovement(afterFirstScreen))));
    return () => {
      for (const stop of stops) {
        stop();
      }
    };
  });

  onMount(() =>
    signedIn === undefined
      ? undefined
      : watchConnection(window, navigator.onLine, (event) => signedIn.announcer.connection(event)),
  );

  /** What the screen `named` is drawn from. */
  function contextOf(named: NonNullable<RootProperties["signedIn"]>): ScreenContext {
    return {
      signedIn: named,
      ports,
      lists,
      formats,
      installation: properties.installation.name,
      text: searchOf(address) ?? "",
      folder: read?.folder,
      entry: read?.entry,
      administration: ports === undefined || area === undefined ? undefined : { ports, area },
      visit,
      preferences: properties.preferences,
    };
  }

  /**
   * What tells one drawing of a screen from another: each address of Folders is one, and the others
   * stay drawn while their address changes, such as the text of Search or the open area.
   */
  const drawing = $derived(screen === "folders" ? read : screen);

  $effect.pre(() => {
    if (signedIn !== undefined && screen !== "not-found") {
      void chunks.load(screen);
    }
  });

  let isFirst = true;
  let isGone = false;
  /** What stops each wait for the paint of a screen, which takes the focus after it. */
  const waits = new Set<() => void>();
  onDestroy(() => {
    isGone = true;
    waits.forEach((stop) => stop());
  });

  /** Waits until the screen is painted; for ever once the root is gone, with nothing left to run. */
  function painted(): Promise<void> {
    return new Promise((resolve) => {
      if (!isGone) {
        const stop = afterPaint(() => {
          waits.delete(stop);
          resolve();
        });
        waits.add(stop);
      }
    });
  }

  /** The content of a screen is drawn: it comes in after a navigation, and the focus follows. */
  function arrives(content: HTMLElement, shown: unknown): { update: (next: unknown) => void } {
    const isNavigation = !isFirst;
    isFirst = false;
    if (isNavigation) {
      screenArrives(content);
    }
    let last = shown;
    void focusOn(isNavigation);
    return {
      update: (next) => {
        // The first reading of the address is no navigation.
        if (last !== undefined) {
          void focusOn(true);
        }
        last = next;
      },
    };
  }

  /**
   * The field of Search takes the focus at once, as the person may go on typing, after what it holds:
   * a browser may put the caret before it.
   */
  function focusSearch(): void {
    const field = document.querySelector<HTMLInputElement>(SEARCH_FIELD);
    field?.focus();
    field?.setSelectionRange(field.value.length, field.value.length);
  }

  /**
   * The screen shown is drawn: the focus goes to the field of Search, to what the bars ask of Home
   * (NAV-16.2) or, after a navigation, to the heading of the screen (NAV-6.2).
   */
  async function focusOn(isNavigation: boolean): Promise<void> {
    await tick();
    if (screen === "search") {
      focusSearch();
      return;
    }
    // Once painted: asked for before, the focus would lay the screen out in the task that draws it.
    await painted();
    const main = document.querySelector("main");
    if (screen === "home" && properties.fragment === FAVORITES) {
      document.querySelector<HTMLElement>(FAVORITES)?.focus();
    } else if (isNavigation && main !== null) {
      signedIn?.announcer.navigated(main);
    }
  }
</script>

<svelte:window
  onpointerover={(event) => chunks.prepare(event.target, location.origin)}
  onfocusin={(event) => chunks.prepare(event.target, location.origin)}
/>

{#snippet drawn(named: FramedScreen, context: ScreenContext)}
  {@const chunk = chunks.of(named)}
  {#if chunk?.kind === "ready"}
    <div use:arrives={properties.shown}><chunk.component {context} /></div>
  {:else if chunk?.kind === "failed"}
    <ErrorState cause="connection.lost" onRetry={() => location.reload()} />
  {/if}
{/snippet}

{#snippet content()}
  {#if signedIn === undefined}
    <HomeOfNobody {screen} />
  {:else if screen === "not-found"}
    <div use:arrives={properties.shown}><NotFound /></div>
  {:else if properties.shown?.kind === "failed"}
    {@const failure = shownHomeFailure(properties.shown.failure)}
    <ErrorState
      cause={failure.cause}
      requestId={failure.requestId}
      onRetry={() => signedIn.again()}
    />
  {:else if screen !== "folders" || read !== undefined}
    {#key drawing}
      {@render drawn(screen, contextOf(signedIn))}
    {/key}
  {/if}
  {#if signedIn !== undefined}
    <LiveRegion announcer={signedIn.announcer} />
  {/if}
{/snippet}

{#if properties.signIn !== undefined}
  {#await import("./signin/SignIn.svelte") then { default: SignIn }}
    <SignIn
      installation={properties.installation}
      theme={properties.theme}
      values={properties.signIn}
    />
  {/await}
{:else if signedIn === undefined}
  <Frame {...frame}>{@render content()}</Frame>
{:else}
  {#snippet search()}
    <TopSearch onOpen={(href) => signedIn.open(href)} />
  {/snippet}
  <Frame
    {...frame}
    menuItems={personMenuOf030(properties.installation.help)}
    search={screen === "home" || screen === "search" ? undefined : search}
  >
    {@render content()}
  </Frame>
{/if}
{#if properties.session !== undefined}
  <WarningDialog session={properties.session} />
{/if}
{#if properties.reload !== undefined}
  <ReloadNotice offer={properties.reload} />
{/if}

<!--
  The Preferences screen at `/preferences` (NAV-1.7, NAV-14): the `h1` and its introduction, then
  the cards of the person, of language and formats, of appearance and of the sessions, in a column
  at most 760 px wide, with the index of its sections at its start side from 1 024 px (NAV-14.1).
  "Saved" shows beside the `h1` once a change is saved, until the next change, and is said once by
  the screen's one polite live region (NAV-14.4, NAV-6.9), as is each failure (ERR-5.6).
-->
<script lang="ts">
  import { onMount, untrack } from "svelte";

  import { catalogInUse, textIn } from "../../base_components";
  import { widthOf } from "../../design_layer";
  import { Icon } from "../../icons";
  import { Announcer, LiveRegion, say } from "../announce";
  import type { Language, TextKey } from "../../texts";
  import AppearanceCard from "./AppearanceCard.svelte";
  import { formatsChoices, type Choice } from "./choices";
  import type { EditorView, PreferenceCard } from "./editor";
  import LanguageCard from "./LanguageCard.svelte";
  import PersonCard from "./PersonCard.svelte";
  import SectionIndex from "./SectionIndex.svelte";
  import { SECTIONS } from "./sections";
  import { endRow, sessionsViewOf, type SessionRow, type SessionsView } from "./sessions";
  import SessionsCard from "./SessionsCard.svelte";
  import type { PreferencesSource } from "./source";

  /** The properties of the screen. */
  interface Properties {
    /** What the screen is drawn from. */
    source: PreferencesSource;
  }

  const { source }: Properties = $props();

  const catalog = catalogInUse();
  let view: EditorView = $state(untrack(() => source.editor.view));
  let sessions: SessionsView = $state({ rows: [], failure: undefined });
  let offered: readonly string[] = $state([]);
  let viewportWidth = $state(globalThis.innerWidth);

  const width = $derived(widthOf(viewportWidth));
  const stacked = $derived(width === "narrow");
  const indexed = $derived(width === "computer" || width === "wide");
  const language: Language = $derived(view.preferences.language ?? catalog.pluralLanguage);
  const formats = $derived(view.preferences.formats ?? source.installationLocale);
  const locales: readonly Choice<string>[] = $derived(
    formatsChoices(offered.includes(formats) ? offered : [formats, ...offered]),
  );
  const person = $derived(view.person);

  const announcer = new Announcer(() => undefined);
  let failures = 0;

  /** Says `failure`, a new failure of the screen, once in the live region (ERR-5.6). */
  function announceFailure(failure: TextKey | undefined, previous: TextKey | undefined): void {
    if (failure !== undefined && failure !== previous) {
      failures += 1;
      announcer.error(`preferences-failure-${String(failures)}`, failure);
    }
  }

  /** Shows `next`, saying "Saved" once when it is newly saved (NAV-14.4). */
  function showView(next: EditorView): void {
    if (next.saved && !view.saved) {
      announcer.content = say(announcer.content, { kind: "text", text: "preferences.saved" });
    }
    announceFailure(next.failure?.message, view.failure?.message);
    view = next;
  }

  /** Shows `next`, the view of the sessions, saying a new failure once. */
  function showSessions(next: SessionsView): void {
    announceFailure(next.failure, sessions.failure);
    sessions = next;
  }

  onMount(() => {
    const stop = source.editor.watch(showView);
    void source.sessions.list().then((called) => showSessions(sessionsViewOf(called)));
    void source.locales().then((list) => (offered = list));
    return stop;
  });

  /** The failure `card` shows, if its last change failed. */
  function failureOf(card: PreferenceCard): TextKey | undefined {
    return view.failure?.card === card ? view.failure.message : undefined;
  }

  /** Ends the session of `row`. */
  function end(row: SessionRow): Promise<void> {
    return endRow(source.sessions, row, () => sessions, showSessions);
  }
</script>

<svelte:window bind:innerWidth={viewportWidth} />

<div class="screen" data-indexed={indexed ? "" : undefined} data-narrow={stacked ? "" : undefined}>
  {#if indexed}
    <SectionIndex />
  {/if}
  <div class="column">
    <LiveRegion {announcer} />
    <div class="header">
      <h1 class="title">{textIn(catalog, "screen.preferences")}</h1>
      <p class="status">
        {#if view.saved}
          <span class="saved">
            <Icon name="check" size={16} />{textIn(catalog, "preferences.saved")}
          </span>
        {/if}
      </p>
      <p class="intro">{textIn(catalog, "preferences.intro")}</p>
    </div>
    {#if person !== undefined && (person.name !== undefined || person.email !== undefined)}
      <PersonCard name={person.name} email={person.email} />
    {/if}
    <LanguageCard
      id={SECTIONS.language.id}
      preferences={view.preferences}
      {language}
      {formats}
      {locales}
      {stacked}
      failure={failureOf("language")}
      onChoose={(preferences) => source.editor.choose("language", preferences)}
      onDismiss={() => source.editor.dismiss()}
    />
    <AppearanceCard
      id={SECTIONS.appearance.id}
      preferences={view.preferences}
      {stacked}
      failure={failureOf("appearance")}
      onChoose={(preferences) => source.editor.choose("appearance", preferences)}
      onDismiss={() => source.editor.dismiss()}
    />
    <SessionsCard
      id={SECTIONS.sessions.id}
      rows={sessions.rows}
      {formats}
      {stacked}
      failure={sessions.failure}
      onEnd={end}
      onDismiss={() => (sessions = { ...sessions, failure: undefined })}
    />
  </div>
</div>

<style>
  .screen {
    display: flex;
    min-inline-size: 0;
    justify-content: center;
    gap: var(--space-32);
  }

  .screen[data-indexed] > :global(.index) {
    flex: none;
    inline-size: calc(var(--size-class-small-width) - var(--space-48));
    margin-block-start: calc(var(--space-48) + var(--space-24));
  }

  .screen[data-narrow] :global(.card) {
    padding: var(--space-16);
  }

  .column {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-24);
    min-inline-size: 0;
    max-inline-size: calc(var(--size-class-large-width) + 2 * var(--space-48) + var(--space-24));
  }

  .header {
    display: grid;
    grid-template-columns: 1fr auto;
    grid-template-areas:
      "title status"
      "intro intro";
    align-items: center;
    column-gap: var(--space-16);
  }

  .title {
    grid-area: title;
    margin: 0;
    font-size: var(--font-size-title-font-size);
    font-weight: var(--font-size-title-font-weight);
    line-height: var(--font-size-title-line-height);
  }

  .status {
    grid-area: status;
    margin: 0;
  }

  .saved {
    display: inline-flex;
    align-items: center;
    gap: var(--space-4);
    padding: var(--space-4) var(--space-12);
    border-radius: var(--radius-full);
    background-color: var(--color-positive-surface);
    color: var(--color-positive);
    font-size: var(--font-size-label-font-size);
    font-weight: var(--font-size-label-font-weight);
    line-height: var(--font-size-label-line-height);
  }

  .intro {
    grid-area: intro;
    margin: 0;
    color: var(--color-text-muted);
  }
</style>

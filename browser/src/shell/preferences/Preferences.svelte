<!--
  The Preferences screen at `/preferences` (NAV-1.7, NAV-14): the `h1` and its introduction, then
  the cards of the person, of language and formats, of appearance and of the sessions, in a column
  at most 760 px wide, with the index of its sections at its start side from 1 024 px (NAV-14.1).
  "Saved" shows beside the `h1` once a change is saved, until the next change, and is said once by
  the one polite live region the root draws (NAV-14.4, NAV-6.9), as is each failure (ERR-5.6).
-->
<script lang="ts">
  import { onMount, untrack } from "svelte";

  import { Chip, ListMovement, Staged, catalogInUse, textIn } from "../../base_components";
  import { widthOf } from "../../design_layer";
  import type { Announcer } from "../announce";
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
    /** What the live region of the screen says. */
    announcer: Announcer;
  }

  const { source, announcer }: Properties = $props();

  const catalog = catalogInUse();
  let view: EditorView = $state(untrack(() => source.editor.view));
  let sessions: SessionsView = $state({ rows: [], failure: undefined });
  let offered: readonly string[] = $state([]);
  let viewportWidth = $state(globalThis.innerWidth);
  let column: HTMLElement | undefined = $state();
  const cards = new ListMovement();

  const width = $derived(widthOf(viewportWidth));
  const stacked = $derived(width === "narrow");
  const indexed = $derived(width === "computer" || width === "wide");
  const language: Language = $derived(view.preferences.language ?? catalog.pluralLanguage);
  const formats = $derived(view.preferences.formats ?? source.installationLocale);
  const locales: readonly Choice<string>[] = $derived(
    formatsChoices(offered.includes(formats) ? offered : [formats, ...offered]),
  );
  const person = $derived(view.person);

  /** The notices shown: the view changes with each preference, and they seldom do. */
  const notice = $derived(view.failure);
  const sessionsNotice = $derived(sessions.failure);

  // The notice of a card comes and goes, and the cards under it slide to their place (UXQ-5.1).
  $effect.pre(() => {
    void [notice, sessionsNotice];
    cards.keep(untrack(() => column));
  });
  $effect(() => {
    void [notice, sessionsNotice];
    cards.move(untrack(() => column));
  });

  /** Says `failure`, a new failure of the screen, once in the live region (ERR-5.6). */
  function announceFailure(failure: TextKey | undefined, previous: TextKey | undefined): void {
    if (failure !== undefined && failure !== previous) {
      announcer.say(failure);
    }
  }

  /** Shows `next`, saying "Saved" once when it is newly saved (NAV-14.4). */
  function showView(next: EditorView): void {
    if (next.saved && !view.saved) {
      announcer.say("preferences.saved");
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
  <div class="column" bind:this={column}>
    <div class="ceyx-head">
      <div class="ceyx-stack">
        <h1 class="ceyx-title">{textIn(catalog, "screen.preferences")}</h1>
        <p class="ceyx-muted">{textIn(catalog, "preferences.intro")}</p>
      </div>
      <p class="ceyx-text">
        {#if view.saved}
          <span class="ceyx-arrives">
            <Chip text="preferences.saved" icon="check" tone="positive" />
          </span>
        {/if}
      </p>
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
    <Staged>
      <AppearanceCard
        id={SECTIONS.appearance.id}
        preferences={view.preferences}
        {stacked}
        failure={failureOf("appearance")}
        onChoose={(preferences) => source.editor.choose("appearance", preferences)}
        onDismiss={() => source.editor.dismiss()}
      />
    </Staged>
    <Staged after={2}>
      <SessionsCard
        id={SECTIONS.sessions.id}
        rows={sessions.rows}
        {formats}
        failure={sessions.failure}
        onEnd={end}
        onDismiss={() => (sessions = { ...sessions, failure: undefined })}
      />
    </Staged>
  </div>
</div>

<style>
  .screen {
    display: flex;
    min-inline-size: 0;
    gap: var(--space-32);
  }

  .screen[data-indexed] > :global(.index) {
    flex: none;
    inline-size: var(--frame-bar-expanded);
  }

  .screen[data-narrow] :global(.card) {
    padding: var(--space-16);
  }

  .column {
    position: relative;
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-24);
    min-inline-size: 0;
    max-inline-size: calc(var(--size-class-large-width) + 2 * var(--space-48) + var(--space-24));
  }
</style>

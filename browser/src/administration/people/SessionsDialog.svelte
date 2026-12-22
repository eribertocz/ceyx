<!--
  The sessions of a person (NAV-15.4, NAV-14.5): one row per session, with its device kind, when it
  started and when it was last used, in the person's formats. The session of the request itself is
  marked "This device" and has no button; any other has "End session", which ends it and leaves
  "Session ended" in its place, the focus going to the session beside it (DSG-5.8). Without any,
  "No results". Under 640 px the two moments are on two lines and the button under them.
-->
<script lang="ts">
  import { onMount, untrack } from "svelte";

  import {
    Button,
    Dialog,
    EmptyState,
    ErrorState,
    catalogInUse,
    textIn,
  } from "../../base_components";
  import { Icon } from "../../icons";
  import { PersonName } from "../../server_client/calls/index";
  import { momentText } from "../folders/dates";
  import type { FolderPorts } from "../folders/ports";
  import RefusalLine from "../folders/RefusalLine.svelte";
  import { focusBeside } from "./focus";
  import type { AdminPerson } from "./person";
  import { DEVICE_ICONS, DEVICE_TEXTS, PersonSessions, type SessionRow } from "./sessions.svelte";

  /** The skeleton rows of a list being read. */
  const SKELETON_ROWS = [0, 1];

  /** The properties of the dialog. */
  interface Properties {
    /** The person. */
    person: AdminPerson;
    /** What the dialog is drawn with. */
    ports: FolderPorts;
    /** Whether the rows are those of a narrow screen. */
    narrow: boolean;
    /** What is done when it closes, and whether a session was ended. */
    onClose: (changed: boolean) => void;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  const sessions = untrack(
    () => new PersonSessions(properties.ports.calls, PersonName.parse(properties.person.person)),
  );

  onMount(() => {
    void sessions.load();
  });

  /** Closes the dialog. */
  function close(): void {
    properties.onClose(sessions.changed);
  }

  /** Ends the session of `row`, keeping the focus on the list. */
  async function end(row: SessionRow): Promise<void> {
    const next = focusBeside(document.getElementById(`session-${row.session.handle}`));
    await sessions.end(row);
    if (sessions.refusal === undefined) {
      next?.focus();
    }
  }
</script>

<Dialog title="admin.people.sessions" open={true} onClose={close}>
  {#if sessions.state === "loading"}
    <div class="loading" aria-busy="true">
      {#each SKELETON_ROWS as row (row)}<span class="skeleton"></span>{/each}
    </div>
  {:else if sessions.failure !== undefined}
    <ErrorState
      cause={sessions.failure.cause}
      requestId={sessions.failure.requestId}
      onRetry={() => void sessions.load()}
    />
  {:else if sessions.rows.length === 0}
    <EmptyState place="dialog" />
  {:else}
    <ul class="sessions" data-stacked={properties.narrow ? "" : undefined}>
      {#each sessions.rows as row (row.session.handle)}
        {@const icon = DEVICE_ICONS[row.session.device]}
        <li class="session" id={`session-${row.session.handle}`}>
          <span class="device" aria-hidden="true">
            {#if icon !== undefined}<Icon name={icon} size={20} />{/if}
          </span>
          <span class="about">
            <span class="kind">
              <span>{textIn(catalog, DEVICE_TEXTS[row.session.device])}</span>
              {#if row.state === "current"}
                <span class="current">{textIn(catalog, "preferences.sessions.current")}</span>
              {/if}
            </span>
            <span class="moments">
              <span>
                {textIn(catalog, {
                  key: "preferences.sessions.started",
                  arguments: {
                    started: momentText(row.session.started, properties.ports.formats),
                  },
                })}
              </span>
              <span>
                {textIn(catalog, {
                  key: "preferences.sessions.last_used",
                  arguments: {
                    last_used: momentText(row.session.last_used, properties.ports.formats),
                  },
                })}
              </span>
            </span>
          </span>
          {#if row.state === "ended"}
            <span class="ended">{textIn(catalog, "preferences.sessions.ended")}</span>
          {:else if row.state !== "current"}
            <span class="end">
              <Button
                text="preferences.sessions.end"
                status={row.state === "ending" ? "loading" : "enabled"}
                onActivate={() => void end(row)}
              />
            </span>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
  {#if sessions.refusal !== undefined}
    <RefusalLine text={sessions.refusal} />
  {/if}
  <div class="buttons">
    <Button text="common.close" onActivate={close} />
  </div>
</Dialog>

<style>
  .loading {
    display: flex;
    flex-direction: column;
    gap: var(--space-16);
  }

  .skeleton {
    block-size: var(--row);
    border-radius: var(--radius-mark);
    background-color: var(--color-skeleton);
  }

  .sessions {
    max-block-size: calc(var(--row) * 10);
    margin: 0;
    padding: 0;
    padding-inline-end: var(--space-8);
    overflow-y: auto;
    list-style: none;
  }

  .session {
    display: grid;
    grid-template-columns: auto 1fr auto;
    grid-template-areas: "device about end";
    align-items: center;
    column-gap: var(--space-16);
    row-gap: var(--space-8);
    padding-block: var(--space-12);
  }

  .session + .session {
    border-block-start: var(--stroke-1) solid var(--color-border);
  }

  .sessions[data-stacked] .session {
    grid-template-columns: auto 1fr;
    grid-template-areas:
      "device about"
      ". end";
    align-items: start;
  }

  .device {
    grid-area: device;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    inline-size: var(--space-24);
    block-size: var(--space-24);
    color: var(--color-text-muted);
  }

  .about {
    grid-area: about;
    display: flex;
    flex-direction: column;
    min-inline-size: 0;
  }

  .kind {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-8);
  }

  .current {
    padding-inline: var(--space-8);
    border-radius: var(--radius-full);
    background-color: var(--color-positive-surface);
    color: var(--color-positive);
    font-size: var(--font-size-label-font-size);
    font-weight: var(--font-size-label-font-weight);
    line-height: var(--font-size-label-line-height);
  }

  .moments {
    display: flex;
    flex-wrap: wrap;
    column-gap: var(--space-12);
    color: var(--color-text-muted);
    font-size: var(--font-size-label-font-size);
    line-height: var(--font-size-label-line-height);
  }

  .sessions[data-stacked] .moments {
    flex-direction: column;
  }

  .end,
  .ended {
    grid-area: end;
  }

  .ended {
    color: var(--color-text-muted);
  }

  .buttons {
    display: flex;
    justify-content: flex-end;
  }

  @media (forced-colors: active) {
    .skeleton {
      background-color: GrayText;
    }
  }
</style>

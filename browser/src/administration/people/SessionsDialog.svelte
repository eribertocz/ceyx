<!--
  The sessions of a person (NAV-15.4, NAV-14.5): one row per session, with its device kind, when it
  started and when it was last used, in the person's formats. The session of the request itself is
  marked "This device" and has no button; any other has "End session", which ends it and leaves
  "Session ended" in its place, the focus going to the session beside it (DSG-5.8). Without any,
  "No results". Without room, the button
  is under the two moments. Where there are several identity providers, it starts with the person and
  the host of theirs (REL-6.2).
-->
<script lang="ts">
  import { onMount, untrack } from "svelte";

  import {
    Button,
    Chip,
    Dialog,
    EmptyState,
    ErrorState,
    Tile,
    catalogInUse,
    textIn,
  } from "../../base_components";
  import { PersonName } from "../../server_client/calls/index";
  import { momentText } from "../folders/dates";
  import Issuer from "../folders/Issuer.svelte";
  import type { FolderPorts } from "../folders/ports";
  import RefusalLine from "../folders/RefusalLine.svelte";
  import { focusBeside } from "./focus";
  import { personText, type AdminPerson } from "./person";
  import { DEVICE_ICONS, DEVICE_TEXTS, PersonSessions, type SessionRow } from "./sessions.svelte";

  /** The skeleton rows of a list being read. */
  const SKELETON_ROWS = [0, 1];

  /** The properties of the dialog. */
  interface Properties {
    /** The person. */
    person: AdminPerson;
    /** What the dialog is drawn with. */
    ports: FolderPorts;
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

<Dialog title="admin.people.sessions" icon="monitor" open={true} onClose={close}>
  {#if properties.ports.severalIssuers}
    <p class="ceyx-stack">
      <span class="ceyx-strong">{personText(properties.person)}</span>
      <Issuer id={properties.person.id} ports={properties.ports} />
    </p>
  {/if}
  {#if sessions.state === "loading"}
    <div class="loading" aria-busy="true">
      {#each SKELETON_ROWS as row (row)}<span class="ceyx-skeleton line"></span>{/each}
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
    <ul class="ceyx-lines">
      {#each sessions.rows as row (row.session.handle)}
        <li id={`session-${row.session.handle}`}>
          <Tile icon={DEVICE_ICONS[row.session.device] ?? "circle-question-mark"} tone="folder" />
          <span class="words">
            <span class="ceyx-beside">
              <span class="ceyx-strong">{textIn(catalog, DEVICE_TEXTS[row.session.device])}</span>
              {#if row.state === "current"}
                <Chip text="preferences.sessions.current" icon="check" tone="positive" />
              {/if}
            </span>
            <span class="ceyx-beside ceyx-second">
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
            <span class="ceyx-muted">{textIn(catalog, "preferences.sessions.ended")}</span>
          {:else if row.state !== "current"}
            <Button
              text="preferences.sessions.end"
              status={row.state === "ending" ? "loading" : "enabled"}
              onActivate={() => void end(row)}
            />
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
  {#if sessions.refusal !== undefined}
    <RefusalLine text={sessions.refusal} />
  {/if}
  {#snippet buttons()}
    <Button text="common.close" onActivate={close} />
  {/snippet}
</Dialog>

<style>
  .loading {
    display: flex;
    flex-direction: column;
    gap: var(--space-16);
  }

  .line {
    block-size: var(--row);
  }
</style>

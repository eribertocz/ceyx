<!--
  The card "Your sessions" (NAV-14.5, SGN-4.6): its hint, then one row per session, with its
  device kind, when it started and when it was last used, in the person's formats. The current
  session is marked "This device" in `positive` and has no button; any other has "End session",
  which ends it and leaves "Session ended" in its place, the focus going to the session before it
  when it was the last of the list (DSG-5.8). Under 640 px the two moments are on two lines and
  the button under them.
-->
<script lang="ts">
  import { Button, catalogInUse, focusAfterRemoval, textIn } from "../../base_components";
  import type { TextKey } from "../../texts";
  import { Icon } from "../../icons";
  import Card from "./Card.svelte";
  import { momentText } from "./choices";
  import type { SessionRow } from "./sessions";

  /** The properties of the card. */
  interface Properties {
    /** The identifier of its `h2`. */
    id: string;
    /** The rows of the list. */
    rows: readonly SessionRow[];
    /** The `formats` locale of the moments. */
    formats: string;
    /** Whether the rows are those of a narrow screen. */
    stacked: boolean;
    /** The key of the text of its error notice, if any. */
    failure: TextKey | undefined;
    /** What ends the session of a row. */
    onEnd: (row: SessionRow) => Promise<void>;
    /** What closes the error notice. */
    onDismiss: () => void;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();

  /** Ends the session of `row`, whose button is in `item`, keeping the focus on the list. */
  async function end(row: SessionRow, item: HTMLElement | null): Promise<void> {
    const focused = item !== null && item.contains(document.activeElement);
    const next = focused ? focusAfterRemoval(item) : null;
    await properties.onEnd(row);
    if (focused && !item.contains(document.activeElement)) {
      next?.focus();
    }
  }
</script>

<Card
  heading={{ text: "preferences.sessions", id: properties.id }}
  failure={properties.failure}
  onDismiss={properties.onDismiss}
>
  <p class="hint">{textIn(catalog, "preferences.sessions.hint")}</p>
  <ul class="sessions" data-stacked={properties.stacked ? "" : undefined}>
    {#each properties.rows as row (row.session.handle)}
      <li class="session" id={`session-${row.session.handle}`}>
        <span class="device" aria-hidden="true">
          {#if row.icon !== undefined}<Icon name={row.icon} size={20} />{/if}
        </span>
        <span class="about">
          <span class="kind">
            <span>{textIn(catalog, row.device)}</span>
            {#if row.state === "current"}
              <span class="current">{textIn(catalog, "preferences.sessions.current")}</span>
            {/if}
          </span>
          <span class="moments">
            <span>
              {textIn(catalog, {
                key: "preferences.sessions.started",
                arguments: { started: momentText(row.session.started, properties.formats) },
              })}
            </span>
            <span>
              {textIn(catalog, {
                key: "preferences.sessions.last_used",
                arguments: { last_used: momentText(row.session.last_used, properties.formats) },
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
              onActivate={() =>
                void end(row, document.getElementById(`session-${row.session.handle}`))}
            />
          </span>
        {/if}
      </li>
    {/each}
  </ul>
</Card>

<style>
  .hint {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-label-font-size);
    line-height: var(--font-size-label-line-height);
  }

  .sessions {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .session {
    display: grid;
    grid-template-columns: auto 1fr auto;
    grid-template-areas: "device about end";
    align-items: center;
    column-gap: var(--space-16);
    row-gap: var(--space-8);
    padding-block: var(--space-16);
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
    inline-size: calc(var(--space-32) + var(--space-8));
    block-size: calc(var(--space-32) + var(--space-8));
    border: var(--stroke-1) solid var(--color-border);
    border-radius: var(--radius-control);
    background-color: var(--color-surface-dimmed);
    color: var(--color-text-dimmed);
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
</style>

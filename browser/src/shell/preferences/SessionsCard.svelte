<!--
  The card "Your sessions" (NAV-14.5, SGN-4.6): its hint, then one row per session, with its
  device kind, when it started and when it was last used, in the person's formats. The current
  session is marked "This device" in `positive` and has no button; any other has "End session",
  which ends it and leaves "Session ended" in its place, the focus going to the session before it
  when it was the last of the list (DSG-5.8). Without room, the button is under the two moments.
-->
<script lang="ts">
  import {
    Button,
    Chip,
    Tile,
    catalogInUse,
    focusAfterRemoval,
    textIn,
  } from "../../base_components";
  import type { TextKey } from "../../texts";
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
  <p class="ceyx-second">{textIn(catalog, "preferences.sessions.hint")}</p>
  <ul class="ceyx-lines">
    {#each properties.rows as row (row.session.handle)}
      <li id={`session-${row.session.handle}`}>
        <span class="device">
          {#if row.icon !== undefined}<Tile icon={row.icon} tone="folder" />{/if}
        </span>
        <span class="words">
          <span class="ceyx-beside">
            <span class="ceyx-strong">{textIn(catalog, row.device)}</span>
            {#if row.state === "current"}
              <Chip text="preferences.sessions.current" icon="check" tone="positive" />
            {/if}
          </span>
          <span class="ceyx-beside ceyx-second">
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
          <span class="ceyx-muted">{textIn(catalog, "preferences.sessions.ended")}</span>
        {:else if row.state !== "current"}
          <Button
            text="preferences.sessions.end"
            status={row.state === "ending" ? "loading" : "enabled"}
            onActivate={() =>
              void end(row, document.getElementById(`session-${row.session.handle}`))}
          />
        {/if}
      </li>
    {/each}
  </ul>
</Card>

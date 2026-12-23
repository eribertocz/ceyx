<!--
  The state Empty (DSG-6.3, DSG-6.4, NAV-21.16): a card, in the place of the list, with the icon of
  what is missing, its text and, when its rule gives one, its Button; with a filter or a search,
  "No results" stands over its cause. Inside a dialog, "No results" alone, the Close of the dialog
  being the way out. It is never drawn like an error: `text-muted`, and no state color.
-->
<script lang="ts">
  import type { IconName } from "../icons";
  import Button from "./Button.svelte";
  import { catalogInUse, textIn, type Text } from "./texts";
  import Tile from "./Tile.svelte";

  /** The one action of the state Empty. */
  interface EmptyAction {
    /** The text of its one action, a verb. */
    action: Text;
    /** What the action does. */
    onAction: () => void;
  }

  /** The state Empty on a screen: its cause and its one action. */
  interface OnAScreen extends EmptyAction {
    /** Where it is drawn: on a screen, the place it has when none is given. */
    place?: "screen";
    /** Why there is nothing. */
    cause: Text;
    /** The icon of what is missing. */
    icon?: IconName | undefined;
  }

  /** Nothing to show in the place of a list: one text, and an action when its rule gives one. */
  interface InAList extends Partial<EmptyAction> {
    /** Where it is drawn: in the place of a list. */
    place: "list";
    /** The text its rule gives. */
    cause: Text;
    /** The icon of what is missing. */
    icon: IconName;
  }

  /** The state Empty inside a dialog: "No results" alone. */
  interface InADialog {
    /** Where it is drawn: inside a dialog. */
    place: "dialog";
  }

  /** The properties of the state Empty. */
  type Properties = OnAScreen | InAList | InADialog;

  const properties: Properties = $props();

  const catalog = catalogInUse();
</script>

{#if properties.place === "dialog"}
  <div class="ceyx-text" data-state="empty">
    <p class="ceyx-muted ceyx-strong">{textIn(catalog, "common.no_results")}</p>
  </div>
{:else}
  <div class="empty ceyx-panel ceyx-arrives" data-state="empty">
    <Tile icon={properties.icon ?? "search"} size="large" tone="folder" />
    {#if properties.place !== "list"}
      <p class="ceyx-muted ceyx-strong">{textIn(catalog, "common.no_results")}</p>
    {/if}
    <p class="ceyx-muted">{textIn(catalog, properties.cause)}</p>
    {#if properties.action !== undefined && properties.onAction !== undefined}
      <Button text={properties.action} onActivate={properties.onAction} />
    {/if}
  </div>
{/if}

<style>
  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-12);
    padding: var(--space-48) var(--space-24);
    text-align: center;
    text-wrap: balance;
  }
</style>

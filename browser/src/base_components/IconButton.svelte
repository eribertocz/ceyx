<!--
  Icon button (DSG-10.3, DSG-8.1): an act a known icon says, where a text does not fit. Role
  `button`; its name is the text of its tooltip, never the icon alone, and it always has that
  tooltip. Enter and Space press it; its states are those of a button. Whatever the size of its
  icon, its target is that of DSG-5.4.
-->
<script lang="ts">
  import { Icon, type IconName } from "../icons";
  import { Pressed } from "./press.svelte";
  import { catalogInUse, textIn, type Text } from "./texts";
  import Tooltip from "./Tooltip.svelte";

  /** What an icon button can be doing (DSG-6.3). */
  type IconButtonState = "enabled" | "disabled";

  /** The properties of an icon button. */
  interface Properties {
    /** The text of its tooltip, which is also its accessible name. */
    text: Text;
    /** The icon that says the act. */
    icon: IconName;
    /** What it does when pressed. */
    onActivate: () => void;
    /** Whether it can be pressed. */
    status?: IconButtonState;
  }

  const { text, icon, onActivate, status = "enabled" }: Properties = $props();

  const catalog = catalogInUse();
  const pressed = new Pressed();

  function activate(): void {
    if (status !== "enabled") {
      return;
    }
    pressed.press();
    onActivate();
  }
</script>

<Tooltip {text} joining="names">
  {#snippet trigger()}
    <button
      type="button"
      class="ceyx-control ceyx-icon-button"
      data-component="icon-button"
      aria-label={textIn(catalog, text)}
      disabled={status === "disabled"}
      aria-disabled={status === "disabled" ? "true" : undefined}
      data-pressed={pressed.shown ? "" : undefined}
      onclick={activate}
    >
      <Icon name={icon} />
    </button>
  {/snippet}
</Tooltip>

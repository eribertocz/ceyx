<!--
  Icon button (DSG-10.3, DSG-8.1): an act a known icon says, where a text does not fit. Role
  `button`; its name is the text of its tooltip, never the icon alone, and it always has that
  tooltip. Enter and Space press it; its states are those of a button. Whatever the size of its
  icon, its target is that of DSG-5.4. It is Quiet in a bar, in a row and as "Close" (DSG-11.1). One
  that turns something on and off, as the star of a card, draws its icon full while it is on.
-->
<script lang="ts">
  import { Icon, type IconName } from "../icons";
  import type { TooltipSide } from "./catalog/tooltip-place";
  import { Pressed } from "./press.svelte";
  import { catalogInUse, textIn, type Text } from "./texts";
  import Tooltip from "./Tooltip.svelte";

  /** What an icon button can be doing (DSG-6.3). */
  type IconButtonState = "enabled" | "disabled";

  /** The emphasis of an icon button: standard, or Quiet. */
  type IconButtonEmphasis = "standard" | "quiet";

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
    /** Its emphasis (DSG-11.1). */
    emphasis?: IconButtonEmphasis;
    /** Whether its icon is drawn full: what it turns on is on (NAV-21.5). */
    full?: boolean;
    /** The side its tooltip stands at. */
    tooltip?: TooltipSide;
  }

  const {
    text,
    icon,
    onActivate,
    status = "enabled",
    emphasis = "standard",
    full = false,
    tooltip = "start",
  }: Properties = $props();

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

<Tooltip {text} joining="names" side={tooltip}>
  {#snippet trigger()}
    <button
      type="button"
      class="ceyx-control ceyx-icon-button ceyx-presses"
      data-component="icon-button"
      data-emphasis={emphasis}
      data-full={full ? "" : undefined}
      aria-label={textIn(catalog, text)}
      disabled={status === "disabled"}
      aria-disabled={status === "disabled" ? "true" : undefined}
      data-pressed={pressed.shown ? "" : undefined}
      onclick={activate}
    >
      <Icon name={icon} {full} />
    </button>
  {/snippet}
</Tooltip>

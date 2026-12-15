<!--
  Button (DSG-10.3): an act on the screen, named by a verb. Role `button` and its text; Enter and
  Space press it. Its states are those of DSG-6.3: hover, pressed (`selection` behind it for
  `duration.touch`), focus, disabled (`aria-disabled`, no focus, no act) and loading (a skeleton
  of its own shape and size, `aria-busy`, no act).
-->
<script lang="ts">
  import { Icon, type IconName } from "../icons";
  import { Pressed } from "./press.svelte";
  import { catalogInUse, textIn, type Text } from "./texts";

  /** What a button can be doing (DSG-6.3). */
  type ButtonState = "enabled" | "disabled" | "loading";

  /** The properties of a button. */
  interface Properties {
    /** Its text, a verb; also its accessible name. */
    text: Text;
    /** What it does when pressed. */
    onActivate: () => void;
    /** An icon before its text, which a screen reader does not read (DSG-8.1). */
    icon?: IconName;
    /** Whether it can be pressed, or is busy. */
    status?: ButtonState;
  }

  const { text, onActivate, icon, status = "enabled" }: Properties = $props();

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

<button
  type="button"
  class="ceyx-control"
  data-component="button"
  disabled={status === "disabled"}
  aria-disabled={status === "disabled" ? "true" : undefined}
  aria-busy={status === "loading" ? "true" : undefined}
  data-pressed={pressed.shown ? "" : undefined}
  onclick={activate}
>
  {#if icon !== undefined}
    <Icon name={icon} />
  {/if}
  <span>{textIn(catalog, text)}</span>
</button>

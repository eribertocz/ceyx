<!--
  Button (DSG-10.3): an act on the screen, named by a verb. Role `button` and its text; Enter and
  Space press it. Its states are those of DSG-6.3: hover, pressed (`selection` behind it for
  `duration.touch`), focus, disabled (`aria-disabled`, no focus, no act) and loading (a skeleton
  of its own shape and size, `aria-busy`, no act). Its emphasis is standard, or Primary for the one
  main act of a screen: `text-on-action` on `action` (DSG-10.5); Quiet, with no border and no surface
  at rest (DSG-11.1); or Negative, for the act that takes something away (DSG-12.6). A button with an icon whose act
  leaves the page is busy from the press until the page leaves: `loader-circle` turns in place of
  its icon, with `aria-busy`, and a second press does nothing (DSG-10.5).
-->
<script lang="ts">
  import { Icon, type IconName } from "../icons";
  import { Pressed } from "./press.svelte";
  import { catalogInUse, shownIn, type Shown } from "./texts";

  /** What a button can be doing (DSG-6.3). */
  type ButtonState = "enabled" | "disabled" | "loading";

  /**
   * The emphasis of a button: standard, Primary for the one main act of a screen, Quiet, or
   * Negative for the act that takes something away; or the name of an item of a row, which opens it
   * in its place.
   */
  type Emphasis = "standard" | "primary" | "quiet" | "negative" | "name";

  /** The properties of a button. */
  interface Properties {
    /** Its text, a verb; also its accessible name. */
    text: Shown;
    /** What it does when pressed. */
    onActivate: () => void;
    /** An icon before its text, which a screen reader does not read (DSG-8.1). */
    icon?: IconName;
    /** Whether it can be pressed, or is busy. */
    status?: ButtonState;
    /** Its emphasis (DSG-10.5). */
    emphasis?: Emphasis;
    /** Whether its act leaves the page, so that it is busy from the press (DSG-10.5). */
    leavesPage?: boolean;
    /** Whether it takes the first focus of the dialog that holds it (DSG-12.6). */
    first?: boolean;
  }

  const {
    text,
    onActivate,
    icon,
    status = "enabled",
    emphasis = "standard",
    leavesPage = false,
    first = false,
  }: Properties = $props();

  const catalog = catalogInUse();
  const pressed = new Pressed();
  let leaving = $state(false);
  const busy = $derived(leaving && icon !== undefined);

  function activate(): void {
    if (status !== "enabled" || busy) {
      return;
    }
    pressed.press();
    leaving = leavesPage;
    onActivate();
  }
</script>

<button
  type="button"
  class={emphasis === "name" ? "ceyx-named" : "ceyx-control ceyx-button ceyx-presses"}
  data-component="button"
  data-emphasis={emphasis}
  data-first-focus={first ? "" : undefined}
  data-busy={busy ? "" : undefined}
  disabled={status === "disabled"}
  aria-disabled={status === "disabled" ? "true" : undefined}
  aria-busy={status === "loading" || busy ? "true" : undefined}
  data-pressed={pressed.shown ? "" : undefined}
  onclick={activate}
>
  {#if busy}
    <span class="ceyx-turning"><Icon name="loader-circle" /></span>
  {:else if icon !== undefined}
    <Icon name={icon} />
  {/if}
  <span>{shownIn(catalog, text)}</span>
</button>

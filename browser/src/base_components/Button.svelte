<!--
  Button (DSG-10.3): an act on the screen, named by a verb. Role `button` and its text; Enter and
  Space press it. Its states are those of DSG-6.3: hover, pressed (`selection` behind it for
  `duration.touch`), focus, disabled (`aria-disabled`, no focus, no act) and loading (a skeleton
  of its own shape and size, `aria-busy`, no act). Its emphasis is standard, or Primary for the one
  main act of a screen: `text-on-action` on `action` (DSG-10.5). A button with an icon whose act
  leaves the page is busy from the press until the page leaves: `loader-circle` turns in place of
  its icon, with `aria-busy`, and a second press does nothing (DSG-10.5).
-->
<script lang="ts">
  import { Icon, type IconName } from "../icons";
  import { Pressed } from "./press.svelte";
  import { catalogInUse, textIn, type Text } from "./texts";

  /** What a button can be doing (DSG-6.3). */
  type ButtonState = "enabled" | "disabled" | "loading";

  /** The emphasis of a button: standard, or Primary for the one main act of a screen. */
  type Emphasis = "standard" | "primary";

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
    /** Its emphasis (DSG-10.5). */
    emphasis?: Emphasis;
    /** Whether its act leaves the page, so that it is busy from the press (DSG-10.5). */
    leavesPage?: boolean;
  }

  const {
    text,
    onActivate,
    icon,
    status = "enabled",
    emphasis = "standard",
    leavesPage = false,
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
  class="ceyx-control"
  data-component="button"
  data-emphasis={emphasis}
  data-busy={busy ? "" : undefined}
  disabled={status === "disabled"}
  aria-disabled={status === "disabled" ? "true" : undefined}
  aria-busy={status === "loading" || busy ? "true" : undefined}
  data-pressed={pressed.shown ? "" : undefined}
  onclick={activate}
>
  {#if busy}
    <span class="turning"><Icon name="loader-circle" /></span>
  {:else if icon !== undefined}
    <Icon name={icon} />
  {/if}
  <span>{textIn(catalog, text)}</span>
</button>

<style>
  /* One turn per `duration.move`, linear, also under reduced motion (DSG-10.5, DSG-7.3). */
  .turning {
    display: inline-flex;
    animation: turn var(--duration-move) linear infinite;
  }

  :global([data-motion="reduced"]) .turning {
    animation: turn var(--duration-move) linear infinite !important;
  }

  @keyframes turn {
    to {
      transform: rotate(1turn);
    }
  }
</style>

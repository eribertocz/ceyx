<!--
  Dialog (DSG-10.3, DSG-10.4): a decision or a short task that stops the screen; never a notice.
  A `dialog` with `aria-modal`, or an `alertdialog` for the session warning (SGN-4.7) and a risk
  of losing work (NAV-6.9), named by its title. The focus stays inside while it is open; Escape
  closes it, but never an `alertdialog`; when it closes, the focus returns to what had it when it
  opened, as soon as the dialog is gone, whatever the timing of the browser (DSG-5.8, DSG-10.3). It is at most `dialog.width` wide, and the whole width under 640 px (DSG-5.6), where
  it opens as a sheet from the bottom. The first focus is on what the dialog marks, such as "Cancel"
  when its act takes something away (DSG-12.6), else on its first control; "Close", in the corner of
  one that Escape closes, is the last. Wherever it is drawn from, it stands in the page itself, with its
  scrim over every bar (UXQ-1.5), and over the keyboard of the device (`device_keyboard.ts`). It moves as UXQ-5.1 says, and its act waits for no movement.
-->
<script lang="ts">
  import { Dialog } from "@ark-ui/svelte";
  import { onDestroy, tick, untrack, type Snippet } from "svelte";

  import { widthOf } from "../design_layer";
  import type { IconName } from "../icons";
  import { Following } from "./after_paint.svelte";
  import { standOverKeyboard } from "./device_keyboard";
  import { FocusReturn } from "./focus";
  import IconButton from "./IconButton.svelte";
  import { dialogMovement } from "./movement";
  import { SCROLLS_ANYWAY, lockScroll } from "./scroll_lock";
  import { catalogInUse, textIn, type Text } from "./texts";
  import Tile from "./Tile.svelte";

  /** A dialog, or an alert dialog that Escape does not close. */
  type DialogKind = "dialog" | "alertdialog";

  /** The properties of a dialog. */
  interface Properties {
    /** Its title, which is its name. */
    title: Text;
    /** Whether it is open. */
    open: boolean;
    /** What is done when it asks to close: Escape or "Close", for a dialog that is not an alert. */
    onClose?: () => void;
    /** Whether it is an alert dialog. */
    kind?: DialogKind;
    /** The icon of what it is about, for decoration. */
    icon?: IconName | undefined;
    /** Whether its act takes something away (DSG-12.6). */
    removes?: boolean;
    /** What it holds; nothing when its title says it all. */
    children?: Snippet | undefined;
    /** Its Buttons, in sight while what it holds scrolls. */
    buttons?: Snippet | undefined;
  }

  const {
    title,
    open,
    onClose,
    kind = "dialog",
    icon,
    removes = false,
    children,
    buttons,
  }: Properties = $props();

  const catalog = catalogInUse();
  let viewportWidth = $state(globalThis.innerWidth);
  let body: HTMLElement | undefined = $state();
  const sheet = $derived(widthOf(viewportWidth) === "narrow");
  const focusReturn = new FocusReturn();
  const answered = new Following(() => open, false);

  $effect.pre(() => {
    if (open) {
      untrack(() => {
        focusReturn.keep(document.activeElement);
      });
    }
  });

  // A dialog its screen takes away whole, as it closes, gives the focus back too, unless the screen
  // gave it to something else, such as the row that is left.
  onDestroy(() => {
    void tick().then(() => {
      if (document.activeElement === document.body) {
        focusReturn.giveBack();
      }
    });
  });
  $effect(() => (open && answered.current && !SCROLLS_ANYWAY ? lockScroll(document) : undefined));

  /** Takes `part` out of whatever layer it is drawn from, into the page itself. */
  function toPage(part: HTMLElement): { destroy: () => void } {
    document.body.append(part);
    return { destroy: () => part.remove() };
  }

  /**
   * What takes the first focus: what the person already pressed in the dialog, which was in sight a
   * moment before, as what they type next goes there; else what the dialog marks, if it does.
   */
  function firstFocus(): HTMLElement | null {
    const dialog = body?.closest(".ceyx-dialog");
    const pressed = document.activeElement;
    if (
      pressed instanceof HTMLElement &&
      pressed !== dialog &&
      dialog?.contains(pressed) === true
    ) {
      return pressed;
    }
    return dialog?.querySelector<HTMLElement>("[data-first-focus]") ?? null;
  }
</script>

<svelte:window bind:innerWidth={viewportWidth} />

<Dialog.Root
  open={open && answered.current}
  role={kind}
  modal
  closeOnEscape={kind === "dialog"}
  closeOnInteractOutside={false}
  restoreFocus={false}
  initialFocusEl={firstFocus}
  preventScroll={SCROLLS_ANYWAY}
  lazyMount
  unmountOnExit
  onExitComplete={() => {
    focusReturn.giveBack();
  }}
  onOpenChange={(details) => {
    if (!details.open) {
      onClose?.();
    }
  }}
>
  <!-- What holds its place where it is drawn from, while it stands in the page. -->
  <div class="anchor">
    <div class="anchor" use:toPage>
      <Dialog.Backdrop class="ceyx-dialog-backdrop" />
      <Dialog.Positioner class="ceyx-dialog-positioner" data-sheet={sheet ? "" : undefined}>
        <Dialog.Content
          class="ceyx-layer ceyx-dialog"
          data-component="dialog"
          onfocusin={(event: FocusEvent) => {
            focusReturn.taken(event.relatedTarget);
          }}
        >
          <div class="head" class:closes={kind === "dialog"} use:dialogMovement>
            {#if icon !== undefined}
              <Tile {icon} tone={removes ? "negative" : "item"} />
            {/if}
            <Dialog.Title class="ceyx-heading">{textIn(catalog, title)}</Dialog.Title>
          </div>
          <div class="body" bind:this={body} use:standOverKeyboard>
            {@render children?.()}
          </div>
          {#if buttons !== undefined}
            <div class="buttons">{@render buttons()}</div>
          {/if}
          {#if kind === "dialog"}
            <span class="close">
              <IconButton
                text="common.close"
                icon="x"
                emphasis="quiet"
                tooltip="end"
                onActivate={() => onClose?.()}
              />
            </span>
          {/if}
        </Dialog.Content>
      </Dialog.Positioner>
    </div>
  </div>
</Dialog.Root>

<style>
  .anchor {
    display: contents;
  }

  /*
   * The scrim keeps the pointer from the page. The library also takes it from the body, which every
   * element would inherit, so that the look of the whole page would be worked out again: it stops here.
   */
  :global(:where(body > *)) {
    pointer-events: auto;
  }

  :global(.ceyx-dialog-backdrop) {
    position: fixed;
    inset: 0;
    background-color: var(--color-scrim);
    z-index: var(--layer-2);
  }

  :global(.ceyx-dialog-positioner) {
    position: fixed;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: var(--space-24);
    z-index: var(--layer-2);
  }

  :global(.ceyx-dialog-positioner[data-sheet]) {
    align-items: flex-end;
    padding: 0;
  }

  :global(.ceyx-dialog-positioner) :global(.ceyx-dialog) {
    position: relative;
    display: flex;
    flex-direction: column;
    inline-size: min(var(--dialog-width), 100%);
    max-block-size: 100%;
    background-color: var(--color-surface-raised-2);
  }

  :global(.ceyx-dialog-positioner[data-sheet]) :global(.ceyx-dialog) {
    inline-size: 100%;
    max-block-size: calc(100% - var(--space-32));
    border-end-start-radius: 0;
    border-end-end-radius: 0;
  }

  /* Over the keyboard of the device it takes what is left, and what is low has its Buttons beside. */
  :global(.ceyx-dialog-positioner[data-over-keyboard]) {
    padding-block: var(--space-8) 0;
  }

  :global(.ceyx-dialog-positioner[data-over-keyboard]) :global(.ceyx-dialog) {
    max-block-size: 100%;
  }

  :global(.ceyx-dialog-positioner[data-over-keyboard][data-low]) {
    padding-block-start: 0;
  }

  :global(.ceyx-dialog-positioner[data-over-keyboard][data-low]) :global(.ceyx-dialog) {
    display: grid;
    grid-template-columns: minmax(0, 1fr) fit-content(66%);
    grid-template-rows: auto minmax(0, 1fr);
  }

  :global([data-over-keyboard][data-low]) .head.closes {
    grid-column: 1 / -1;
    min-block-size: var(--row-comfortable);
    box-sizing: border-box;
    padding-block: 0;
  }

  :global([data-over-keyboard][data-low]) .head :global(.ceyx-tile) {
    display: none;
  }

  :global([data-over-keyboard][data-low]) .body {
    padding-block: 0 var(--space-8);
  }

  :global([data-over-keyboard][data-low]) .buttons {
    align-content: end;
    padding-block: 0 var(--space-8);
    border-block-start: 0;
  }

  :global([data-over-keyboard][data-low]) .close {
    inset-block-start: 0;
  }

  /*
   * The dialog and each of its parts take a whole number of pixels, so that a sheet held to the
   * bottom of the screen draws every edge on whole pixels (TST-2.1): the title of `panel-title`
   * alone is 23.4 px high.
   */
  :global(.ceyx-dialog-positioner) :global(.ceyx-dialog),
  .head,
  .buttons {
    block-size: calc-size(auto, round(up, size, var(--stroke-1)));
  }

  .head {
    display: flex;
    flex: none;
    align-items: center;
    gap: var(--space-16);
    padding: var(--space-24) var(--space-24) var(--space-12);
  }

  .head.closes {
    padding-inline-end: calc(var(--space-24) + var(--row-comfortable));
  }

  .body {
    display: flex;
    flex: 0 1 auto;
    flex-direction: column;
    gap: var(--space-16);
    min-block-size: 0;
    padding: var(--space-4) var(--space-24) var(--space-24);
    overflow-y: auto;
    overscroll-behavior: contain;
  }

  .buttons {
    display: flex;
    flex: none;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--space-12);
    padding: var(--space-16) var(--space-24);
    border-block-start: var(--stroke-1) solid var(--color-border);
  }

  .close {
    position: absolute;
    inset-block-start: calc(var(--space-24) - var(--space-2));
    inset-inline-end: var(--space-16);
  }

  :global([data-sheet]) .head {
    padding: var(--space-16) var(--space-16) var(--space-8);
  }

  :global([data-sheet]) .head.closes {
    padding-inline-end: calc(var(--space-16) + var(--row-comfortable));
  }

  :global([data-sheet]) .body {
    padding: var(--space-4) var(--space-16) var(--space-16);
  }

  :global([data-sheet]) .buttons {
    padding: var(--space-12) var(--space-16);
  }

  :global([data-sheet]) .buttons > :global([data-component="button"]) {
    flex: 1 1 0;
  }

  :global([data-sheet]) .close {
    inset-block-start: calc(var(--space-16) - var(--space-2));
    inset-inline-end: var(--space-8);
  }
</style>

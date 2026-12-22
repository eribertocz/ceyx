<!--
  Dialog (DSG-10.3, DSG-10.4): a decision or a short task that stops the screen; never a notice.
  A `dialog` with `aria-modal`, or an `alertdialog` for the session warning (SGN-4.7) and a risk
  of losing work (NAV-6.9), named by its title. The focus stays inside while it is open; Escape
  closes it, but never an `alertdialog`; when it closes, the focus returns to what had it when it
  opened, as soon as the dialog is gone, whatever the timing of the browser (DSG-5.8, DSG-10.3). It is at most `dialog.width` wide, and the whole width under 640 px (DSG-5.6), where
  it opens as a sheet from the bottom.
-->
<script lang="ts">
  import { Dialog } from "@ark-ui/svelte";
  import { type Snippet, untrack } from "svelte";

  import { widthOf } from "../design_layer";
  import { FocusReturn } from "./focus";
  import { catalogInUse, textIn, type Text } from "./texts";

  /** A dialog, or an alert dialog that Escape does not close. */
  type DialogKind = "dialog" | "alertdialog";

  /** The properties of a dialog. */
  interface Properties {
    /** Its title, which is its name. */
    title: Text;
    /** Whether it is open. */
    open: boolean;
    /** What is done when it asks to close: Escape, for a dialog that is not an alert. */
    onClose: () => void;
    /** Whether it is an alert dialog. */
    kind?: DialogKind;
    /** What it holds. */
    children: Snippet;
  }

  const { title, open, onClose, kind = "dialog", children }: Properties = $props();

  const catalog = catalogInUse();
  let viewportWidth = $state(0);
  const sheet = $derived(widthOf(viewportWidth) === "narrow");
  const focusReturn = new FocusReturn();

  $effect.pre(() => {
    if (open) {
      untrack(() => {
        focusReturn.keep(document.activeElement);
      });
    }
  });
</script>

<svelte:window bind:innerWidth={viewportWidth} />

<Dialog.Root
  {open}
  role={kind}
  modal
  closeOnEscape={kind === "dialog"}
  closeOnInteractOutside={false}
  restoreFocus={false}
  lazyMount
  unmountOnExit
  onExitComplete={() => {
    focusReturn.giveBack();
  }}
  onOpenChange={(details) => {
    if (!details.open) {
      onClose();
    }
  }}
>
  <Dialog.Backdrop class="ceyx-dialog-backdrop" />
  <Dialog.Positioner class="ceyx-dialog-positioner" data-sheet={sheet ? "" : undefined}>
    <Dialog.Content
      class="ceyx-layer ceyx-dialog"
      data-component="dialog"
      onfocusin={(event: FocusEvent) => {
        focusReturn.taken(event.relatedTarget);
      }}
    >
      <Dialog.Title class="ceyx-dialog-title">{textIn(catalog, title)}</Dialog.Title>
      {@render children()}
    </Dialog.Content>
  </Dialog.Positioner>
</Dialog.Root>

<style>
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
    z-index: var(--layer-2);
  }

  :global(.ceyx-dialog-positioner[data-sheet]) {
    align-items: flex-end;
  }

  :global(.ceyx-dialog-positioner) :global(.ceyx-dialog) {
    display: flex;
    flex-direction: column;
    gap: var(--space-16);
    inline-size: min(var(--dialog-width), 100%);
    padding: var(--space-24);
    border-radius: var(--radius-panel);
    background-color: var(--color-surface-raised-2);
  }

  /*
   * The sheet and each of its parts take a whole number of pixels, so that a sheet held to the
   * bottom of the screen draws every edge on whole pixels (TST-2.1): the title of `panel-title`
   * alone is 23.4 px high.
   */
  :global(.ceyx-dialog-positioner) :global(.ceyx-dialog),
  :global(.ceyx-dialog-positioner) :global(.ceyx-dialog > *) {
    block-size: calc-size(auto, round(up, size, var(--stroke-1)));
  }

  :global(.ceyx-dialog-positioner[data-sheet]) :global(.ceyx-dialog) {
    inline-size: 100%;
    border-end-start-radius: 0;
    border-end-end-radius: 0;
  }

  :global(.ceyx-dialog-positioner) :global(.ceyx-dialog-title) {
    margin: 0;
    font-size: var(--font-size-panel-title-font-size);
    font-weight: var(--font-size-panel-title-font-weight);
    line-height: var(--font-size-panel-title-line-height);
  }
</style>

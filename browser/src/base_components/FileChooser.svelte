<!--
  File chooser (DSG-10.3): one file to send (an import, EXP-7). A Button that opens the file
  picker of the system, joined to a native `input` of type `file` that is not drawn, and an area
  that takes a dropped file; the group is named by its label. Enter and Space open the picker. It
  names the kinds it accepts and the largest size; chosen, it shows the name and the size of the
  file and a button "Remove {name}" (`x`, DSG-10.7). A file of a kind it does not accept, or
  larger than its largest size, is not chosen, and the error says why under it, in `negative`
  with its icon and "Error" (DSG-6.4). Its states: hover (`surface-sunken` behind the area), focus,
  disabled, error, chosen.
-->
<script lang="ts">
  import { tick } from "svelte";

  import Button from "./Button.svelte";
  import { fileChoice } from "./catalog/file-choice";
  import { sizeText } from "./catalog/file-size";
  import FieldError from "./FieldError.svelte";
  import IconButton from "./IconButton.svelte";
  import { catalogInUse, textIn, type Text } from "./texts";
  import Tile from "./Tile.svelte";

  /** The kinds a File chooser accepts. */
  interface Kinds {
    /** The endings of the names of the files of those kinds, with their dot (`.zip`). */
    readonly endings: readonly string[];
    /** How the kinds are written for a person (`ZIP`). */
    readonly shown: string;
  }

  /** The properties of a File chooser. */
  interface Properties {
    /** The label of the chooser, which is its name. */
    label: Text;
    /** The kinds it accepts. */
    kinds: Kinds;
    /** The largest size of a file, in bytes. */
    largestBytes: number;
    /** The person's formats (`es-ES`, `en-US`, ...), in which sizes are written. */
    formats: string;
    /** The file chosen, if any. */
    chosen: File | undefined;
    /** What is done when a file is chosen, or removed (none). */
    onChoose: (file: File | undefined) => void;
    /** What happened to the file, when the screen could not use it. */
    error?: Text | undefined;
    /** Whether it cannot be used now. */
    disabled?: boolean;
  }

  const {
    label,
    kinds,
    largestBytes,
    formats,
    chosen,
    onChoose,
    error,
    disabled = false,
  }: Properties = $props();

  const catalog = catalogInUse();
  const id = $props.id();
  let input: HTMLInputElement | undefined = $state();
  let group: HTMLElement | undefined = $state();
  let refused = $state<Text | undefined>(undefined);
  let dragging = $state(false);

  const largest = $derived(sizeText(largestBytes, formats));
  const shownError = $derived(refused ?? error);

  function take(file: File | undefined): void {
    if (file === undefined || disabled) {
      return;
    }
    const choice = fileChoice(file, { endings: kinds.endings, largestBytes });
    if (choice.ok) {
      refused = undefined;
      void replace(file);
      return;
    }
    refused =
      choice.problem === "wrong_kind"
        ? { key: "component.file.wrong_kind", arguments: { kinds: kinds.shown, size: largest } }
        : { key: "component.file.too_large", arguments: { size: largest } };
  }

  /**
   * Puts `file`, or none, in the place of what is chosen. The button pressed leaves with it, so the
   * focus, when it was on it, goes to the button that takes its place (DSG-5.8).
   */
  async function replace(file: File | undefined): Promise<void> {
    const isInside = group?.contains(document.activeElement) ?? false;
    onChoose(file);
    await tick();
    if (isInside) {
      group?.querySelector<HTMLElement>(".area button")?.focus();
    }
  }

  function onDrop(event: DragEvent): void {
    event.preventDefault();
    dragging = false;
    take(event.dataTransfer?.files[0]);
  }
</script>

<div
  class="ceyx-file"
  data-component="file-chooser"
  role="group"
  aria-labelledby={`${id}-label`}
  aria-describedby={shownError === undefined ? `${id}-accepts` : `${id}-accepts ${id}-error`}
  data-dragging={dragging ? "" : undefined}
  data-disabled={disabled ? "" : undefined}
  bind:this={group}
  ondragover={(event) => {
    event.preventDefault();
    dragging = !disabled;
  }}
  ondragleave={() => (dragging = false)}
  ondrop={onDrop}
>
  <span class="ceyx-label" id={`${id}-label`}>{textIn(catalog, label)}</span>
  {#if chosen === undefined}
    <span class="area">
      <Tile icon="file-up" />
      <span class="choose">
        <Button
          text="component.file.choose"
          status={disabled ? "disabled" : "enabled"}
          onActivate={() => input?.click()}
        />
      </span>
      <span class="drop">{textIn(catalog, "component.file.drop")}</span>
    </span>
  {:else}
    <span class="area chosen">
      <span class="name">{chosen.name}</span>
      <span class="size">{sizeText(chosen.size, formats)}</span>
      <IconButton
        text={{ key: "component.file.remove", arguments: { name: chosen.name } }}
        icon="x"
        emphasis="quiet"
        tooltip="end"
        onActivate={() => {
          void replace(undefined);
        }}
      />
    </span>
  {/if}
  <span class="accepts" id={`${id}-accepts`}>
    {textIn(catalog, {
      key: "component.file.accepts",
      arguments: { kinds: kinds.shown, size: largest },
    })}
  </span>
  {#if shownError !== undefined}
    <FieldError id={`${id}-error`} message={shownError} />
  {/if}
  <input
    bind:this={input}
    type="file"
    hidden
    tabindex="-1"
    accept={kinds.endings.join(",")}
    {disabled}
    onchange={(event) => {
      take(event.currentTarget.files?.[0]);
      event.currentTarget.value = "";
    }}
  />
</div>

<style>
  .ceyx-file {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    font-family: var(--font-size-text-font-family);
    font-size: var(--font-size-text-font-size);
    line-height: var(--font-size-text-line-height);
  }

  .area {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-12);
    padding: var(--space-32) var(--space-16);
    border: var(--stroke-1) dashed var(--color-border-control);
    border-radius: var(--radius-panel);
    background-color: var(--color-surface-sunken);
    text-align: center;
  }

  .ceyx-file[data-dragging] .area {
    border-color: var(--color-action);
    background-color: var(--color-selection);
  }

  .chosen {
    flex-direction: row;
    padding: var(--space-8) var(--space-8) var(--space-8) var(--space-16);
    border-style: solid;
    text-align: start;
  }

  .chosen > .name {
    flex: 1;
    min-inline-size: 0;
  }

  .name {
    font-weight: var(--font-size-panel-title-font-weight);
    overflow-wrap: anywhere;
  }

  .drop,
  .size,
  .accepts {
    color: var(--color-text-muted);
  }

  .accepts {
    font-size: var(--font-size-label-font-size);
    line-height: var(--font-size-label-line-height);
  }

  @media (forced-colors: active) {
    .area {
      border-color: ButtonText;
    }
  }
</style>

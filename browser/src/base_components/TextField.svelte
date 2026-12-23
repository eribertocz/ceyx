<!--
  Text field (DSG-10.3): one short value typed in a form. A native `input`, a `textbox` named by
  the label joined to it; Enter submits its form. Its limit (a name of 200 characters) is said
  under it once 90 % of it is reached, and an error says what to change (ERR-5.4), in `negative`
  with its icon and "Error" (DSG-6.4). Its states: hover (`surface-sunken` behind it), focus (the
  ring of DSG-5.5), disabled (`text-muted`, `aria-disabled`, no focus), read-only, error.
-->
<script lang="ts">
  import { characterCount, limitIsSaid } from "./catalog/text-limit";
  import FieldError from "./FieldError.svelte";
  import { catalogInUse, textIn, type Text } from "./texts";

  /** What a text field can be: typed in, only read, or not usable now. */
  type FieldState = "enabled" | "read-only" | "disabled";

  /** The properties of a text field. */
  interface Properties {
    /** The label joined to it, which is its name. */
    label: Text;
    /** The value. */
    value: string;
    /** What is done when the value is typed. */
    onInput: (value: string) => void;
    /** What Enter does: it submits what the field is of, such as the act of its dialog. */
    onEnter?: (() => void) | undefined;
    /** The most characters it takes, if it has a limit. */
    limit?: number | undefined;
    /** What to change, when the value cannot be used. */
    error?: Text | undefined;
    /** Whether it can be typed in. */
    status?: FieldState;
    /** The name of the value in its form. */
    name?: string | undefined;
    /** Whether it takes the first focus of its dialog, while it can be typed in. */
    first?: boolean;
  }

  const {
    label,
    value,
    onInput,
    onEnter,
    limit,
    error,
    status = "enabled",
    name,
    first = false,
  }: Properties = $props();

  const catalog = catalogInUse();
  const id = $props.id();
  const count = $derived(characterCount(value));
  const limitSaid = $derived(limit !== undefined && limitIsSaid(count, limit));
  const described = $derived(
    [limitSaid ? `${id}-limit` : "", error === undefined ? "" : `${id}-error`]
      .filter((part) => part !== "")
      .join(" "),
  );
</script>

<span class="ceyx-text-field" data-component="text-field">
  <label class="ceyx-label" for={id}>{textIn(catalog, label)}</label>
  <input
    class="ceyx-control field"
    {id}
    {name}
    type="text"
    {value}
    maxlength={limit}
    data-first-focus={first && status !== "disabled" ? "" : undefined}
    disabled={status === "disabled"}
    readonly={status === "read-only"}
    aria-disabled={status === "disabled" ? "true" : undefined}
    aria-invalid={error === undefined ? undefined : "true"}
    aria-describedby={described === "" ? undefined : described}
    oninput={(event) => {
      onInput(event.currentTarget.value);
    }}
    onkeydown={(event) => {
      // Enter while a word is being composed ends the word, and nothing else.
      if (event.key === "Enter" && !event.isComposing) {
        onEnter?.();
      }
    }}
  />
  {#if limitSaid && limit !== undefined}
    <span class="limit" id={`${id}-limit`}>
      {textIn(catalog, {
        key: "component.text_field.limit",
        arguments: { count: String(count), limit: String(limit) },
      })}
    </span>
  {/if}
  {#if error !== undefined}
    <FieldError id={`${id}-error`} message={error} />
  {/if}
</span>

<style>
  .ceyx-text-field {
    display: inline-flex;
    flex-direction: column;
    gap: var(--space-4);
    min-inline-size: 0;
  }

  .field {
    justify-content: flex-start;
    inline-size: 100%;
    cursor: text;
  }

  .field:disabled {
    cursor: default;
  }

  .limit {
    color: var(--color-text-muted);
    font-size: var(--font-size-label-font-size);
    line-height: var(--font-size-label-line-height);
  }
</style>

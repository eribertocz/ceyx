<!--
  The theme (NAV-14.2, DSG-1.5): three choices drawn as small previews of a light screen, a dark
  screen and one half of each, named "Light", "Dark" and "As the system". A `radiogroup` of native
  radio buttons, named by its label: the arrow keys move and choose. The chosen one has the focus
  ring color as its border and a check mark. The previews are drawn in the themes they show.
-->
<script lang="ts">
  import { catalogInUse, textIn } from "../../base_components";
  import { Icon } from "../../icons";
  import { THEME_CHOICES, type ThemeChoice } from "./choices";

  /** The properties of the theme choice. */
  interface Properties {
    /** The theme chosen. */
    value: ThemeChoice;
    /** What is done when another theme is chosen. */
    onChoose: (theme: ThemeChoice) => void;
  }

  const { value, onChoose }: Properties = $props();

  const catalog = catalogInUse();
  const label = "preferences-theme-label";
</script>

<div class="theme" role="radiogroup" aria-labelledby={label}>
  <span class="name" id={label}>{textIn(catalog, "preferences.theme")}</span>
  <div class="choices">
    {#each THEME_CHOICES as choice (choice.value)}
      <label class="choice" data-chosen={choice.value === value ? "" : undefined}>
        <input
          class="radio"
          type="radio"
          name="theme"
          value={choice.value}
          checked={choice.value === value}
          onchange={() => onChoose(choice.value)}
        />
        <span class="preview" data-preview={choice.value} aria-hidden="true">
          {#each choice.value === "system" ? (["light", "dark"] as const) : [choice.value] as half (half)}
            <span class="screen" data-theme={half}>
              <span class="bar"></span>
              <span class="panels">
                <span class="panel"><span class="mark"></span><span class="mark"></span></span>
                <span class="panel"><span class="line"></span></span>
              </span>
            </span>
          {/each}
          {#if choice.value === value}
            <span class="check"><Icon name="check" size={16} /></span>
          {/if}
        </span>
        <span class="text">
          <Icon name={choice.icon} size={16} />{textIn(catalog, choice.text)}
        </span>
      </label>
    {/each}
  </div>
</div>

<style>
  .theme {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
    padding-block: var(--space-16);
  }

  .choices {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--space-12);
  }

  .choice {
    display: flex;
    min-inline-size: 0;
    flex-direction: column;
    gap: var(--space-8);
    cursor: pointer;
  }

  .radio {
    position: absolute;
    opacity: 0;
    inline-size: var(--stroke-1);
    block-size: var(--stroke-1);
    margin: 0;
  }

  .preview {
    position: relative;
    display: flex;
    overflow: hidden;
    block-size: var(--size-class-small-height);
    max-block-size: calc(var(--space-48) * 2);
    border: var(--stroke-2) solid var(--color-border);
    border-radius: var(--radius-panel);
  }

  .choice[data-chosen] .preview {
    border-color: var(--color-focus);
  }

  .radio:focus-visible + .preview {
    outline: var(--stroke-focus) solid var(--color-focus);
    outline-offset: var(--stroke-focus-offset);
  }

  .screen {
    display: flex;
    flex: 1;
    min-inline-size: 0;
    flex-direction: column;
    gap: var(--space-8);
    padding: var(--space-8);
    background-color: var(--color-surface-dimmed);
  }

  .bar {
    inline-size: 30%;
    block-size: var(--space-4);
    border-radius: var(--radius-full);
    background-color: var(--color-border);
  }

  .panels {
    display: flex;
    flex: 1;
    gap: var(--space-8);
  }

  .panel {
    display: flex;
    flex: 1;
    min-inline-size: 0;
    align-items: flex-end;
    gap: var(--space-4);
    padding: var(--space-8);
    border: var(--stroke-1) solid var(--color-border);
    border-radius: var(--radius-control);
    background-color: var(--color-surface-raised-1);
  }

  .mark {
    inline-size: var(--space-8);
    block-size: 60%;
    border-radius: var(--radius-mark);
    background-color: var(--color-chart-ceyx-1);
  }

  .mark + .mark {
    block-size: 90%;
    background-color: var(--color-chart-ceyx-2);
  }

  .line {
    flex: 1;
    block-size: 50%;
    border-block-start: var(--stroke-2) solid var(--color-chart-ceyx-1);
  }

  .check {
    position: absolute;
    inset-block-start: var(--space-8);
    inset-inline-end: var(--space-8);
    display: inline-flex;
    border-radius: var(--radius-full);
    background-color: var(--color-action);
    color: var(--color-text-on-action);
  }

  .text {
    display: inline-flex;
    align-items: center;
    gap: var(--space-4);
  }

  .choice:not([data-chosen]) .text {
    color: var(--color-text-muted);
  }

  .choice[data-chosen] .text {
    font-weight: var(--font-size-label-font-weight);
  }
</style>

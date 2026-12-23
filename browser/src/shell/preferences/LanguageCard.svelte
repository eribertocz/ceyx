<!--
  The card "Language and formats" (NAV-14.2): the interface language, a Segmented control of the
  two languages, each written in its own language and marked with its `lang` (DSG-9.2, NAV-6.7);
  and the `formats` locale, a Select of the closed list of the capabilities (DSG-4.12), under its
  label an example of a number and a date in the chosen format.
-->
<script lang="ts">
  import { SegmentedControl, Select } from "../../base_components";
  import type { Preferences } from "../../server_client/calls/index";
  import type { Language, TextKey } from "../../texts";
  import Card from "./Card.svelte";
  import { LANGUAGE_CHOICES, formatsExample, type Choice } from "./choices";
  import Row from "./Row.svelte";

  /** The properties of the card. */
  interface Properties {
    /** The identifier of its `h2`. */
    id: string;
    /** The preferences on screen. */
    preferences: Preferences;
    /** The interface language. */
    language: Language;
    /** The `formats` locale shown. */
    formats: string;
    /** The `formats` locales offered, as choices. */
    locales: readonly Choice<string>[];
    /** Whether the controls are under their labels. */
    stacked: boolean;
    /** The key of the text of the failure of its last change, if any. */
    failure: TextKey | undefined;
    /** What the person chose. */
    onChoose: (preferences: Preferences) => void;
    /** What closes the notice of the failure. */
    onDismiss: () => void;
  }

  const properties: Properties = $props();

  /** Marks each option of the language control with the language it is written in. */
  function markLanguages(element: HTMLElement): void {
    for (const choice of LANGUAGE_CHOICES) {
      element
        .querySelector(`input[type="radio"][value="${choice.value}"]`)
        ?.closest('[data-part="item"]')
        ?.setAttribute("lang", choice.value);
    }
  }
</script>

<Card
  heading={{ text: "preferences.section.language", id: properties.id }}
  failure={properties.failure}
  onDismiss={properties.onDismiss}
>
  <div class="ceyx-lines" {@attach markLanguages}>
    <Row stacked={properties.stacked}>
      <SegmentedControl
        labelLook="strong"
        label="preferences.language"
        options={LANGUAGE_CHOICES}
        value={properties.language}
        onChoose={(language) => properties.onChoose({ ...properties.preferences, language })}
      />
    </Row>
    <Row
      stacked={properties.stacked}
      hint={{
        key: "preferences.formats.example",
        arguments: { example: formatsExample(properties.formats) },
      }}
    >
      <Select
        labelLook="strong"
        label="preferences.formats"
        options={properties.locales}
        value={properties.formats}
        onChoose={(formats) => properties.onChoose({ ...properties.preferences, formats })}
      />
    </Row>
  </div>
</Card>

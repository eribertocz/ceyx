<!--
  The card "Appearance" (NAV-14.2): the theme as three small drawings of a screen (NAV-21.15); then high contrast (DSG-1.6),
  reduced motion (DSG-7.3) and the density (DSG-5.4) as Segmented controls, each with its hint
  under its label.
-->
<script lang="ts">
  import { SegmentedControl, ThemePictures } from "../../base_components";
  import type { Preferences } from "../../server_client/calls/index";
  import type { TextKey } from "../../texts";
  import Card from "./Card.svelte";
  import {
    DENSITY_CHOICES,
    HIGH_CONTRAST_CHOICES,
    REDUCED_MOTION_CHOICES,
    THEME_CHOICES,
    densityChoiceOf,
    withDensity,
  } from "./choices";
  import Row from "./Row.svelte";

  /** The properties of the card. */
  interface Properties {
    /** The identifier of its `h2`. */
    id: string;
    /** The preferences on screen. */
    preferences: Preferences;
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
</script>

<Card
  heading={{ text: "preferences.section.appearance", id: properties.id }}
  failure={properties.failure}
  onDismiss={properties.onDismiss}
>
  <div class="ceyx-lines">
    <div>
      <ThemePictures
        label="preferences.theme"
        looks={THEME_CHOICES}
        value={properties.preferences.theme ?? "system"}
        onChoose={(theme) => properties.onChoose({ ...properties.preferences, theme })}
      />
    </div>
    <Row stacked={properties.stacked} hint="preferences.high_contrast.hint">
      <SegmentedControl
        labelLook="strong"
        label="preferences.high_contrast"
        options={HIGH_CONTRAST_CHOICES}
        value={properties.preferences.high_contrast ?? "system"}
        onChoose={(high_contrast) =>
          properties.onChoose({ ...properties.preferences, high_contrast })}
      />
    </Row>
    <Row stacked={properties.stacked} hint="preferences.reduced_motion.hint">
      <SegmentedControl
        labelLook="strong"
        label="preferences.reduced_motion"
        options={REDUCED_MOTION_CHOICES}
        value={properties.preferences.reduced_motion ?? "system"}
        onChoose={(reduced_motion) =>
          properties.onChoose({ ...properties.preferences, reduced_motion })}
      />
    </Row>
    <Row stacked={properties.stacked} hint="preferences.density.hint">
      <SegmentedControl
        labelLook="strong"
        label="preferences.density"
        options={DENSITY_CHOICES}
        value={densityChoiceOf(properties.preferences)}
        onChoose={(density) => properties.onChoose(withDensity(properties.preferences, density))}
      />
    </Row>
  </div>
</Card>

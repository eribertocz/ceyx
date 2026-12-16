<!--
  Every base component of 0.2.0 in each of its states, for the tests of the components by
  keyboard, by pointer and by the automatic checker. `last` shows what was done last. The Link,
  the Menu with link items and the dialog that holds the state Empty come last, so that the
  order of the components before them does not change.
-->
<script lang="ts">
  import {
    Button,
    Dialog,
    EmptyState,
    ErrorState,
    IconButton,
    Link,
    MenuButton,
    Notice,
    SegmentedControl,
    Select,
  } from "../../../../src/base_components";

  type Tone = "positive" | "warning" | "negative";

  let last = $state("");
  let presses = $state(0);
  let segment = $state("en");
  let language = $state("es");
  let dialogOpen = $state(false);
  let emptyDialogOpen = $state(false);
  let tones = $state<Tone[]>(["positive", "warning", "negative"]);

  function closeNotice(tone: Tone): void {
    tones = tones.filter((shown) => shown !== tone);
    last = `closed ${tone}`;
  }
</script>

<output data-testid="last">{last}</output>
<output data-testid="presses">{presses}</output>
<output data-testid="segment">{segment}</output>
<output data-testid="language">{language}</output>

<div class="row" data-testid="buttons">
  <Button
    text="common.continue"
    icon="check"
    onActivate={() => {
      last = "continue";
      presses += 1;
    }}
  />
  <Button text="common.details" status="disabled" onActivate={() => (last = "details")} />
  <Button text="common.retry" status="loading" onActivate={() => (last = "retry")} />
</div>
<div class="row" data-testid="icon-button">
  <IconButton text="common.close" icon="x" onActivate={() => (last = "close")} />
</div>
<SegmentedControl
  label="signin.language"
  options={[
    { value: "es", text: "language.es" },
    { value: "en", text: "language.en" },
    { value: "more", text: "frame.more" },
  ]}
  value={segment}
  onChoose={(value) => (segment = value)}
/>
<MenuButton
  text="frame.more"
  acts={[
    { value: "help", text: "frame.menu.help" },
    { value: "shortcuts", text: "frame.menu.shortcuts" },
    { value: "sign-out", text: "frame.menu.sign_out" },
  ]}
  onAct={(value) => (last = value)}
/>
<Select
  label="signin.language"
  options={[
    { value: "es", text: "language.es" },
    { value: "en", text: "language.en" },
  ]}
  value={language}
  onChoose={(value) => (language = value)}
/>
<Button text="screen.preferences" onActivate={() => (dialogOpen = true)} />
<Dialog title="screen.preferences" open={dialogOpen} onClose={() => (dialogOpen = false)}>
  <Button text="common.close" onActivate={() => (dialogOpen = false)} />
</Dialog>
<div class="column" data-testid="notices">
  {#each tones as tone (tone)}
    <Notice {tone} message="notice.not_found.title" onClose={() => closeNotice(tone)} />
  {/each}
</div>
<EmptyState
  cause="notice.not_found.title"
  action="notice.go_home"
  onAction={() => (last = "go home")}
/>
<ErrorState cause="notice.not_found.title" requestId="req-7" onRetry={() => (last = "retry")} />
<div class="row" data-testid="links" id="links">
  <Link text="frame.skip_link" href="#links" />
  <Link text="frame.menu.help" href="https://help.example.org/start" />
</div>
<MenuButton
  text="frame.menu.label"
  acts={[
    { href: "https://help.example.org/start", text: "frame.menu.help" },
    { href: "#shortcuts", text: "frame.menu.shortcuts" },
    { value: "sign-out", text: "frame.menu.sign_out" },
  ]}
  onAct={(value) => (last = value)}
/>
<Button text="screen.home" onActivate={() => (emptyDialogOpen = true)} />
<Dialog title="screen.home" open={emptyDialogOpen} onClose={() => (emptyDialogOpen = false)}>
  <EmptyState place="dialog" />
  <Button text="common.close" onActivate={() => (emptyDialogOpen = false)} />
</Dialog>

<style>
  .row {
    display: flex;
    gap: var(--space-8);
    padding: var(--space-4);
  }

  .column {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }
</style>

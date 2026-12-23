<!--
  A screen made only for the tests of the live region in a real browser: a `main` with the heading
  of its screen, Home or Preferences; a button that goes to the other one (NAV-6.2), one that fails
  in place (ERR-5.6), and the live region of the screen (NAV-6.9), told of the browser's connection
  (ERR-5.4). The count of the times the requests were tried again is `data-tries` of `main`.
-->
<script lang="ts">
  import { tick } from "svelte";

  import { catalogInUse, textIn } from "../../../../src/base_components";
  import { Announcer, LiveRegion, watchConnection } from "../../../../src/shell/announce";

  const catalog = catalogInUse();
  let tries = $state(0);
  let screen: "screen.home" | "screen.preferences" = $state("screen.home");
  let main: HTMLElement | undefined = $state();

  const announcer = new Announcer(() => {
    tries += 1;
  });

  $effect(() => watchConnection(window, navigator.onLine, (event) => announcer.connection(event)));

  async function navigate(): Promise<void> {
    screen = screen === "screen.home" ? "screen.preferences" : "screen.home";
    await tick();
    if (main !== undefined) {
      announcer.navigated(main);
    }
  }
</script>

<main bind:this={main} data-tries={tries}>
  <h1>{textIn(catalog, screen)}</h1>
  <button type="button" data-action="navigate" onclick={navigate}>Go</button>
  <button
    type="button"
    data-action="fail"
    onclick={() => announcer.error("request-1", "error.act_unavailable.title")}
  >
    Fail
  </button>
  <LiveRegion {announcer} />
</main>

<style>
  main {
    min-block-size: 100dvh;
    padding: var(--space-16);
    background-color: var(--color-surface);
    color: var(--color-text);
    font-family: var(--font-family-interface);
  }

  button {
    background-color: var(--color-surface);
    color: var(--color-text);
  }
</style>

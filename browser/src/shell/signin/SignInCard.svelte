<!--
  The card of the Sign-in screen (NAV-13.2). Its `h1` is `signin.button`, visually hidden
  (NAV-6.6). In it, in this order: whose it is (the installation's logo, scaled to fit inside
  `signin.logo.width` × `signin.logo.height`, its text alternative the installation's name, else
  "Ceyx"; without a logo the mark of Ceyx and "Ceyx" in the size `title`; under it the
  installation's name, when it has one); the notice of a failed sign-in; the Primary Button, busy
  from the press until the page leaves, disabled while "Too many attempts" counts down, absent
  with "No role", and `common.retry` after "Could not sign in"; and the help line, except with
  "No role".
-->
<script lang="ts">
  import { Button, catalogInUse, textIn } from "../../base_components";
  import type { BrandMark } from "../frame/brand";
  import type { SignInNotice as Notice } from "./notice";
  import SignInNotice from "./SignInNotice.svelte";

  /** The properties of the card. */
  interface Properties {
    /** What stands for the company in the theme in use. */
    brand: BrandMark;
    /** The installation's name, when it has one. */
    name: string | undefined;
    /** The notice of a failed sign-in, when the address carried one. */
    notice: Notice | undefined;
    /** The seconds left of the wait of "Too many attempts". */
    seconds: number;
    /** The address of the mark of Ceyx. */
    mark: string;
    /** What the button does: go to the provider. */
    onSignIn: () => void;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  const product = $derived(textIn(catalog, "frame.product_name"));
  const kind = $derived(properties.notice?.kind);
</script>

<section class="card" data-part="card">
  <h1 class="hidden">{textIn(catalog, "signin.button")}</h1>
  <div class="whose">
    {#if properties.brand.kind === "logo"}
      <img
        class="logo"
        src={properties.brand.address}
        alt={properties.brand.name ?? product}
        data-part="logo"
      />
    {:else}
      <img class="mark" src={properties.mark} alt="" data-part="mark" />
      <p class="product">{product}</p>
    {/if}
    {#if properties.name !== undefined}
      <p class="name">{properties.name}</p>
    {/if}
  </div>
  {#if properties.notice !== undefined}
    <SignInNotice notice={properties.notice} seconds={properties.seconds} />
  {/if}
  {#if kind !== "no-role"}
    <span class="action">
      <Button
        text={kind === "could-not-sign-in" ? "common.retry" : "signin.button"}
        icon="log-in"
        emphasis="primary"
        leavesPage={true}
        status={kind === "too-many-attempts" && properties.seconds > 0 ? "disabled" : "enabled"}
        onActivate={properties.onSignIn}
      />
    </span>
    <p class="help">{textIn(catalog, "signin.help")}</p>
  {/if}
</section>

<style>
  .card {
    display: flex;
    flex-direction: column;
    gap: var(--space-24);
    box-sizing: border-box;
    inline-size: 100%;
    padding-block: var(--space-32);
    padding-inline: var(--space-32);
    border: var(--stroke-1) solid var(--color-border);
    border-radius: var(--radius-panel);
    background-color: var(--color-surface-raised-1);
    color: var(--color-text);
    font-family: var(--font-size-text-font-family);
    font-size: var(--font-size-text-font-size);
    line-height: var(--font-size-text-line-height);
  }

  :global([data-width="narrow"]) .card {
    padding-inline: var(--space-24);
  }

  .hidden {
    position: absolute;
    inline-size: var(--stroke-1);
    block-size: var(--stroke-1);
    margin: 0;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  .whose {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-12);
    text-align: center;
  }

  .logo {
    display: block;
    inline-size: auto;
    block-size: auto;
    max-inline-size: var(--signin-logo-width);
    max-block-size: var(--signin-logo-height);
  }

  .mark {
    display: block;
  }

  p {
    margin: 0;
  }

  .product {
    font-size: var(--font-size-title-font-size);
    font-weight: var(--font-size-title-font-weight);
    line-height: var(--font-size-title-line-height);
  }

  .name,
  .help {
    color: var(--color-text-muted);
  }

  .action {
    display: flex;
  }

  .action :global([data-component="button"]) {
    flex: 1;
  }

  .help {
    font-size: var(--font-size-label-font-size);
    line-height: var(--font-size-label-line-height);
    text-align: center;
  }
</style>

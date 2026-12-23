<!--
  The form of the Sign-in screen (NAV-13.2, NAV-21.14), in this order: the installation's logo, when
  it has one, scaled to fit inside `signin.logo.width` × `signin.logo.height`; the `h1` with the
  name of the installation, else `frame.product_name`; `signin.what`; the notice of a failed
  sign-in; the Primary Button, busy from the press until the page leaves, disabled while "Too many
  attempts" counts down, absent with "No role", and `common.retry` after "Could not sign in"; and
  the help line, except with "No role".
-->
<script lang="ts">
  import { Button, catalogInUse, textIn } from "../../base_components";
  import type { BrandMark } from "../frame/brand";
  import type { SignInNotice as Notice } from "./notice";
  import SignInNotice from "./SignInNotice.svelte";

  /** The properties of the form. */
  interface Properties {
    /** What stands for the company in the theme in use. */
    brand: BrandMark;
    /** The installation's name, when it has one. */
    name: string | undefined;
    /** The notice of a failed sign-in, when the address carried one. */
    notice: Notice | undefined;
    /** The seconds left of the wait of "Too many attempts". */
    seconds: number;
    /** What the button does: go to the provider. */
    onSignIn: () => void;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  const title = $derived(properties.name ?? textIn(catalog, "frame.product_name"));
  const kind = $derived(properties.notice?.kind);
</script>

<section class="form" data-part="form">
  {#if properties.brand.kind === "logo"}
    <img class="logo" src={properties.brand.address} alt="" data-part="logo" />
  {/if}
  <div class="ceyx-stack">
    <h1 class="ceyx-title">{title}</h1>
    <p class="ceyx-muted">{textIn(catalog, "signin.what")}</p>
  </div>
  {#if properties.notice !== undefined}
    <SignInNotice notice={properties.notice} seconds={properties.seconds} />
  {/if}
  {#if kind !== "no-role"}
    <div class="action">
      <Button
        text={kind === "could-not-sign-in" ? "common.retry" : "signin.button"}
        icon="log-in"
        emphasis="primary"
        leavesPage={true}
        status={kind === "too-many-attempts" && properties.seconds > 0 ? "disabled" : "enabled"}
        onActivate={properties.onSignIn}
      />
      <p class="ceyx-second">{textIn(catalog, "signin.help")}</p>
    </div>
  {/if}
</section>

<style>
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-24);
    inline-size: min(var(--signin-card-width), 100%);
  }

  .logo {
    display: block;
    align-self: start;
    inline-size: auto;
    block-size: auto;
    max-inline-size: var(--signin-logo-width);
    max-block-size: var(--signin-logo-height);
  }

  .action {
    display: grid;
    gap: var(--space-12);
  }
</style>

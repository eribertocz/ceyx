<!--
  The form of the Sign-in screen (NAV-13.2, NAV-21.14), in this order: the installation's logo, when
  it has one, scaled to fit inside `signin.logo.width` × `signin.logo.height`; the `h1` with the
  name of the installation, else `frame.product_name`; `signin.what`; the notice of a failed
  sign-in; the Primary Button, busy from the press until the page leaves, disabled while "Too many
  attempts" counts down, absent with "No role", and `common.retry` with its icon after "Could not sign in"; and
  the help line, except with "No role".

  With several identity providers (REL-6.1) the `h1` is `signin.choose`, under it the name of the
  installation, and in place of the one button the card of the choices: a row for each of them, in
  their order, named by `signin.with`, also after "Could not sign in".
-->
<script lang="ts">
  import { Button, Choices, catalogInUse, textIn } from "../../base_components";
  import type { BrandMark } from "../frame/brand";
  import type { Issuer } from "./address";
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
    /** The identity providers, when there are several; none with one. */
    issuers: readonly Issuer[];
    /** Whether the browser brought the page back: nothing comes in again. */
    isBack: boolean;
    /** What a button does: go to the provider, the one of the button when there are several. */
    onSignIn: (issuer?: Issuer) => void;
  }

  const properties: Properties = $props();

  const catalog = catalogInUse();
  const whose = $derived(properties.name ?? textIn(catalog, "frame.product_name"));
  const isChoice = $derived(properties.issuers.length > 0);
  const kind = $derived(properties.notice?.kind);
  const isWaiting = $derived(kind === "too-many-attempts" && properties.seconds > 0);
  const choices = $derived(
    properties.issuers.map(({ id, name }) => ({
      key: id.text,
      name,
      text: { key: "signin.with", arguments: { name } } as const,
    })),
  );

  /** Goes to the identity provider whose identifier is `key`. */
  function choose(key: string): void {
    properties.onSignIn(properties.issuers.find(({ id }) => id.text === key));
  }
</script>

<section class="form" data-part="form">
  {#if properties.brand.kind === "logo"}
    <img class="logo" src={properties.brand.address} alt="" data-part="logo" />
  {/if}
  <div class="ceyx-stack">
    <h1 class="ceyx-title">{isChoice ? textIn(catalog, "signin.choose") : whose}</h1>
    <p class="ceyx-muted">{isChoice ? whose : textIn(catalog, "signin.what")}</p>
  </div>
  {#if properties.notice !== undefined}
    <SignInNotice notice={properties.notice} seconds={properties.seconds} />
  {/if}
  {#if kind !== "no-role"}
    <div class="action">
      {#if isChoice}
        <Choices {choices} disabled={isWaiting} arrives={!properties.isBack} onChoose={choose} />
      {:else}
        <Button
          text={kind === "could-not-sign-in" ? "common.retry" : "signin.button"}
          icon={kind === "could-not-sign-in" ? "refresh-cw" : "log-in"}
          emphasis="primary"
          leavesPage={true}
          status={isWaiting ? "disabled" : "enabled"}
          onActivate={() => properties.onSignIn()}
        />
      {/if}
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
    overflow-wrap: anywhere;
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

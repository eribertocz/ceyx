<!--
  The card of the person (NAV-14.2): the initials of the name in a circle, the name and, under it,
  the e-mail in `text-muted`, as sign-in copies them (SGN-3.7). Without a name, the e-mail alone;
  without either, the screen draws no card. Its texts are the person's own, shown as text.
-->
<script lang="ts">
  import { Initials } from "../../base_components";
  import Card from "./Card.svelte";

  /** The properties of the card of the person. */
  interface Properties {
    /** The name of the person, if sign-in copied one. */
    name: string | undefined;
    /** The e-mail of the person, if sign-in copied one. */
    email: string | undefined;
  }

  const { name, email }: Properties = $props();
</script>

<Card>
  <div class="person">
    {#if name !== undefined}<Initials {name} />{/if}
    <p class="ceyx-stack ceyx-text">
      {#if name !== undefined}<span class="ceyx-strong">{name}</span>{/if}
      {#if email !== undefined}<span class="ceyx-second">{email}</span>{/if}
    </p>
  </div>
</Card>

<style>
  .person {
    display: flex;
    align-items: center;
    gap: var(--space-16);
    padding-block-end: var(--space-8);
  }
</style>

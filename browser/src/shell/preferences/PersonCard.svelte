<!--
  The card of the person (NAV-14.2): the initials of the name in a circle, the name and, under it,
  the e-mail in `text-muted`, as sign-in copies them (SGN-3.7). Without a name, the e-mail alone;
  without either, the screen draws no card. Its texts are the person's own, shown as text.
-->
<script lang="ts">
  import Card from "./Card.svelte";
  import { initialsOf } from "./choices";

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
    {#if name !== undefined}
      <span class="initials" aria-hidden="true">{initialsOf(name)}</span>
    {/if}
    <p class="identity">
      {#if name !== undefined}
        <span class="name">{name}</span>
      {/if}
      {#if email !== undefined}
        <span class="email">{email}</span>
      {/if}
    </p>
  </div>
</Card>

<style>
  .person {
    display: flex;
    align-items: center;
    gap: var(--space-16);
  }

  .initials {
    display: inline-flex;
    flex: none;
    align-items: center;
    justify-content: center;
    inline-size: var(--space-48);
    block-size: var(--space-48);
    border-radius: var(--radius-full);
    background-color: var(--color-action);
    color: var(--color-text-on-action);
    font-size: var(--font-size-panel-title-font-size);
    font-weight: var(--font-size-panel-title-font-weight);
  }

  .identity {
    display: flex;
    flex-direction: column;
    margin: 0;
    min-inline-size: 0;
  }

  .name {
    font-size: var(--font-size-panel-title-font-size);
    font-weight: var(--font-size-panel-title-font-weight);
    line-height: var(--font-size-panel-title-line-height);
  }

  .email {
    color: var(--color-text-muted);
    font-size: var(--font-size-label-font-size);
    line-height: var(--font-size-label-line-height);
    overflow-wrap: anywhere;
  }
</style>

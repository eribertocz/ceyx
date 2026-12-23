<!--
  The index of the Preferences screen (NAV-14.6): a `navigation` landmark named "Sections", a list
  of the three section names as links to their `h2`; the section in view is marked as current
  (`aria-current="true"`). The screen draws it at its start side from 1 024 px.
-->
<script lang="ts">
  import { Link, catalogInUse, textIn } from "../../base_components";
  import { SECTIONS, SECTION_ORDER, scrolledToEnd, sectionInView } from "./sections";

  const catalog = catalogInUse();

  let current: string = $state(SECTIONS.language.id);

  /** Finds the section in view from where the headings are. */
  function follow(): void {
    const selector = SECTION_ORDER.map((section) => `#${section.id}`).join(", ");
    const places = Array.from(document.querySelectorAll(selector), (heading) => ({
      id: heading.id,
      top: heading.getBoundingClientRect().top,
    }));
    current = sectionInView(
      places,
      globalThis.innerHeight,
      scrolledToEnd(
        globalThis.scrollY,
        document.documentElement.scrollHeight,
        globalThis.innerHeight,
      ),
      SECTIONS.language.id,
    );
  }

  /** Marks the link of the section in view inside `list` as current. */
  function markCurrent(list: HTMLElement): void {
    for (const link of list.querySelectorAll("a")) {
      if (link.getAttribute("href") === `#${current}`) {
        link.setAttribute("aria-current", "true");
      } else {
        link.removeAttribute("aria-current");
      }
    }
  }
</script>

<svelte:window onscroll={follow} onresize={follow} />

<nav class="index" aria-label={textIn(catalog, "preferences.sections")}>
  <ul class="links" {@attach markCurrent}>
    {#each SECTION_ORDER as section (section.id)}
      <li>
        <Link text={section.text} href={`#${section.id}`} icon={section.icon} place="list" />
      </li>
    {/each}
  </ul>
</nav>

<style>
  .index {
    position: sticky;
    inset-block-start: calc(var(--over) + var(--space-24) + var(--space-4));
    align-self: start;
  }

  .links {
    margin: 0;
    padding: 0;
    list-style: none;
  }
</style>

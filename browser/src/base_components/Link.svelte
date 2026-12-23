<!--
  Link (DSG-10.3): going to another address, or to a place of the same screen; never an act. A
  native `a` with `href`, named by its text; Enter follows it. An address of another origin opens
  in a new tab, with `rel="noopener noreferrer"`. Its states are default (the color `action`,
  underlined, so that color is not its only sign), hover (`surface-sunken` behind it) and focus
  (the ring of DSG-5.5). A Link may lead to the screen or the area shown, with
  `aria-current="page"` (NAV-16.2, NAV-15.2). In a list of places, which itself says that it holds
  links, it has no underline, may have an icon, and the one shown is drawn as Selected (DSG-11.4,
  DSG-11.5). As the name of an item in a row or on a card it is drawn as that name; on a card the
  whole card leads there.
-->
<script lang="ts">
  import { Icon, type IconName } from "../icons";
  import { linkOpening } from "./catalog/link";
  import { catalogInUse, shownIn, type Shown } from "./texts";

  /** The list of places a link stands in: the bar at the side, that of a phone, tabs, an index. */
  type Place = "bar" | "bottom" | "tab" | "list";

  /** The properties of a link. */
  interface Properties {
    /** Its text, which is its accessible name: of the catalog, or content such as a folder name. */
    text: Shown;
    /** The address it goes to. */
    href: string;
    /** Whether it leads to the screen or the area shown (NAV-16.2, NAV-15.2). */
    current?: boolean;
    /** The list of places it stands in, if any (DSG-11.4). */
    place?: Place | undefined;
    /** Its icon in a list of places (DSG-11.5). */
    icon?: IconName | undefined;
    /** Whether only its icon is in sight, its text being its name (DSG-11.5). */
    collapsed?: boolean;
    /** Whether it is the name of an item of a row, of a card, which it covers whole, or of a path. */
    names?: "row" | "card" | "path" | undefined;
    /** The start and the length of the part of its text that matches a search (NAV-21.4). */
    match?: readonly [start: number, length: number] | undefined;
  }

  const {
    text,
    href,
    current = false,
    place,
    icon,
    collapsed = false,
    names,
    match,
  }: Properties = $props();

  const catalog = catalogInUse();
  const opening = $derived(linkOpening(href, location.origin));
  const shown = $derived(shownIn(catalog, text));
</script>

<a
  class={place === undefined ? "ceyx-link" : "ceyx-place"}
  class:ceyx-presses={place === "bar" || place === "bottom"}
  class:ceyx-covers={names === "card"}
  data-component="link"
  data-place={place}
  data-names={names}
  data-collapsed={collapsed ? "" : undefined}
  {href}
  aria-current={current ? "page" : undefined}
  target={opening.tab === "new" ? "_blank" : undefined}
  rel={opening.tab === "new" ? opening.rel : undefined}
>
  {#if place === "tab" && current}<span class="mark"></span>{/if}
  {#if icon !== undefined}<Icon name={icon} />{/if}
  {#if match !== undefined}
    <span>
      {shown.slice(0, match[0])}<mark class="ceyx-match">
        {shown.slice(match[0], match[0] + match[1])}
      </mark>{shown.slice(match[0] + match[1])}
    </span>
  {:else if place === undefined}
    {shown}
  {:else}
    <span class="text">{shown}</span>
  {/if}
</a>

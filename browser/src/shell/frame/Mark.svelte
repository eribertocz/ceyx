<!--
  The mark of Ceyx (IDY-1.2), with the text alternative it needs, if any. Which of its drawings is
  shown follows its size and the surface it is on (IDY-1.4), and is the work of the look of the marks
  (`look/marks.css`): the one of a dark surface on the bar at the side and on the hero, that of the
  theme on the page, and one ink, in the color of the text, in high contrast, forced colors and print.
-->
<script lang="ts">
  import { markDrawing, type MarkSize, type MarkSurface } from "./brand";

  /** The properties of the mark. */
  interface Properties {
    /** Its text alternative; empty when a text beside it says the name. */
    name?: string;
    /** The surface it is on. */
    surface: MarkSurface;
    /** Its size in CSS px. */
    size?: MarkSize;
    /** Whether it moves in its place, to say "wait" (IDY-3.2). */
    isMoving?: boolean;
  }

  const { name = "", surface, size = 32, isMoving = false }: Properties = $props();
</script>

<span
  class="ceyx-mark"
  role={name === "" ? undefined : "img"}
  aria-label={name === "" ? undefined : name}
  aria-hidden={name === "" ? "true" : undefined}
  data-part="mark"
  data-surface={surface}
  data-size={size}
  data-file={isMoving ? "moving" : markDrawing(size)}
></span>

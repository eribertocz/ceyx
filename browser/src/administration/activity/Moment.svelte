<!--
  The moment of a record of the activity log: alone in its row, where the outcome has no column, with
  the Chip of the outcome beside it when it was not done, so that a refused act never reads as done
  (NAV-15.9).
-->
<script lang="ts">
  import { Chip } from "../../base_components";
  import type { ActivityRecordDocument } from "../../server_client/calls/index";
  import { outcomeLook, outcomeText } from "../areas/records";

  /** The properties of the moment. */
  interface Properties {
    /** The record. */
    record: ActivityRecordDocument;
    /** Its moment, in the person's formats. */
    text: string;
  }

  const { record, text }: Properties = $props();
</script>

<span class="ceyx-named">
  <span class="ceyx-strong">{text}</span>
  {#if record.outcome !== "done"}
    <Chip text={outcomeText(record)} {...outcomeLook(record)} />
  {/if}
</span>

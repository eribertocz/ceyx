<!--
  The two Buttons of the range shown (NAV-15.6): `admin.activity.verify`, whose answer is a Notice,
  positive when the log is whole and negative with its first problem; and `admin.activity.download`,
  which hands the records of the range to the person. A refused call is a negative Notice.
-->
<script lang="ts">
  import { Button, catalogInUse } from "../../base_components";
  import type { AdministrationPorts } from "../areas/ports";
  import type { ActivityRange } from "../areas/range";
  import { failureText } from "../folders/failure";
  import { daysOf, fileNameOf, saveFile, verificationNotice } from "./range_acts";

  /** The properties of the Buttons. */
  interface Properties {
    /** The range shown. */
    range: ActivityRange;
    /** The time zone of the device. */
    timeZone: string;
    /** What the area is drawn with. */
    ports: AdministrationPorts;
  }

  const { range, timeZone, ports }: Properties = $props();

  const catalog = catalogInUse();
  let verifying = $state(false);
  let downloading = $state(false);

  /** Verifies the chains of the range and says what was found. */
  async function verify(): Promise<void> {
    verifying = true;
    const { from, to } = daysOf(range, ports.now(), timeZone);
    const called = await ports.calls.administration().verify(from, to, "act");
    verifying = false;
    ports.voice.notice({
      identity: "activity verify",
      ...(called.kind === "document"
        ? verificationNotice(called.value, catalog, ports.formats)
        : { tone: "negative" as const, message: failureText(called) }),
    });
  }

  /** Downloads the records of the range. */
  async function download(): Promise<void> {
    downloading = true;
    const days = daysOf(range, ports.now(), timeZone);
    const called = await ports.calls.administration().download(days.from, days.to, "act");
    downloading = false;
    if (called.kind === "document") {
      saveFile(called.value, fileNameOf(days));
      return;
    }
    ports.voice.notice({
      identity: "activity download",
      tone: "negative",
      message: failureText(called),
    });
  }
</script>

<div class="acts">
  <Button
    text="admin.activity.verify"
    status={verifying ? "loading" : "enabled"}
    onActivate={() => void verify()}
  />
  <Button
    text="admin.activity.download"
    status={downloading ? "loading" : "enabled"}
    onActivate={() => void download()}
  />
</div>

<style>
  .acts {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-8);
  }
</style>

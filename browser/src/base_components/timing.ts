/**
 * The times the components wait, read from the tokens document (DSG-5.10), for the parts that
 * take them as numbers of milliseconds rather than as custom properties.
 */
import { TOKENS_DOCUMENT } from "../design_layer";

/** The milliseconds of the token `<group>.<name>`; none when it is not a duration in `ms`. */
function milliseconds(group: "delay" | "duration", name: string): number | undefined {
  const token = TOKENS_DOCUMENT[group][name];
  if (token === undefined || !("$value" in token)) {
    return undefined;
  }
  const value: unknown = token.$value;
  if (typeof value !== "object" || value === null || !("unit" in value) || !("value" in value)) {
    return undefined;
  }
  return value.unit === "ms" && typeof value.value === "number" ? value.value : undefined;
}

/** How long the pointer rests before a tooltip or a preview shows: `delay.rest` (DSG-6.1). */
export const REST_DELAY: number = milliseconds("delay", "rest") ?? 0;

/** How long a pressed control shows `selection` behind it: `duration.touch` (DSG-6.3). */
export const PRESS_DURATION: number = milliseconds("duration", "touch") ?? 0;

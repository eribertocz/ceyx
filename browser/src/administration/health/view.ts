/**
 * What the area Health shows of `ceyx.health` (NAV-15.8, CON-67.5, ADM-3.12): the state of the
 * identity provider, of storage and of the damage found, each with its icon and its text, never by
 * color alone (DSG-1.4); the lines of each card; and the servers whose configuration differs.
 */
import { sizeText, type Shown, type Text } from "../../base_components";
import type { IconName } from "../../icons";
import type { HealthDocument } from "../../server_client/calls/administration";
import type { TextKey } from "../../texts";
import { countOf, momentText } from "../folders/dates";

/** The tone of a state: its color of DSG-2.6. */
export type StateTone = "positive" | "warning" | "negative";

/** A state, with its text. */
export interface HealthState {
  /** Its tone. */
  readonly tone: StateTone;
  /** Its text. */
  readonly text: TextKey;
}

/** The icon of each tone; `triangle-alert` is `triangle-exclamation-point` in Lucide 1.88. */
export const STATE_ICONS: Readonly<Record<StateTone, IconName>> = {
  positive: "circle-check",
  warning: "triangle-exclamation-point",
  negative: "circle-exclamation-point",
};

/** A server alive. */
export type Server = HealthDocument["servers"][number];

/** An object found damaged. */
export type Damage = HealthDocument["damage"][number];

/** A line of a card: a text of the catalog and its value, content or a text. */
export interface HealthLine {
  /** What the value is. */
  readonly label: TextKey;
  /** The value. */
  readonly value: Shown;
}

/** The state of the identity provider. */
export function providerState(health: HealthDocument): HealthState {
  return health.identity_provider.state === "reachable"
    ? { tone: "positive", text: "admin.health.reachable" }
    : { tone: "negative", text: "admin.health.unreachable" };
}

/** The state of each state of storage. */
const STORAGE_STATES: Readonly<Record<HealthDocument["storage"]["state"], HealthState>> = {
  writable: { tone: "positive", text: "admin.health.writable" },
  read_only: { tone: "warning", text: "admin.health.read_only" },
  unreachable: { tone: "negative", text: "admin.health.unreachable" },
};

/** The state of storage: a server in read-only mode is read only whatever its store says. */
export function storageState(health: HealthDocument): HealthState {
  const { state } = health.storage;
  return STORAGE_STATES[health.read_only && state === "writable" ? "read_only" : state];
}

/** The state of the damage: found by a read or by the last verification, or none. */
export function damageState(health: HealthDocument): HealthState {
  return health.damage.length > 0 || (health.damaged ?? 0) > 0
    ? { tone: "negative", text: "admin.health.damage" }
    : { tone: "positive", text: "admin.health.no_damage" };
}

/** The lines of each card that has lines, by the card. */
export type HealthLines = Readonly<
  Record<"identity_provider" | "storage" | "feeds" | "index" | "limits", readonly HealthLine[]>
>;

/** The lines of the cards of `health`, in the person's `formats`. */
export function linesOf(health: HealthDocument, formats: string): HealthLines {
  const moment = (instant: string) => ({ content: momentText(instant, formats) });
  const number = (value: number) => ({ content: countOf(value, formats).shown });
  const seconds = (value: number): Text => ({
    key: "admin.health.seconds",
    arguments: { seconds: countOf(value, formats) },
  });
  return {
    identity_provider: [
      { label: "admin.health.checked_at", value: moment(health.identity_provider.checked_at) },
    ],
    storage: [
      { label: "admin.health.last_proof_at", value: moment(health.storage.last_proof_at) },
      { label: "admin.health.clock_offset", value: seconds(health.storage.clock_offset_seconds) },
    ],
    feeds: [{ label: "admin.health.feeds_lag", value: seconds(health.feeds_lag_seconds) }],
    index: [
      { label: "admin.health.index.entries", value: number(health.index.entries) },
      {
        label: "admin.health.index.memory",
        value: { content: sizeText(health.index.memory_bytes, formats) },
      },
    ],
    limits: [
      {
        label: "admin.health.limits.requests_per_minute",
        value: number(health.limits.requests_per_minute),
      },
      { label: "admin.health.limits.servers_alive", value: number(health.limits.servers_alive) },
    ],
  };
}

/** How many of `servers` have the version and the configuration of `server`. */
function sharing(servers: readonly Server[], server: Server): number {
  return servers.filter(
    (each) => each.version === server.version && each.configuration === server.configuration,
  ).length;
}

/**
 * Whether the configuration of `server` differs (ADM-2.4): among the servers of its version, it is
 * not the most frequent one, or it is as frequent as another, since nothing says which is right.
 */
export function differs(health: HealthDocument, server: Server): boolean {
  const mine = sharing(health.servers, server);
  return (
    health.configurations_differ &&
    health.servers.some(
      (each) =>
        each.version === server.version &&
        each.configuration !== server.configuration &&
        sharing(health.servers, each) >= mine,
    )
  );
}

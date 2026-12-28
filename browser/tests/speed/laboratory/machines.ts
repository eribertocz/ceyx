/**
 * The two machines on which a budget of the browser is judged (PRF-2.3, PRF-2.4), as
 * `perf/reference-machine.toml` describes them: the size of their window and their touch, for the
 * configuration of a suite, and their processor and their network, which a page takes from the
 * browser. Today no runner has the graphics adapter of PRF-2.3, so what is measured with them is
 * "not on the reference machine" and judged by nothing (PRF-2.1).
 */
import type { CDPSession, Page } from "@playwright/test";

/** A machine, as the browser imitates it. */
export interface Machine {
  /** Its window, in CSS pixels. */
  readonly window: { readonly width: number; readonly height: number };
  /** Whether its reader touches it. */
  readonly touch: boolean;
  /** How many times slower its processor is than the one of the machine that runs the browser. */
  readonly processorSlowdown: number;
  /** The speed of its network in both directions, in millions of bits per second. */
  readonly megabitsPerSecond: number;
  /** The round trip of its network, in milliseconds. */
  readonly roundTrip: number;
}

/** The reference computer (PRF-2.3). */
export const REFERENCE_COMPUTER: Machine = {
  window: { width: 1920, height: 1080 },
  touch: false,
  processorSlowdown: 1,
  megabitsPerSecond: 50,
  roundTrip: 20,
};

/** The phone profile (PRF-2.4): what this specification calls "4G". */
export const PHONE_PROFILE: Machine = {
  window: { width: 390, height: 844 },
  touch: true,
  processorSlowdown: 4,
  megabitsPerSecond: 9,
  roundTrip: 170,
};

/** The bytes of a million of bits. */
const BYTES_OF_A_MEGABIT = 1_000_000 / 8;

/** Gives `session`, one of a page, the processor and the network of `machine`. */
export async function imitate(session: Pick<CDPSession, "send">, machine: Machine): Promise<void> {
  const throughput = machine.megabitsPerSecond * BYTES_OF_A_MEGABIT;
  await session.send("Network.enable");
  await session.send("Network.emulateNetworkConditions", {
    offline: false,
    latency: machine.roundTrip,
    downloadThroughput: throughput,
    uploadThroughput: throughput,
  });
  await session.send("Emulation.setCPUThrottlingRate", { rate: machine.processorSlowdown });
}

/** Gives `page` the processor and the network of `machine`, before it loads anything. */
export async function onMachine(page: Page, machine: Machine): Promise<void> {
  await imitate(await page.context().newCDPSession(page), machine);
}

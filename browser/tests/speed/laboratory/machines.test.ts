import type { CDPSession } from "@playwright/test";
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import { imitate, PHONE_PROFILE, REFERENCE_COMPUTER, type Machine } from "./machines";

const MACHINES = readFileSync(
  new URL("../../../../perf/reference-machine.toml", import.meta.url),
  "utf8",
);

/** The text of the table `name` of the reference machines, until the next one. */
function table(name: string): string {
  const [, after = ""] = MACHINES.split(`\n[${name}]\n`);
  return after.split("\n[")[0] ?? "";
}

/** What the file says of the window and the network of `machine`. */
function described(machine: Machine): string[] {
  const { width, height } = machine.window;
  const network = `megabits_per_second = ${machine.megabitsPerSecond}, round_trip_ms = ${machine.roundTrip}`;
  return [`window = [${width}, ${height}]`, `network = { ${network} }`];
}

/** What a session is told when it imitates `machine`. */
async function told(machine: Machine): Promise<Map<string, unknown>> {
  const sent = new Map<string, unknown>();
  const send = (method: string, parameters?: unknown): Promise<void> => {
    sent.set(method, parameters);
    return Promise.resolve();
  };
  await imitate({ send } as unknown as Pick<CDPSession, "send">, machine);
  return sent;
}

describe("the reference machines of the browser", () => {
  it("prf_2_3_the_reference_computer_is_the_one_of_the_file", async () => {
    for (const line of described(REFERENCE_COMPUTER)) {
      expect(table("reference_computer")).toContain(line);
    }
    const sent = await told(REFERENCE_COMPUTER);
    expect(sent.get("Emulation.setCPUThrottlingRate")).toEqual({ rate: 1 });
    expect(sent.get("Network.emulateNetworkConditions")).toEqual({
      offline: false,
      latency: 20,
      downloadThroughput: 6_250_000,
      uploadThroughput: 6_250_000,
    });
  });

  it("prf_2_4_the_phone_profile_is_the_one_of_the_file", async () => {
    const phone = table("phone_profile");
    for (const line of described(PHONE_PROFILE)) {
      expect(phone).toContain(line);
    }
    expect(phone).toContain(`touch = ${PHONE_PROFILE.touch}`);
    expect(phone).toContain(`processor_slowdown = ${PHONE_PROFILE.processorSlowdown}`);
    const sent = await told(PHONE_PROFILE);
    expect(sent.get("Emulation.setCPUThrottlingRate")).toEqual({ rate: 4 });
    expect(sent.get("Network.emulateNetworkConditions")).toMatchObject({
      latency: 170,
      downloadThroughput: 1_125_000,
    });
  });
});

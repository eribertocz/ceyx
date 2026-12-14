import { describe, expect, test } from "vitest";

import { ServerCalls } from "../../../src/server_client/calls/index";
import { FakeTimers, documentAnswer, errorAnswer, errorMembers } from "../fakes";
import { RecordingServer, jsonAnswer, recordingPorts } from "./documents";

/** The calls of `server`, with waits that end at once. */
function callsOf(server: RecordingServer): ServerCalls {
  return new ServerCalls(recordingPorts(server, new FakeTimers()));
}

/** A `ceyx.installation` with `members` added. */
function installation(members: Record<string, unknown> = {}): Record<string, unknown> {
  return {
    contract: "ceyx.installation",
    contract_version: "1.0.0",
    development: false,
    language: "es",
    locale: "es-BO",
    ...members,
  };
}

describe("the installation values", () => {
  test("con_43_1_the_installation_is_read_with_no_header_of_the_api", async () => {
    const server = new RecordingServer([jsonAnswer(installation())]);
    const called = await callsOf(server).installation();
    expect(called.kind).toBe("document");
    expect(server.routes).toEqual([["GET", "/installation"]]);
    const headers = server.recorded[0]?.headers;
    expect(headers?.get("Ceyx-Request")).toBeNull();
    expect(headers?.get("Ceyx-Contract-Version")).toBeNull();
  });

  test("con_43_1_the_test_case_24_brand_name_light_logo_and_help_are_read", async () => {
    const brand = {
      name: "Transportes del Sur",
      logo_light: `/brand/${"4d".repeat(32)}`,
      help: "https://help.example.invalid/ceyx",
    };
    const server = new RecordingServer([jsonAnswer(installation(brand))]);
    const called = await callsOf(server).installation();
    if (called.kind !== "document") {
      throw new Error(`not read: ${called.kind}`);
    }
    expect(called.value.name).toBe(brand.name);
    expect(called.value.logo_light).toBe(brand.logo_light);
    expect(called.value.logo_dark).toBeUndefined();
    expect(called.value.help).toBe(brand.help);
    expect(called.value.development).toBe(false);
  });

  test("con_43_1_the_test_case_25_without_brand_nothing_of_the_brand_is_read", async () => {
    const server = new RecordingServer([jsonAnswer(installation())]);
    const called = await callsOf(server).installation();
    if (called.kind !== "document") {
      throw new Error(`not read: ${called.kind}`);
    }
    for (const field of ["name", "logo_light", "logo_dark", "scale", "typeface"] as const) {
      expect(called.value[field]).toBeUndefined();
    }
  });

  test("con_43_1_an_answer_that_is_not_a_ceyx_installation_is_unreadable", async () => {
    const server = new RecordingServer([
      jsonAnswer(installation({ contract: "ceyx.person" })),
      jsonAnswer(installation({ colour: "#ffffff" })),
      documentAnswer("not json"),
    ]);
    const calls = callsOf(server);
    for (let attempt = 0; attempt < 3; attempt += 1) {
      expect(await calls.installation()).toEqual({ kind: "unreadable", status: 200 });
    }
  });

  test("con_43_1_an_error_answer_and_no_answer_are_told_apart", async () => {
    const error = errorMembers({
      code: "CYX_INTERNAL",
      class: "internal",
      message: "Something failed.",
    });
    delete error["retry_after_seconds"];
    const server = new RecordingServer([errorAnswer(500, error), "network_failure"]);
    const calls = callsOf(server);
    expect(await calls.installation()).toMatchObject({ kind: "error", status: 500 });
    expect(await calls.installation()).toEqual({ kind: "unreachable" });
    expect(server.recorded).toHaveLength(2);
  });
});

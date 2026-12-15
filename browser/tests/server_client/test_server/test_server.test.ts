import { describe, expect, test } from "vitest";

import { ServerCalls } from "../../../src/server_client/calls/index";
import { testServerPorts } from "../../../src/server_client/test_server/index";

/** The calls of the preview, through the test implementation of the ports. */
function previewCalls(): ServerCalls {
  return new ServerCalls(testServerPorts());
}

/** Ignores every change of the person's record. */
const quietListener = { changed: () => undefined, failed: () => undefined };

describe("the test implementation of the server client", () => {
  test("cin_3_6_the_preview_reads_invented_installation_values", async () => {
    const called = await previewCalls().installation();
    expect(called.kind).toBe("document");
  });

  test("cin_3_6_the_preview_reads_invented_capabilities", async () => {
    const called = await previewCalls().capabilities().ask("act");
    expect(called.kind).toBe("document");
  });

  test("cin_3_6_the_preview_reads_an_invented_person", async () => {
    const called = await previewCalls().person(quietListener).read("act");
    expect(called.kind).toBe("document");
  });

  test("cin_3_6_the_preview_reads_invented_sessions", async () => {
    const called = await previewCalls().sessions("act");
    expect(called.kind).toBe("document");
  });

  test("cin_3_6_a_route_outside_the_invented_data_reaches_no_network", async () => {
    const ports = testServerPorts();
    await expect(ports.fetch("https://ceyx.example.invalid/", { method: "GET" })).rejects.toThrow(
      TypeError,
    );
  });

  test("cin_3_6_the_same_requests_give_the_same_answers", async () => {
    const first = testServerPorts();
    const second = testServerPorts();
    expect([first.random(), first.random()]).toEqual([second.random(), second.random()]);
    const [one, two] = await Promise.all(
      [first, second].map((ports) => ports.fetch("/installation", { method: "GET" })),
    );
    expect(await one?.text()).toBe(await two?.text());
  });

  test("cin_3_6_a_wait_ends_without_a_timer", async () => {
    await expect(testServerPorts().wait(60_000)).resolves.toBeUndefined();
  });
});

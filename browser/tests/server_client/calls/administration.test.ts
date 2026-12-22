// The calls of Administration that read `ceyx.admin_person`, `ceyx.admin_personal_folder`,
// `ceyx.health` and `ceyx.activity_verification` (CON-67.1, CON-67.3 to CON-67.6), each answer
// read strictly as its contract.
import { describe, expect, test } from "vitest";

import type { Ports } from "../../../src/server_client";
import { ServerCalls } from "../../../src/server_client/calls/index";
import { testServerPorts } from "../../../src/server_client/test_server/index";

/** The method and address of each request sent through `answer`, kept in `sent`. */
function recorded(sent: string[], answer: Ports = testServerPorts()): Ports {
  return {
    ...answer,
    fetch: (url, init) => {
      sent.push(`${init.method ?? "GET"} ${url}`);
      return answer.fetch(url, init);
    },
  };
}

/** Ports whose every answer is `body` with status 200. */
function answering(body: unknown): Ports {
  return {
    ...testServerPorts(),
    fetch: () =>
      Promise.resolve(
        new Response(JSON.stringify(body), {
          status: 200,
          headers: { "Content-Type": "application/json" },
        }),
      ),
  };
}

describe("the reads of Administration (CON-67.1)", () => {
  test("con_67_3_con_67_4_the_people_and_the_personal_folders_are_pages_of_their_contracts", async () => {
    const sent: string[] = [];
    const administration = new ServerCalls(recorded(sent)).administration();
    const people = await administration.people("last_sign_in", undefined, "auto");
    expect(
      people.kind === "document" ? people.value.items.map((p) => p.last_sign_in) : people,
    ).toEqual(["2026-12-01"]);
    const folders = await administration.personalFolders("cursor", "auto");
    expect(
      folders.kind === "document" ? folders.value.items.map((f) => f.unused) : folders,
    ).toEqual([true]);
    expect(sent).toEqual([
      "GET /api/v1/admin/people?order=last_sign_in",
      "GET /api/v1/admin/personal_folders?after=cursor",
    ]);
  });

  test("con_67_5_con_67_6_health_and_the_verification_with_its_range_as_parameters", async () => {
    const sent: string[] = [];
    const administration = new ServerCalls(recorded(sent)).administration();
    const health = await administration.health("auto");
    expect(health.kind === "document" ? health.value.servers.map((s) => s.name) : health).toEqual([
      "preview-server",
    ]);
    const verified = await administration.verify("2026-12-01", "2026-12-07", "act");
    expect(verified.kind === "document" ? verified.value.outcome : verified).toBe("whole");
    expect(sent).toEqual([
      "GET /api/v1/admin/health",
      "POST /api/v1/admin/activity/verify?from=2026-12-01&to=2026-12-07",
    ]);
  });

  test("con_67_5_an_answer_that_is_not_its_contract_is_unreadable", async () => {
    const administration = new ServerCalls(answering({ contract: "ceyx.health" })).administration();
    expect(await administration.health("auto")).toEqual({ kind: "unreadable", status: 200 });
    const people = new ServerCalls(answering({ contract: "ceyx.page" })).administration();
    expect((await people.people("name", undefined, "auto")).kind).toBe("unreadable");
  });
});

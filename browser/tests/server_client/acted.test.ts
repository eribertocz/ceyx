// The outcome of each act that writes, told to whoever shows whether the server saves (REL-6.4):
// never a read, an act only tried or a verification, which a read-only server answers well.
import { expect, test } from "vitest";

import type { Outcome, Ports } from "../../src/server_client";
import { PersonName, ServerCalls } from "../../src/server_client/calls/index";
import { Library, errorAnswer, folder } from "../administration/library";
import { SESSIONS } from "../../src/server_client/test_server/data";

/** The calls over an invented library, whose outcomes told are kept, answered first by `before`. */
function calls(before: (url: string) => Response | undefined = () => undefined) {
  const told: Outcome[] = [];
  const library = new Library([folder("f_sales", "Sales", ["view", "folders"])]);
  const ports = library.ports();
  const heard: Ports = {
    ...ports,
    fetch: (url, init) => {
      const answer = before(url);
      return answer === undefined ? ports.fetch(url, init) : Promise.resolve(answer);
    },
    acted: (outcome) => told.push(outcome),
  };
  return { calls: new ServerCalls(heard), told };
}

test("rel_6_4_each_act_that_writes_is_told_and_no_read_try_or_verification", async () => {
  const { calls: server, told } = calls();
  const listed = await server.library().folders({}, "auto");
  const item = listed.kind === "document" ? listed.value.items[0] : undefined;
  if (item === undefined) {
    throw new Error("no folder");
  }
  const act = { request: "rename_folder", name: "Trade" } as const;
  await server.libraryActs().tryOnFolder(item, { request: "set_grants", grants: [] }, "act");
  await server.administration().verify("2026-12-01", "2026-12-02", "act");
  expect(told).toEqual([]);
  await server.libraryActs().onFolder(item, act, "act");
  expect(told.map((outcome) => outcome.kind)).toEqual(["answer"]);
});

test("rel_6_4_the_end_of_a_session_a_person_forgotten_and_a_sign_out_are_told_refused_too", async () => {
  const refused = () => errorAnswer("CYX_STO_READ_ONLY", "unavailable", 503, 60);
  const { calls: server, told } = calls(refused);
  const [session] = SESSIONS.sessions as unknown as Parameters<ServerCalls["endSession"]>[0][];
  await server.endSession(session as Parameters<ServerCalls["endSession"]>[0], "act");
  const person = PersonName.parse("a1".repeat(32));
  if (person !== undefined) {
    await server.administration().forget(person, "act");
  }
  await server.signOut();
  expect(told.map((outcome) => outcome.kind === "error" && outcome.error.error.code)).toEqual(
    Array.from({ length: 3 }, () => "CYX_STO_READ_ONLY"),
  );
});

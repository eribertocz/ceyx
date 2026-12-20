// The test implementation answers each call of 0.3.0 from its invented data (CIN-3.6), each answer
// read by the call of its route, which accepts only what its schema accepts.
import { describe, expect, test } from "vitest";

import { parseIdentifier, type Identifier } from "../../../src/contracts";
import { PersonName, ServerCalls } from "../../../src/server_client/calls/index";
import { testServerPorts } from "../../../src/server_client/test_server/index";

/** The identifier `text`, which the test expects to be one. */
function id(text: string): Identifier {
  const parsed = parseIdentifier(text);
  if (parsed === undefined) {
    throw new Error(`${text} is not an identifier`);
  }
  return parsed;
}

/** The calls of the preview. */
function previewCalls(): ServerCalls {
  return new ServerCalls(testServerPorts());
}

describe("the test implementation answers the calls of 0.3.0", () => {
  test("cin_3_6_the_preview_lists_invented_folders_and_entries_and_reads_each", async () => {
    const library = previewCalls().library();
    const folders = await library.folders({}, "act");
    const entries = await library.entries({}, "act");
    expect(folders.kind === "document" ? folders.value.items.length : folders).toBe(3);
    expect(entries.kind === "document" ? entries.value.items.length : entries).toBe(2);
    expect((await library.folder(id("f_preview_own"), "act")).kind).toBe("document");
    expect((await library.entry(id("d_preview_cash"), "act")).kind).toBe("document");
    const trash = await library.entries({ trash: true }, "act");
    expect(trash.kind === "document" ? trash.value.items : trash).toEqual([]);
  });

  test("cin_3_6_the_preview_searches_and_reads_the_activity_log", async () => {
    const calls = previewCalls();
    const found = await calls.library().search({ text: "CASH" }, "act");
    expect(found.kind === "document" ? found.value.items.map((e) => e.name) : found).toEqual([
      "Cash position",
    ]);
    const records = await calls.activity({}, "act");
    expect(records.kind === "document" ? records.value.items.length : records).toBe(1);
  });

  test("cin_3_6_the_preview_answers_the_acts_import_and_administration", async () => {
    const calls = previewCalls();
    const acts = calls.libraryActs();
    const entry = { id: id("d_preview_cash"), identity: `sha256:${"b2".repeat(32)}` };
    const folder = { id: id("f_preview_finance"), identity: `sha256:${"a3".repeat(32)}` };
    expect((await acts.createFolder("New", undefined, "act")).kind).toBe("document");
    expect((await acts.onEntry(entry, { request: "endorse" }, "act")).kind).toBe("document");
    expect((await acts.onFolder(folder, { request: "rename_folder", name: "F" }, "act")).kind).toBe(
      "document",
    );
    const tried = await acts.tryOnFolder(folder, { request: "move_folder" }, "act");
    expect(tried.kind).toBe("document");
    expect((await acts.importFile(new Uint8Array([1]), undefined, "act")).kind).toBe("document");
    const person = PersonName.parse("1a".repeat(32));
    if (person !== undefined) {
      const administration = calls.administration();
      expect((await administration.sessions(person, "act")).kind).toBe("document");
      expect((await administration.forget(person, "act")).kind).toBe("document");
      expect((await administration.endSession(person, "6b".repeat(32), "act")).kind).toBe(
        "document",
      );
      expect((await administration.download("2026-12-01", "2026-12-01", "act")).kind).toBe(
        "document",
      );
    }
  });

  test("cin_3_6_an_item_the_data_does_not_hold_is_not_found", async () => {
    const called = await previewCalls().library().folder(id("f_nowhere"), "act");
    expect(called.kind === "error" ? called.error.error.code : called).toBe("CYX_LIB_NOT_FOUND");
  });
});

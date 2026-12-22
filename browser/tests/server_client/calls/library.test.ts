// The calls of 0.3.0 of the server client: the reads of the library (CON-64, CON-65), its acts
// and their bodies (CON-62, CON-63), import (EXP-7.8), the activity log (CON-15.15), the calls of
// Administration whose answers have their contracts (CON-67.1), and the version of the server that
// answers (ADM-11.2). Each answer is read strictly as its contract, and each error with the texts
// of its code (CON-13.6).
import { describe, expect, test } from "vitest";

import { parseIdentifier, type Identifier } from "../../../src/contracts";
import { type Ports, versionHeardPorts } from "../../../src/server_client";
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

/** One request sent: its method, address, headers and body as text. */
interface Sent {
  readonly method: string;
  readonly url: string;
  readonly headers: Headers;
  readonly body: string;
}

/** The ports of `answer` (the test server's by default), keeping each request in `sent`. */
function recorded(sent: Sent[], answer: Ports = testServerPorts()): Ports {
  return {
    ...answer,
    fetch: (url, init) => {
      const body = init.body instanceof Uint8Array ? new TextDecoder().decode(init.body) : "";
      sent.push({ method: init.method ?? "GET", url, headers: new Headers(init.headers), body });
      return answer.fetch(url, init);
    },
  };
}

/** An answer of `status` with the JSON `body`. */
function answer(body: unknown, status: number, headers: Record<string, string> = {}): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "Content-Type": "application/json", ...headers },
  });
}

/** The ports whose server answers each request with the next of `answers`. */
function scripted(answers: Response[]): Ports {
  return {
    fetch: () => {
      const next = answers.shift();
      return next === undefined ? Promise.reject(new TypeError("none")) : Promise.resolve(next);
    },
    now: () => 0,
    random: () => 0,
    wait: () => Promise.resolve(),
  };
}

/** The error `code` of class `kind`, waiting `seconds` when given. */
function error(code: string, kind: string, message: string, seconds?: number) {
  return {
    contract: "ceyx.error",
    contract_version: "1.0.0",
    code,
    class: kind,
    source: "ceyx",
    message,
    request_id: "0194c3d2-1a2b-7c3d-8e4f-5a6b7c8d9e10",
    ...(seconds === undefined ? {} : { retry_after_seconds: seconds }),
  };
}

/** The item `id` as an act names it. */
const ACTED = { id: id("d_preview_budget"), identity: `sha256:${"b1".repeat(32)}` };

describe("the reads of the library (CON-64, CON-65)", () => {
  test("con_64_4_con_64_5_a_page_of_folders_and_of_entries_read_as_their_contracts", async () => {
    const sent: Sent[] = [];
    const library = new ServerCalls(recorded(sent)).library();
    const folders = await library.folders({ parent: id("f_preview_company") }, "act");
    const entries = await library.entries(
      { folder: id("f_preview_finance"), order: "changed", trash: false, limit: 2 },
      "act",
    );
    expect(folders.kind === "document" ? folders.value.items.map((f) => f.name) : folders).toEqual([
      "Finance",
    ]);
    expect(
      entries.kind === "document" ? entries.value.items.map((e) => e.id.text) : entries,
    ).toEqual(["d_preview_budget", "d_preview_cash"]);
    expect(sent.map((request) => `${request.method} ${request.url}`)).toEqual([
      "GET /api/v1/folders?parent=f_preview_company",
      "GET /api/v1/entries?folder=f_preview_finance&order=changed&limit=2",
    ]);
    expect(sent[0]?.headers.get("Ceyx-Request")).toBe("act");
  });

  test("con_64_3_a_boolean_parameter_is_true_or_left_out", async () => {
    const sent: Sent[] = [];
    await new ServerCalls(recorded(sent)).library().folders({ trash: true, after: "c 1" }, "auto");
    expect(sent[0]?.url).toBe("/api/v1/folders?trash=true&after=c%201");
  });

  test("con_31_1_con_64_6_a_page_with_fewer_items_than_its_limit_goes_on_after_its_cursor", async () => {
    const after = "c".repeat(2_048);
    const folder = {
      contract: "ceyx.folder",
      contract_version: "1.0.0",
      id: "f_preview_company",
      name: "Company",
      kind: "shared",
      may: ["view"],
      identity: `sha256:${"a2".repeat(32)}`,
    };
    const page = { contract: "ceyx.page", contract_version: "1.0.0" };
    const sent: Sent[] = [];
    const answers = scripted([
      answer({ ...page, items: [folder], after }, 200),
      answer({ ...page, items: [] }, 200),
    ]);
    const library = new ServerCalls(recorded(sent, answers)).library();
    const first = await library.folders({ limit: 200 }, "act");
    const next = first.kind === "document" ? first.value.after : undefined;
    expect(first.kind === "document" ? first.value.items.length : first).toBe(1);
    expect(next).toBe(after);
    const last = await library.folders({ limit: 200, after }, "act");
    expect(last).toEqual({ kind: "document", value: { items: [] } });
    expect(sent[1]?.url).toBe(`/api/v1/folders?after=${after}&limit=200`);
  });

  test("con_64_1_a_page_whose_item_is_not_of_its_contract_is_unreadable", async () => {
    const page = {
      contract: "ceyx.page",
      contract_version: "1.0.0",
      items: [{ contract: "ceyx.entry", contract_version: "1.0.0", id: "d_x" }],
    };
    const called = await new ServerCalls(scripted([answer(page, 200)]))
      .library()
      .entries({}, "act");
    expect(called).toEqual({ kind: "unreadable", status: 200 });
  });

  test("con_65_1_search_sends_its_body_and_reads_a_page_of_entries", async () => {
    const sent: Sent[] = [];
    const called = await new ServerCalls(recorded(sent))
      .library()
      .search({ text: "budget", kind: "dashboard" }, "act");
    expect(called.kind === "document" ? called.value.items.map((e) => e.name) : called).toEqual([
      "Budget review",
    ]);
    expect(sent[0]?.method).toBe("POST");
    expect(sent[0]?.url).toBe("/api/v1/search");
    expect(JSON.parse(sent[0]?.body ?? "")).toEqual({
      contract: "ceyx.library_request",
      contract_version: "1.0.0",
      kind: "dashboard",
      request: "search",
      text: "budget",
    });
  });

  test("con_13_6_a_read_of_an_item_not_found_has_the_texts_of_its_code", async () => {
    const called = await new ServerCalls(testServerPorts()).library().entry(id("d_missing"), "act");
    expect(called.kind === "error" ? [called.status, called.error.texts] : called).toEqual([
      404,
      { title: "error.lib_not_found.title", action: "error.lib_not_found.action" },
    ]);
  });

  test("con_13_11_a_search_refused_over_the_limit_is_tried_again_once_after_the_wait", async () => {
    const waits: number[] = [];
    const ports = scripted([
      answer(
        error(
          "CYX_ADM_TOO_MANY_REQUESTS",
          "too_many_requests",
          "Too many requests. Wait a moment.",
          3,
        ),
        429,
      ),
      answer({ contract: "ceyx.page", contract_version: "1.0.0", items: [] }, 200),
    ]);
    const called = await new ServerCalls({
      ...ports,
      wait: (milliseconds) => {
        waits.push(milliseconds);
        return Promise.resolve();
      },
    })
      .library()
      .search({ text: "budget" }, "act");
    expect(waits).toEqual([3000]);
    expect(called).toEqual({ kind: "document", value: { items: [] } });
  });
});

describe("the acts of the library (CON-62, CON-63)", () => {
  test("con_62_2_an_act_on_an_entry_names_its_identity_and_answers_the_entry", async () => {
    const sent: Sent[] = [];
    const acts = new ServerCalls(recorded(sent)).libraryActs();
    const renamed = await acts.onEntry(
      ACTED,
      { request: "rename", name: "Budget", description: "Monthly." },
      "act",
    );
    expect(renamed.kind === "document" ? renamed.value.id.text : renamed).toBe("d_preview_budget");
    expect(sent[0]?.url).toBe("/api/v1/entries/d_preview_budget/acts");
    expect(JSON.parse(sent[0]?.body ?? "")).toEqual({
      contract: "ceyx.library_request",
      contract_version: "1.0.0",
      description: "Monthly.",
      name: "Budget",
      on: ACTED.identity,
      request: "rename",
    });
  });

  test("con_62_3_a_move_tried_sends_try_and_reads_the_access_preview", async () => {
    const sent: Sent[] = [];
    const acts = new ServerCalls(recorded(sent)).libraryActs();
    const tried = await acts.tryOnEntry(
      ACTED,
      { request: "move", folder: id("f_preview_own") },
      "act",
    );
    expect(tried.kind === "document" ? tried.value.contract : tried).toBe("ceyx.access_preview");
    expect(JSON.parse(sent[0]?.body ?? "")).toMatchObject({
      request: "move",
      folder: "f_preview_own",
      try: true,
    });
    await acts.onEntry(ACTED, { request: "move", folder: id("f_preview_own") }, "act");
    expect(JSON.parse(sent[1]?.body ?? "")).not.toHaveProperty("try");
  });

  test("con_63_4_a_preview_of_the_1_000_longest_groups_is_read", async () => {
    const widest = "\u{1f600}".repeat(252);
    const changes = Array.from({ length: 1_000 }, (_, index) => ({
      group: `${widest}${String(index).padStart(4, "0")}`,
      folder: `f_${String(index).padStart(32, "0")}`,
      before: "manage",
      after: "manage",
    }));
    const preview = {
      contract: "ceyx.access_preview",
      contract_version: "1.0.0",
      act: "set_grants",
      changes,
    };
    expect(new TextEncoder().encode(JSON.stringify(preview)).length).toBeGreaterThan(1_048_576);
    const tried = await new ServerCalls(scripted([answer(preview, 200)]))
      .libraryActs()
      .tryOnFolder(ACTED, { request: "set_grants", grants: [] }, "act");
    expect(tried.kind === "document" ? tried.value.changes.length : tried).toBe(1_000);
  });

  test("con_62_2_the_acts_on_a_folder_and_their_bodies", async () => {
    const sent: Sent[] = [];
    const acts = new ServerCalls(recorded(sent)).libraryActs();
    const folder = { id: id("f_preview_finance"), identity: `sha256:${"a3".repeat(32)}` };
    const created = await acts.createFolder("Budgets", id("f_preview_company"), "act");
    expect(created.kind).toBe("document");
    await acts.tryOnFolder(
      folder,
      { request: "set_grants", grants: [{ group: "finance", level: "view" }] },
      "act",
    );
    await acts.onFolder(folder, { request: "move_folder" }, "act");
    await acts.onFolder(folder, { request: "delete_folder" }, "act");
    expect(sent.map((request) => `${request.method} ${request.url}`)).toEqual([
      "POST /api/v1/folders",
      "POST /api/v1/folders/f_preview_finance/acts",
      "POST /api/v1/folders/f_preview_finance/acts",
      "POST /api/v1/folders/f_preview_finance/acts",
    ]);
    expect(sent.map((request) => JSON.parse(request.body))).toEqual([
      {
        contract: "ceyx.library_request",
        contract_version: "1.0.0",
        name: "Budgets",
        parent: "f_preview_company",
        request: "create_folder",
      },
      {
        contract: "ceyx.library_request",
        contract_version: "1.0.0",
        grants: [{ group: "finance", level: "view" }],
        on: folder.identity,
        request: "set_grants",
        try: true,
      },
      {
        contract: "ceyx.library_request",
        contract_version: "1.0.0",
        on: folder.identity,
        request: "move_folder",
      },
      {
        contract: "ceyx.library_request",
        contract_version: "1.0.0",
        on: folder.identity,
        request: "delete_folder",
      },
    ]);
  });

  test("con_62_4_an_answer_of_another_status_is_unreadable", async () => {
    const folder = {
      contract: "ceyx.folder",
      contract_version: "1.0.0",
      id: "f_x",
      name: "X",
      kind: "shared",
      may: ["view"],
      identity: `sha256:${"c1".repeat(32)}`,
    };
    const called = await new ServerCalls(scripted([answer(folder, 200)]))
      .libraryActs()
      .createFolder("X", undefined, "act");
    expect(called).toEqual({ kind: "unreadable", status: 200 });
  });

  test("prf_5_2_a_write_refused_over_the_limit_is_never_sent_again_by_itself", async () => {
    const sent: Sent[] = [];
    const refused = scripted([
      answer(
        error(
          "CYX_ADM_TOO_MANY_REQUESTS",
          "too_many_requests",
          "Too many requests. Wait a moment.",
          3,
        ),
        429,
      ),
    ]);
    const called = await new ServerCalls(recorded(sent, refused))
      .libraryActs()
      .onEntry(ACTED, { request: "rename", name: "Budget" }, "act");
    expect(called.kind === "error" ? called.error.error.code : called).toBe(
      "CYX_ADM_TOO_MANY_REQUESTS",
    );
    expect(sent.length).toBe(1);
  });

  test("exp_7_8_import_sends_the_file_as_application_zip_with_way_and_folder", async () => {
    const sent: Sent[] = [];
    const file = new Uint8Array([0x50, 0x4b, 0x03, 0x04]);
    const called = await new ServerCalls(recorded(sent))
      .libraryActs()
      .importFile(file, id("f_preview_finance"), "act");
    expect(called.kind === "document" ? called.value.name : called).toBe("Imported dashboard");
    expect(sent[0]?.url).toBe("/api/v1/entries?way=import&folder=f_preview_finance");
    expect(sent[0]?.headers.get("Content-Type")).toBe("application/zip");
  });
});

describe("the activity log and Administration (CON-15.15, CON-67.1)", () => {
  test("con_15_15_the_log_is_read_with_its_parameters", async () => {
    const sent: Sent[] = [];
    const called = await new ServerCalls(recorded(sent)).activity(
      {
        person: { issuer: "https://login.example.invalid", subject: "p 1" },
        object: { kind: "folder", id: id("f_sales") },
        act: "rename",
        outcome: "done",
        from: "2026-12-01T00:00:00Z",
      },
      "act",
    );
    expect(called.kind === "document" ? called.value.items.map((r) => r.act) : called).toEqual([
      "sign_in",
    ]);
    expect(sent[0]?.url).toBe(
      "/api/v1/activity?person=https%3A%2F%2Flogin.example.invalid%20p%201&object=folder%3Af_sales&act=rename&outcome=done&from=2026-12-01T00%3A00%3A00Z",
    );
  });

  test("con_67_1_the_sessions_of_a_person_ending_one_forgetting_the_person_and_the_download", async () => {
    const sent: Sent[] = [];
    const person = PersonName.parse("0f".repeat(32));
    expect(PersonName.parse("0F".repeat(32))).toBeUndefined();
    if (person === undefined) {
      return;
    }
    const administration = new ServerCalls(recorded(sent)).administration();
    const sessions = await administration.sessions(person, "act");
    expect(sessions.kind === "document" ? sessions.value.sessions[0]?.current : sessions).toBe(
      false,
    );
    expect(await administration.endSession(person, "6b".repeat(32), "act")).toEqual({
      kind: "document",
      value: "done",
    });
    expect(await administration.forget(person, "act")).toEqual({ kind: "document", value: "done" });
    const file = await administration.download("2026-12-01", "2026-12-07", "act");
    expect(file.kind === "document" ? (await file.value.text()).split("\n").length : file).toBe(2);
    expect(sent.map((request) => `${request.method} ${request.url}`)).toEqual([
      `GET /api/v1/admin/people/${"0f".repeat(32)}/sessions`,
      `DELETE /api/v1/admin/people/${"0f".repeat(32)}/sessions/${"6b".repeat(32)}`,
      `POST /api/v1/admin/people/${"0f".repeat(32)}/forget`,
      "GET /api/v1/admin/activity/download?from=2026-12-01&to=2026-12-07",
    ]);
  });

  test("con_67_7_a_download_of_another_type_is_unreadable", async () => {
    const person = scripted([answer({}, 200)]);
    const called = await new ServerCalls(person)
      .administration()
      .download("2026-12-01", "2026-12-02", "act");
    expect(called).toEqual({ kind: "unreadable", status: 200 });
  });
});

describe("the version of the server that answers (ADM-11.2)", () => {
  test("adm_11_2_every_answer_tells_its_ceyx_version_also_when_it_fails", async () => {
    const heard: string[] = [];
    const ports = versionHeardPorts(
      scripted([
        answer({ contract: "ceyx.page", contract_version: "1.0.0", items: [] }, 200, {
          "Ceyx-Version": "0.3.0",
        }),
        answer(error("CYX_LIB_NOT_FOUND", "not_found", "Not found."), 404, {
          "Ceyx-Version": "0.3.1",
        }),
        answer({}, 200, { "Ceyx-Version": "0.3" }),
        answer({}, 200),
      ]),
      (version) => heard.push(version),
    );
    const library = new ServerCalls(ports).library();
    await library.folders({}, "act");
    await library.folder(id("f_x"), "act");
    await library.folder(id("f_x"), "act");
    await library.folder(id("f_x"), "act");
    expect(heard).toEqual(["0.3.0", "0.3.1"]);
  });
});

import { describe, expect, test } from "vitest";

import {
  ERROR_BODY_BYTES,
  ERROR_DEPTH,
  ERROR_FINDINGS,
  readBounded,
  readErrorBody,
} from "../../src/server_client/index";
import { LANGUAGES, catalogOf, formatText } from "../../src/texts/index";
import { codeTexts } from "../texts/specification";
import { bytesOf, errorMembers, problemBody } from "./fakes";

/** The error of a `CYX_HTTP_ROUTE_NOT_FOUND` answer, with `members` added. */
function notFound(members: Record<string, unknown> = {}): Record<string, unknown> {
  return errorMembers({
    code: "CYX_HTTP_ROUTE_NOT_FOUND",
    class: "not_found",
    message: "Not found.",
    retry_after_seconds: undefined,
    ...members,
  });
}

/** The body of `members` as an answer of status 404, padded with spaces to `length` bytes. */
function padded(members: Record<string, unknown>, length: number): Uint8Array {
  const body = problemBody(members, 404);
  return bytesOf(body + " ".repeat(length - bytesOf(body).length));
}

/** A finding of `members`, itself a `ceyx.error`. */
function finding(members: Record<string, unknown> = {}): Record<string, unknown> {
  return {
    contract: "ceyx.error",
    contract_version: "1.0.0",
    code: "CYX_CON_VALUE_INVALID",
    class: "invalid_document",
    source: "ceyx",
    message: "A value is not valid here.",
    request_id: "0190f4c1-7d2a-7f3b-9c8e-1a2b3c4d5e6f",
    ...members,
  };
}

/** An upstream error of Accipiter with one diagnostic. */
const UPSTREAM = {
  code: "ACC_QRY_INVALID",
  class: "invalid_query",
  request_id: "r-1",
  diagnostics: [{ code: "D1", message: "invented diagnostic" }],
};

describe("the text of a code", () => {
  test("con_13_6_an_error_answer_gives_the_two_keys_of_its_code", () => {
    const reading = readErrorBody(bytesOf(problemBody(notFound(), 404)));
    expect(reading.kind).toBe("error");
    if (reading.kind !== "error") {
      return;
    }
    expect(reading.error.code).toBe("CYX_HTTP_ROUTE_NOT_FOUND");
    expect(reading.texts).toEqual({
      title: "error.http_route_not_found.title",
      action: "error.http_route_not_found.action",
    });
  });

  test("con_13_6_every_code_of_the_registry_has_a_text_and_an_action_in_each_language", async () => {
    const codes = await codeTexts();
    expect(codes.length).toBeGreaterThan(0);
    for (const row of codes) {
      const brings = row.code === "CYX_NOT_YET_AVAILABLE" ? { available_in: "0.3.0" } : {};
      const members = notFound({ code: row.code, message: row.message, ...brings });
      const body = problemBody(members, 404);
      const reading = readErrorBody(bytesOf(body));
      const texts = reading.kind === "error" ? reading.texts : undefined;
      expect([row.code, texts === undefined]).toEqual([row.code, false]);
      for (const language of LANGUAGES) {
        for (const key of texts === undefined ? [] : [texts.title, texts.action]) {
          const shown = formatText(catalogOf(language), key, {
            seconds: { count: 2, shown: "2" },
          });
          expect([row.code, language, shown.ok && shown.text.length > 0]).toEqual([
            row.code,
            language,
            true,
          ]);
        }
      }
    }
  });

  test("con_13_6_the_english_message_is_kept_for_programs_and_logs_not_shown", () => {
    const reading = readErrorBody(bytesOf(problemBody(notFound(), 404)));
    expect(reading.kind === "error" && reading.error.message).toBe("Not found.");
  });

  test("con_13_6_a_code_without_texts_reads_with_no_keys", () => {
    const body = problemBody(notFound({ code: "CYX_CHECK_BUTTON_TEXT" }), 404);
    const reading = readErrorBody(bytesOf(body));
    expect(reading.kind === "error" && reading.texts).toBeUndefined();
  });
});

describe("the limits of ceyx.error", () => {
  test("con_13_12_the_limits_are_64_kib_100_findings_and_depth_4", () => {
    expect([ERROR_BODY_BYTES, ERROR_FINDINGS, ERROR_DEPTH]).toEqual([65_536, 100, 4]);
  });

  test("con_13_12_a_body_of_64_kib_is_read_and_one_byte_more_is_not", () => {
    expect(readErrorBody(padded(notFound(), 65_536)).kind).toBe("error");
    expect(readErrorBody(padded(notFound(), 65_537)).kind).toBe("unreadable");
  });

  test("con_13_12_100_findings_are_read_and_101_are_not", () => {
    const invalid = { code: "CYX_CON_VALUE_INVALID", class: "invalid_document" };
    const hundred = notFound({
      ...invalid,
      findings: Array.from({ length: 100 }, () => finding()),
    });
    expect(readErrorBody(bytesOf(problemBody(hundred, 400))).kind).toBe("error");
    const more = notFound({ ...invalid, findings: Array.from({ length: 101 }, () => finding()) });
    expect(readErrorBody(bytesOf(problemBody(more, 400))).kind).toBe("unreadable");
  });

  test("con_13_12_depth_4_is_read_and_depth_5_is_not", () => {
    const upstream = { source: "accipiter", upstream: UPSTREAM };
    const four = notFound({ ...upstream, class: "invalid_document" });
    expect(readErrorBody(bytesOf(problemBody(four, 400))).kind).toBe("error");
    const five = notFound({
      code: "CYX_CON_VALUE_INVALID",
      class: "invalid_document",
      findings: [finding(upstream)],
    });
    expect(readErrorBody(bytesOf(problemBody(five, 400))).kind).toBe("unreadable");
  });

  test("con_13_12_a_body_that_is_not_a_ceyx_error_is_unreadable", () => {
    expect(readErrorBody(new Uint8Array()).kind).toBe("unreadable");
    expect(readErrorBody(bytesOf("<html></html>")).kind).toBe("unreadable");
    const unknown = JSON.stringify({ ...notFound(), extra: 1 });
    expect(readErrorBody(bytesOf(unknown)).kind).toBe("unreadable");
    const wrongClass = problemBody(notFound({ class: "missing" }), 404);
    expect(readErrorBody(bytesOf(wrongClass)).kind).toBe("unreadable");
  });

  test("con_13_12_a_body_is_read_only_up_to_its_limit", async () => {
    let pulled = 0;
    const kibibyte = new Uint8Array(1024);
    const body = new ReadableStream<Uint8Array>(
      {
        pull(controller) {
          pulled += 1;
          controller.enqueue(kibibyte);
        },
      },
      { highWaterMark: 0 },
    );
    expect(await readBounded(body, ERROR_BODY_BYTES)).toBeUndefined();
    expect(pulled).toBeLessThanOrEqual(65);
    expect(await readBounded(new Response("abc").body, 3)).toEqual(bytesOf("abc"));
    expect(await readBounded(null, 3)).toEqual(new Uint8Array());
  });
});

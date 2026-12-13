import { describe, expect, test } from "vitest";

import { EventStreamParser } from "../../src/server_client/index";

describe("the format of Server-Sent Events", () => {
  test("con_33_1_a_message_has_its_id_event_and_data", () => {
    const parser = new EventStreamParser("");
    const items = parser.push('id: c1\nevent: version_published\ndata: {"a":1}\n\n');
    expect(items).toEqual([
      {
        kind: "message",
        message: { id: "c1", event: "version_published", data: '{"a":1}' },
      },
    ]);
    expect(parser.lastEventId).toBe("c1");
  });

  test("con_33_1_a_message_cut_across_chunks_and_line_endings_is_whole", () => {
    const parser = new EventStreamParser("");
    const chunks = ["﻿id: c", "2\r", "\nevent: x\rdata: one\r\nda", "ta:two\n", "\n"];
    const items = chunks.flatMap((chunk) => parser.push(chunk));
    expect(items).toEqual([
      { kind: "message", message: { id: "c2", event: "x", data: "one\ntwo" } },
    ]);
  });

  test("con_33_1_without_event_the_type_is_message_and_the_id_carries_on", () => {
    const parser = new EventStreamParser("c7");
    expect(parser.push("data: d\n\n")).toEqual([
      { kind: "message", message: { id: "c7", event: "message", data: "d" } },
    ]);
  });

  test("con_33_3_comment_lines_are_not_messages", () => {
    const parser = new EventStreamParser("");
    expect(parser.push(":\n: keep\n\n")).toEqual([]);
  });

  test("con_33_4_the_comment_closing_is_seen", () => {
    const parser = new EventStreamParser("");
    expect(parser.push("id: c1\ndata: d\n\n: closing\n")).toEqual([
      { kind: "message", message: { id: "c1", event: "message", data: "d" } },
      { kind: "closing" },
    ]);
  });

  test("con_33_1_an_id_with_a_nul_and_unknown_fields_are_ignored", () => {
    const parser = new EventStreamParser("c1");
    expect(parser.push("id: a\u0000b\nretry: 5\nother\ndata\n\n")).toEqual([
      { kind: "message", message: { id: "c1", event: "message", data: "" } },
    ]);
    expect(parser.push("id: c9\n\n")).toEqual([]);
    expect(parser.lastEventId).toBe("c9");
  });

  test("con_33_2_the_id_of_a_message_cut_before_its_end_is_not_kept", () => {
    const parser = new EventStreamParser("c1");
    expect(parser.push("id: c2\ndata: half")).toEqual([]);
    expect(parser.lastEventId).toBe("c1");
  });
});

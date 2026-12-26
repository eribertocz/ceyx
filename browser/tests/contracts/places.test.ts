import { expect, test } from "vitest";

import {
  type Finding,
  type ReadDocument,
  JsonPointer,
  checkIdentifiers,
  documentLimits,
  findingsFrom,
  parseContractVersion,
  parseIdentifier,
  positionOf,
  readDocument,
} from "../../src/contracts/index";

const root = JsonPointer.root();

/** The document `{"contract":"ceyx.error","contract_version":"1.0.0", body}`, read. */
function documentOf(body: string): ReadDocument {
  const version = parseContractVersion("1.0.0");
  const limits = documentLimits(1_048_576, 100);
  if (version === undefined || limits === undefined) {
    throw new Error("invalid test setup");
  }
  const text = `{"contract":"ceyx.error","contract_version":"1.0.0",${body}}`;
  const result = readDocument(
    new TextEncoder().encode(text),
    "ceyx.error",
    [version],
    limits,
    () => true,
  );
  if (!result.ok) {
    throw new Error("the document was refused");
  }
  return result.document;
}

/** The code and place text of each finding. */
function codesAndPlaces(findings: readonly Finding[]): [string, string][] {
  return findings.map((finding) => [finding.code, finding.place.text]);
}

test("con_1_19_a_pointer_escapes_names_as_rfc_6901", () => {
  expect(root.text).toBe("");
  expect(root.property("a/b").text).toBe("/a~1b");
  expect(root.property("m~n").text).toBe("/m~0n");
  expect(root.property("~1").text).toBe("/~01");
  expect(root.property("").text).toBe("/");
  expect(root.index(0).text).toBe("/0");
  expect(root.property("tabs").index(0).property("foo").text).toBe("/tabs/0/foo");
});

test("con_1_19_a_place_is_within_itself_and_what_holds_it_and_nothing_else", () => {
  const tab = root.property("tabs").index(1);
  const title = tab.property("title");
  for (const holder of [root, root.property("tabs"), tab, title]) {
    expect(title.isWithin(holder)).toBe(true);
  }
  const others = [
    title.property("text"),
    root.property("tabs").index(0),
    root.property("tabs").property("1"),
    root.property("pages").index(1),
    root.index(0),
  ];
  expect(others.filter((other) => title.isWithin(other))).toEqual([]);
});

test("con_1_6_identifiers_have_2_to_64_lowercase_ascii_characters_starting_with_a_letter", () => {
  const valid = ["p1", "ab", "a_b_9", `a${"b".repeat(63)}`];
  const invalid = ["", "a", "P1", "P 1", "1a", "_a", "a-b", "é1", `a${"b".repeat(64)}`, "ab\n"];
  for (const text of valid) {
    expect(parseIdentifier(text)?.text).toBe(text);
  }
  for (const text of invalid) {
    expect(parseIdentifier(text)).toBeUndefined();
  }
});

test("con_1_6_invalid_and_repeated_identifiers_are_found_in_the_order_given", () => {
  const document = documentOf('"i":["p1","P 1","p1","a","p1"]');
  const texts = ["p1", "P 1", "p1", "a", "p1"];
  const items = texts.map((text, index) => ({ place: root.property("i").index(index), text }));
  const findings = checkIdentifiers(document, items);
  expect(codesAndPlaces(findings)).toEqual([
    ["CYX_CON_ID_INVALID", "/i/1"],
    ["CYX_CON_ID_REPEATED", "/i/2"],
    ["CYX_CON_ID_INVALID", "/i/3"],
    ["CYX_CON_ID_REPEATED", "/i/4"],
  ]);
  for (const finding of findings) {
    expect(finding.accepted).toEqual([]);
    expect(finding.position.compare(positionOf(document, finding.place))).toBe(0);
  }
});

test("con_1_19_a_position_is_the_rank_in_document_order", () => {
  const document = documentOf('"a":{"x":1,"y":[2,3]},"b":true');
  const order = [
    root,
    root.property("contract"),
    root.property("contract_version"),
    root.property("a"),
    root.property("a").property("x"),
    root.property("a").property("y"),
    root.property("a").property("y").index(0),
    root.property("a").property("y").index(1),
    root.property("b"),
  ].map((place) => positionOf(document, place));
  for (let index = 1; index < order.length; index += 1) {
    const before = order[index - 1];
    const after = order[index];
    if (before === undefined || after === undefined) {
      throw new Error("missing position");
    }
    expect(before.compare(after)).toBeLessThan(0);
    expect(after.compare(before)).toBeGreaterThan(0);
  }
});

test("con_1_19_an_absent_place_comes_after_the_last_value_of_its_nearest_ancestor", () => {
  const document = documentOf('"a":{"x":1,"y":[2,3]},"b":true');
  const absent = positionOf(document, root.property("a").property("z").property("deep"));
  const lastInside = positionOf(document, root.property("a").property("y").index(1));
  const next = positionOf(document, root.property("b"));
  expect(absent.compare(lastInside)).toBeGreaterThan(0);
  expect(absent.compare(next)).toBeLessThan(0);
  const pastTheEnd = positionOf(document, root.property("a").property("y").index(5));
  expect(pastTheEnd.compare(lastInside)).toBeGreaterThan(0);
  expect(pastTheEnd.compare(next)).toBeLessThan(0);
  expect(pastTheEnd.compare(absent)).toBe(0);
  const atTheEnd = positionOf(document, root.property("missing"));
  expect(atTheEnd.compare(next)).toBeGreaterThan(0);
});

test("con_1_19_a_pointer_step_is_read_as_rfc_6901_reads_it", () => {
  const document = documentOf('"m":{"0":true},"l":[false]');
  const byIndex = positionOf(document, root.property("m").index(0));
  const byName = positionOf(document, root.property("m").property("0"));
  expect(byIndex.compare(byName)).toBe(0);
  const listByName = positionOf(document, root.property("l").property("0"));
  const listByIndex = positionOf(document, root.property("l").index(0));
  expect(listByName.compare(listByIndex)).toBe(0);
  const leadingZero = positionOf(document, root.property("l").property("00"));
  expect(leadingZero.compare(listByIndex)).toBeGreaterThan(0);
});

test("con_1_19_findings_are_sorted_without_repeats_and_capped", () => {
  const document = documentOf('"a":1,"b":2');
  const at = (name: string, code: Finding["code"]): Finding => {
    const place = root.property(name);
    return { code, place, position: positionOf(document, place), accepted: [] };
  };
  const findings = findingsFrom([
    at("b", "CYX_CON_VALUE_INVALID"),
    at("a", "CYX_CON_VALUE_INVALID"),
    at("a", "CYX_CON_ID_INVALID"),
    at("b", "CYX_CON_VALUE_INVALID"),
  ]);
  expect(codesAndPlaces(findings.items)).toEqual([
    ["CYX_CON_ID_INVALID", "/a"],
    ["CYX_CON_VALUE_INVALID", "/a"],
    ["CYX_CON_VALUE_INVALID", "/b"],
  ]);
  expect(findings.omitted).toBe(0);
  const absent = (name: string): Finding => {
    const place = root.property(name);
    return {
      code: "CYX_CON_ID_INVALID",
      place,
      position: positionOf(document, place),
      accepted: [],
    };
  };
  const sameposition = findingsFrom([absent("zb"), absent("za")]);
  expect(codesAndPlaces(sameposition.items)).toEqual([
    ["CYX_CON_ID_INVALID", "/za"],
    ["CYX_CON_ID_INVALID", "/zb"],
  ]);
});

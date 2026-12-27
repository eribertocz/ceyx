import { assert, describe, expect, test } from "vitest";

import {
  type ContractName,
  type ContractVersion,
  type DocumentLimits,
  type Findings,
  type ReadResult,
  documentLimits,
  parseContractVersion,
  readDocument,
  readInside,
} from "../../src/contracts/index";

const encoder = new TextEncoder();

/** The UTF-8 bytes of `text`. */
function bytesOf(text: string): Uint8Array {
  return encoder.encode(text);
}

/** A document of `ceyx.error` 1.0.0 whose other properties are `body`. */
function withEnvelope(body: string): string {
  const rest = body === "" ? "" : `,${body}`;
  return `{"contract":"ceyx.error","contract_version":"1.0.0"${rest}}`;
}

/** The version `text`, which the test knows to be valid. */
function version(text: string): ContractVersion {
  const parsed = parseContractVersion(text);
  if (parsed === undefined) {
    throw new Error(`not a version: ${text}`);
  }
  return parsed;
}

/** The limits of `bytes` and `depth`, which the test knows to be valid. */
function limits(bytes: number, depth: number): DocumentLimits {
  const built = documentLimits(bytes, depth);
  if (built === undefined) {
    throw new Error("invalid limits");
  }
  return built;
}

/** The options of a reading; each defaults to the one of the issue's table. */
interface Options {
  readonly expected?: ContractName;
  readonly supported?: readonly string[];
  readonly bytes?: number;
  readonly depth?: number;
  readonly isNfc?: (text: string) => boolean;
}

/** Reads `document` with `options`. */
function read(document: string | Uint8Array, options: Options = {}): ReadResult {
  const bytes = typeof document === "string" ? bytesOf(document) : document;
  return readDocument(
    bytes,
    options.expected ?? "ceyx.error",
    (options.supported ?? ["1.0.0"]).map(version),
    limits(options.bytes ?? 1_048_576, options.depth ?? 100),
    options.isNfc ?? (() => true),
  );
}

/** The findings of a reading that must be refused. */
function rejected(result: ReadResult): Findings {
  if (result.ok) {
    throw new Error("the document was accepted");
  }
  return result.findings;
}

/** The code and place text of each finding. */
function codesAndPlaces(findings: Findings): [string, string][] {
  return findings.items.map((finding) => [finding.code, finding.place.text]);
}

describe("size and parsing", () => {
  test("con_1_13_a_document_over_the_size_limit_is_refused_before_it_is_read", () => {
    const bytes = bytesOf('{"a":true} ');
    expect(bytes.length).toBe(11);
    const findings = rejected(read(bytes, { bytes: 10 }));
    expect(findings.items).toHaveLength(1);
    const [finding] = findings.items;
    expect(finding?.code).toBe("CYX_CON_LIMIT");
    expect(finding?.place.text).toBe("");
    expect(finding?.accepted).toEqual([{ kind: "integer", value: 10 }]);
    expect(finding?.limit).toEqual({ name: "document_bytes", value: 10 });
    const atTheLimit = rejected(read(bytes, { bytes: 11 }));
    expect(atTheLimit.items.every((each) => each.code !== "CYX_CON_LIMIT")).toBe(true);
  });

  test("con_1_13_size_is_checked_before_json", () => {
    const bytes = bytesOf("this is not json !!!");
    expect(bytes.length).toBe(20);
    expect(codesAndPlaces(rejected(read(bytes, { bytes: 10 })))).toEqual([["CYX_CON_LIMIT", ""]]);
  });

  test("con_1_13_the_limits_refuse_values_outside_their_range", () => {
    expect(documentLimits(0, 100)).toBeUndefined();
    expect(documentLimits(1.5, 100)).toBeUndefined();
    expect(documentLimits(2 ** 53, 100)).toBeUndefined();
    expect(documentLimits(1, 100)).toBeDefined();
    expect(documentLimits(1, 0)).toBeUndefined();
    expect(documentLimits(1, 101)).toBeUndefined();
    expect(documentLimits(1, 2.5)).toBeUndefined();
    expect(documentLimits(1, 1)).toBeDefined();
  });

  test("con_1_2_a_body_that_is_not_json_gives_one_finding", () => {
    const bodies: (string | Uint8Array)[] = [
      withEnvelope('"a":1,"a":2'),
      withEnvelope('"a":1,"\\u0061":2'),
      `${withEnvelope('"a":1')} x`,
      new Uint8Array([0xff]),
      new Uint8Array([]),
      new Uint8Array([0xef, 0xbb, 0xbf, 0x7b, 0x7d]),
      withEnvelope('"a":"\\ud800"'),
      withEnvelope('"a":"\u0001"'),
      withEnvelope('"a":"\\udc00"'),
      withEnvelope('"a":"\\ud800x"'),
      withEnvelope('"a":[1,]'),
      withEnvelope('"a":01'),
      withEnvelope('"a":tru'),
      withEnvelope('"a":"\\x"'),
      withEnvelope('"a":1.'),
      withEnvelope('"a":-'),
      withEnvelope('"a":1e'),
      withEnvelope('"a"\f:1'),
    ];
    for (const body of bodies) {
      const findings = rejected(read(body));
      expect(codesAndPlaces(findings)).toEqual([["CYX_CON_NOT_JSON", ""]]);
      expect(findings.items[0]?.accepted).toEqual([]);
      expect(findings.items[0]?.limit).toBeUndefined();
    }
  });

  test("con_1_12_a_repeated_property_name_is_not_json_at_any_depth", () => {
    const body = withEnvelope('"a":{"b":1,"c":{"d":true,"d":true}}');
    expect(codesAndPlaces(rejected(read(body)))).toEqual([["CYX_CON_NOT_JSON", ""]]);
  });

  test("con_1_13_the_first_list_over_the_depth_is_refused", () => {
    const body = withEnvelope('"a":[[1]]');
    const findings = rejected(read(body, { depth: 2 }));
    expect(codesAndPlaces(findings)).toEqual([["CYX_CON_LIMIT", "/a/0"]]);
    expect(findings.items[0]?.accepted).toEqual([{ kind: "integer", value: 2 }]);
    expect(findings.items[0]?.limit).toEqual({ name: "depth", value: 2 });
    expect(read(body, { depth: 3 }).ok).toBe(true);
  });

  test("con_1_13_a_very_deep_document_stops_at_the_depth_without_overflow", () => {
    const open = `${withEnvelope("").slice(0, -1)},"a":[[${"[".repeat(100_000)}`;
    expect(codesAndPlaces(rejected(read(open, { depth: 2 })))).toEqual([["CYX_CON_LIMIT", "/a/0"]]);
    const nested = `${"[".repeat(100_000)}${"]".repeat(100_000)}`;
    const place = "/0".repeat(100);
    expect(codesAndPlaces(rejected(read(nested)))).toEqual([["CYX_CON_LIMIT", place]]);
  });

  test("con_1_13_a_fault_before_the_deep_bracket_is_not_json", () => {
    const body = `${withEnvelope("").slice(0, -1)},"a":[1 2,[[[[`;
    expect(codesAndPlaces(rejected(read(body, { depth: 2 })))).toEqual([["CYX_CON_NOT_JSON", ""]]);
  });
});

describe("values and envelope", () => {
  test("con_1_2_a_root_that_is_not_an_object_is_refused", () => {
    expect(codesAndPlaces(rejected(read("[1]")))).toEqual([["CYX_CON_VALUE_INVALID", ""]]);
  });

  test("con_1_9_numbers_that_are_not_safe_integers_are_refused_in_order", () => {
    const body = withEnvelope(
      '"x":12.0,"y":1e3,"z":9007199254740992,"u":9007199254740993,"w":-9007199254740991,"v":-0',
    );
    const places = ["/x", "/y", "/z", "/u", "/v"];
    expect(codesAndPlaces(rejected(read(body)))).toEqual(
      places.map((place) => ["CYX_CON_NUMBER_INVALID", place]),
    );
  });

  test("con_1_9_the_bounds_of_the_safe_range_are_accepted", () => {
    const body = withEnvelope('"max":9007199254740991,"min":-9007199254740991,"zero":0');
    const result = read(body);
    expect(result.ok).toBe(true);
    assert(result.ok);
    expect(result.document.tree.properties.slice(2)).toEqual([
      { name: "max", node: { kind: "integer", value: 9007199254740991 } },
      { name: "min", node: { kind: "integer", value: -9007199254740991 } },
      { name: "zero", node: { kind: "integer", value: 0 } },
    ]);
  });

  test("con_1_9_large_digits_and_fractions_are_refused_by_their_form", () => {
    const body = withEnvelope('"a":-0.0,"b":1E3,"c":10000000000000000000000,"d":-9007199254740992');
    const places = ["/a", "/b", "/c", "/d"];
    expect(codesAndPlaces(rejected(read(body)))).toEqual(
      places.map((place) => ["CYX_CON_NUMBER_INVALID", place]),
    );
  });

  test("con_1_12_null_is_refused_at_its_place", () => {
    expect(codesAndPlaces(rejected(read(withEnvelope('"n":null'))))).toEqual([
      ["CYX_CON_VALUE_INVALID", "/n"],
    ]);
  });

  test("con_1_12_a_text_that_is_not_nfc_is_refused_and_not_changed", () => {
    const body = withEnvelope('"name":"é"');
    const isNfc = (text: string): boolean => !text.includes("́");
    expect(codesAndPlaces(rejected(read(body, { isNfc })))).toEqual([
      ["CYX_CON_TEXT_NOT_NORMALIZED", "/name"],
    ]);
  });

  test("con_1_12_property_names_are_not_checked_for_nfc", () => {
    const body = withEnvelope('"é":true');
    const isNfc = (text: string): boolean => !text.includes("́");
    expect(read(body, { isNfc }).ok).toBe(true);
  });

  test("con_1_21_a_contract_that_is_not_the_expected_one_is_unknown", () => {
    const bodies = [
      '{"contract":"ceyx.dashboard","contract_version":"1.0.0"}',
      '{"contract_version":"1.0.0"}',
      '{"contract":5,"contract_version":"1.0.0"}',
    ];
    for (const body of bodies) {
      const findings = rejected(read(body));
      expect(codesAndPlaces(findings)).toEqual([["CYX_CON_UNKNOWN_CONTRACT", "/contract"]]);
      expect(findings.items[0]?.accepted).toEqual([{ kind: "text", value: "ceyx.error" }]);
    }
  });

  test("con_1_2_a_version_that_is_not_supported_is_refused_with_the_supported_ones", () => {
    const bodies = [
      '{"contract":"ceyx.error","contract_version":"9.0.0"}',
      '{"contract":"ceyx.error"}',
      '{"contract":"ceyx.error","contract_version":1}',
    ];
    for (const body of bodies) {
      const findings = rejected(read(body, { supported: ["1.0.0", "1.1.0"] }));
      expect(codesAndPlaces(findings)).toEqual([
        ["CYX_CON_VERSION_UNSUPPORTED", "/contract_version"],
      ]);
      expect(findings.items[0]?.accepted).toEqual([
        { kind: "text", value: "1.0.0" },
        { kind: "text", value: "1.1.0" },
      ]);
    }
    expect(
      read('{"contract":"ceyx.error","contract_version":"1.1.0"}', {
        supported: ["1.0.0", "1.1.0"],
      }).ok,
    ).toBe(true);
  });

  test("con_1_2_a_null_contract_gives_only_its_value_finding", () => {
    const body = '{"contract":null,"contract_version":"1.0.0"}';
    expect(codesAndPlaces(rejected(read(body)))).toEqual([["CYX_CON_VALUE_INVALID", "/contract"]]);
  });

  test("con_1_2_an_accepted_document_has_its_contract_version_and_tree", () => {
    const result = read(withEnvelope('"a":[true,"x",{}]'));
    expect(result.ok).toBe(true);
    assert(result.ok);
    expect(result.document.contract).toBe("ceyx.error");
    expect(result.document.version.text).toBe("1.0.0");
    expect(result.document.tree.properties[2]).toEqual({
      name: "a",
      node: {
        kind: "list",
        items: [
          { kind: "boolean", value: true },
          { kind: "text", value: "x" },
          { kind: "object", properties: [] },
        ],
      },
    });
  });
});

describe("order of findings", () => {
  test("con_1_19_findings_come_in_document_order_then_absent_places", () => {
    expect(codesAndPlaces(rejected(read('{"b":null,"a":1.5}')))).toEqual([
      ["CYX_CON_VALUE_INVALID", "/b"],
      ["CYX_CON_NUMBER_INVALID", "/a"],
      ["CYX_CON_UNKNOWN_CONTRACT", "/contract"],
      ["CYX_CON_VERSION_UNSUPPORTED", "/contract_version"],
    ]);
  });

  test("con_1_19_at_most_100_findings_are_kept_and_the_rest_counted", () => {
    const nulls = Array.from({ length: 150 }, () => "null").join(",");
    const findings = rejected(read(withEnvelope(`"l":[${nulls}]`)));
    expect(codesAndPlaces(findings)).toEqual(
      Array.from({ length: 100 }, (_, index) => ["CYX_CON_VALUE_INVALID", `/l/${index}`]),
    );
    expect(findings.omitted).toBe(50);
  });

  test("con_1_19_a_bad_document_never_throws", () => {
    const samples = ["", "{", "}", "[[[", '{"a":', "\u0000", '{"a":"\\u12"}', "nul", "-", "1"];
    for (const sample of samples) {
      expect(read(sample).ok).toBe(false);
    }
  });
});

describe("a document inside another (CON-64.2)", () => {
  /** The tree of `document`, as strict reading accepts it. */
  function treeOf(document: string) {
    const result = read(document);
    if (!result.ok) {
      throw new Error("the document was refused");
    }
    return result.document.tree;
  }

  test("con_64_2_an_object_already_read_is_its_document_without_being_parsed_again", () => {
    const tree = treeOf(withEnvelope('"code":"x"'));
    const inside = readInside(tree, "ceyx.error", [version("1.0.0")]);
    expect(inside?.contract).toBe("ceyx.error");
    expect(inside?.version.text).toBe("1.0.0");
    expect(inside?.tree).toBe(tree);
  });

  test("con_1_2_an_object_of_another_contract_or_version_is_not_the_document", () => {
    const tree = treeOf(withEnvelope(""));
    expect(readInside(tree, "ceyx.page", [version("1.0.0")])).toBeUndefined();
    expect(readInside(tree, "ceyx.error", [version("1.1.0")])).toBeUndefined();
  });
});

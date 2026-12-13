import { expect, test } from "vitest";

import {
  type Node,
  type ObjectNode,
  type ReadDocument,
  canonicalBytes,
  documentIdentity,
  documentLimits,
  parseContractVersion,
  readDocument,
} from "../../src/contracts/index";

/** The integer node `value`. */
function integer(value: number): Node {
  return { kind: "integer", value };
}

/** The object node of `properties`, in the order given. */
function object(properties: [string, Node][]): ObjectNode {
  return { kind: "object", properties: properties.map(([name, node]) => ({ name, node })) };
}

/** The object of case 17; `reversed` gives its properties in the opposite order. */
function sample(reversed: boolean): ObjectNode {
  const inner: [string, Node][] = [
    ["\u{1f600}", integer(1)],
    ["\u{e000}", integer(2)],
    ["\r", integer(3)],
  ];
  const outer: [string, Node][] = [
    ["b", { kind: "list", items: [integer(1), integer(-2), integer(0)] }],
    ["a", object(reversed ? [...inner].reverse() : inner)],
    ["c", { kind: "text", value: '\u0007 "\\é' }],
  ];
  return object(reversed ? [...outer].reverse() : outer);
}

/** The bytes of `con_1_5_the_canonical_form_sorts_by_utf16_and_escapes_as_rfc_8785` in Rust. */
const SAMPLE_CANONICAL = new Uint8Array([
  123, 34, 97, 34, 58, 123, 34, 92, 114, 34, 58, 51, 44, 34, 240, 159, 152, 128, 34, 58, 49, 44, 34,
  238, 128, 128, 34, 58, 50, 125, 44, 34, 98, 34, 58, 91, 49, 44, 45, 50, 44, 48, 93, 44, 34, 99,
  34, 58, 34, 92, 117, 48, 48, 48, 55, 226, 128, 168, 92, 34, 92, 92, 195, 169, 34, 125,
]);

const encoder = new TextEncoder();
const decoder = new TextDecoder();

/** Reads `bytes` as a `ceyx.error` 1.0.0 that must be accepted. */
function read(bytes: Uint8Array): ReadDocument {
  const version = parseContractVersion("1.0.0");
  const limits = documentLimits(1_048_576, 100);
  if (version === undefined || limits === undefined) {
    throw new Error("invalid test setup");
  }
  const result = readDocument(bytes, "ceyx.error", [version], limits, () => true);
  if (!result.ok) {
    throw new Error(`refused: ${decoder.decode(bytes)}`);
  }
  return result.document;
}

/** Whether two trees are equal: lists in order, objects with the same names in any order. */
function sameNode(left: Node, right: Node): boolean {
  if (left.kind === "list" && right.kind === "list") {
    return (
      left.items.length === right.items.length &&
      left.items.every((item, index) => {
        const other = right.items[index];
        return other !== undefined && sameNode(item, other);
      })
    );
  }
  if (left.kind === "object" && right.kind === "object") {
    return (
      left.properties.length === right.properties.length &&
      left.properties.every((property) =>
        right.properties.some(
          (other) => other.name === property.name && sameNode(property.node, other.node),
        ),
      )
    );
  }
  return (
    left.kind === right.kind && "value" in left && "value" in right && left.value === right.value
  );
}

test("con_1_5_the_canonical_form_sorts_by_utf16_and_escapes_as_rfc_8785", () => {
  expect(canonicalBytes(sample(false))).toEqual(SAMPLE_CANONICAL);
});

test("con_1_5_the_canonical_form_escapes_every_control_character", () => {
  const text: Node = { kind: "text", value: "\b\t\n\f\r\u0000\u001f\u007f" };
  expect(decoder.decode(canonicalBytes(text))).toBe('"\\b\\t\\n\\f\\r\\u0000\\u001f\u007f"');
  const scalars: Node = {
    kind: "list",
    items: [
      { kind: "boolean", value: true },
      { kind: "boolean", value: false },
      integer(-9007199254740991),
    ],
  };
  expect(decoder.decode(canonicalBytes(scalars))).toBe("[true,false,-9007199254740991]");
  expect(decoder.decode(canonicalBytes(object([])))).toBe("{}");
  expect(decoder.decode(canonicalBytes({ kind: "list", items: [] }))).toBe("[]");
});

test("con_1_5_the_same_content_in_another_order_gives_the_same_bytes", () => {
  expect(canonicalBytes(sample(true))).toEqual(SAMPLE_CANONICAL);
  const first = read(
    encoder.encode(
      '{"contract":"ceyx.error","contract_version":"1.0.0","b":[1,-2,0],"a":{"x":1,"y":"z"}}',
    ),
  );
  const second = read(
    encoder.encode(
      '{ "a" : { "y" : "z" , "x" : 1 } ,\n\t"contract_version":"1.0.0", "b" : [ 1 , -2 , 0 ], "contract" : "ceyx.error" }\r\n',
    ),
  );
  expect(canonicalBytes(first.tree)).toEqual(canonicalBytes(second.tree));
});

test("con_1_5_the_identity_is_sha256_and_the_lowercase_hexadecimal_hash", () => {
  const canonical = encoder.encode("{}");
  expect(documentIdentity(canonical, () => new Uint8Array(32).fill(0xab))).toBe(
    `sha256:${"ab".repeat(32)}`,
  );
  const counting = documentIdentity(canonical, (bytes) => {
    const hash = new Uint8Array(32);
    hash[0] = bytes.length;
    hash[31] = 0x0f;
    return hash;
  });
  expect(counting).toBe(`sha256:02${"00".repeat(30)}0f`);
  expect(documentIdentity(canonical, () => new Uint8Array(31).fill(0xab))).toBeUndefined();
  expect(documentIdentity(canonical, () => new Uint8Array(33))).toBeUndefined();
});

test("con_1_18_reading_and_writing_again_gives_the_same_tree_and_bytes", () => {
  const documents = [
    '{"contract":"ceyx.error","contract_version":"1.0.0","t":"\\u00e9\\ud83d\\ude00\\n\\/","i":-12,"b":true,"l":[false,[],{}],"o":{"k":[1,{"z":"\\""}]}}',
    '{"contract":"ceyx.error","contract_version":"1.0.0","empty":"","nested":{"a":{"b":{"c":[0]}}}}',
    '{"contract_version":"1.0.0","contract":"ceyx.error"}',
  ];
  for (const document of documents) {
    const first = read(encoder.encode(document));
    const canonical = canonicalBytes(first.tree);
    const second = read(canonical);
    expect(sameNode(second.tree, first.tree)).toBe(true);
    expect(canonicalBytes(second.tree)).toEqual(canonical);
  }
});

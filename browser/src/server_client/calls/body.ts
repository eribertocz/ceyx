/**
 * The JSON bodies the calls send: a `ceyx.library_request` (CON-62) is written from its fields,
 * in its canonical form (CON-1.5).
 */
import { type Node, type ObjectNode, canonicalBytes } from "../../contracts/index";

/** The version of the contracts of the bodies the browser application sends. */
export const SENT_CONTRACT_VERSION = "1.0.0";

/** A value of a body: a text, an integer, a boolean, a list or an object. */
export type BodyValue =
  | string
  | number
  | boolean
  | readonly BodyValue[]
  | { readonly [name: string]: BodyValue | undefined };

/** The node of `value`; a member of an object whose value is `undefined` is left out. */
function nodeOf(value: BodyValue): Node {
  if (typeof value === "string") {
    return { kind: "text", value };
  }
  if (typeof value === "number") {
    return { kind: "integer", value };
  }
  if (typeof value === "boolean") {
    return { kind: "boolean", value };
  }
  if (isList(value)) {
    return { kind: "list", items: value.map(nodeOf) };
  }
  return objectOf(value);
}

/** Whether `value` is a list. */
function isList(value: BodyValue): value is readonly BodyValue[] {
  return Array.isArray(value);
}

/** The object node of `fields`, without the members whose value is `undefined`. */
function objectOf(fields: { readonly [name: string]: BodyValue | undefined }): ObjectNode {
  const properties = Object.entries(fields).flatMap(([name, value]) =>
    value === undefined ? [] : [{ name, node: nodeOf(value) }],
  );
  return { kind: "object", properties };
}

/** The bytes of the document of `contract` with `fields`, in its canonical form (CON-1.5). */
export function documentBytes(
  contract: string,
  fields: { readonly [name: string]: BodyValue | undefined },
): Uint8Array<ArrayBuffer> {
  const tree = objectOf({ contract, contract_version: SENT_CONTRACT_VERSION, ...fields });
  return new Uint8Array(canonicalBytes(tree));
}

/** The bytes of the `ceyx.library_request` `request` with `fields` (CON-62.2). */
export function libraryRequestBytes(
  request: string,
  fields: { readonly [name: string]: BodyValue | undefined },
): Uint8Array<ArrayBuffer> {
  return documentBytes("ceyx.library_request", { request, ...fields });
}

/**
 * The query of a list (CON-64.3): each parameter given once, `name=value` percent-encoded; a
 * boolean parameter is written `true`, and `false` by leaving it out.
 */
export function queryOf(
  parameters: readonly (readonly [string, string | number | boolean | undefined])[],
): string {
  const pairs = parameters.flatMap(([name, value]) => {
    if (value === undefined || value === false) {
      return [];
    }
    return [`${encodeURIComponent(name)}=${encodeURIComponent(String(value))}`];
  });
  return pairs.length === 0 ? "" : `?${pairs.join("&")}`;
}

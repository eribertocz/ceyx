/**
 * The canonical form of a document (RFC 8785, restricted by CON-1.9) and its identity (CON-1.5).
 * The values of Accipiter (CON-1.27) are written with their numbers in the form of RFC 8785.
 */

import { type AccipiterValue, accipiterNumberText } from "./accipiter-value";
import type { Node } from "./tree";

/** The number of bytes of a SHA-256 hash. */
const HASH_BYTES = 32;
/** The first character that is written unescaped. */
const FIRST_PLAIN = 0x20;
/** The escape of each character that has a short one (RFC 8785, 3.2.2.2). */
const SHORT_ESCAPES: Readonly<Record<string, string>> = {
  '"': '\\"',
  "\\": "\\\\",
  "\b": "\\b",
  "\t": "\\t",
  "\n": "\\n",
  "\f": "\\f",
  "\r": "\\r",
};

/**
 * The canonical bytes of `node`: RFC 8785 with only integers outside the values of Accipiter
 * (CON-1.5, CON-1.9, CON-1.27). No whitespace; properties sorted by their names as UTF-16 code
 * units; written as UTF-8.
 */
export function canonicalBytes(node: Node): Uint8Array {
  const pieces: string[] = [];
  writeNode(pieces, node);
  return new TextEncoder().encode(pieces.join(""));
}

/** Writes `node` in canonical form at the end of `out`. */
function writeNode(out: string[], node: Node): void {
  switch (node.kind) {
    case "boolean":
      out.push(node.value ? "true" : "false");
      return;
    case "integer":
      out.push(String(node.value));
      return;
    case "text":
      writeText(out, node.value);
      return;
    case "list":
      out.push("[");
      node.items.forEach((item, index) => {
        if (index > 0) {
          out.push(",");
        }
        writeNode(out, item);
      });
      out.push("]");
      return;
    case "object":
      writeObject(out, node.properties, writeNode);
      return;
    case "value":
      writeValue(out, node.value);
      return;
  }
}

/** Writes the value of Accipiter `value` in canonical form at the end of `out` (CON-1.27). */
function writeValue(out: string[], value: AccipiterValue): void {
  switch (value.kind) {
    case "null":
      out.push("null");
      return;
    case "boolean":
      out.push(value.value ? "true" : "false");
      return;
    case "number":
      out.push(accipiterNumberText(value.value));
      return;
    case "text":
      writeText(out, value.value);
      return;
    case "list":
      out.push("[");
      value.items.forEach((item, index) => {
        if (index > 0) {
          out.push(",");
        }
        writeValue(out, item);
      });
      out.push("]");
      return;
    case "object":
      writeObject(
        out,
        value.properties.map((property) => ({ name: property.name, node: property.value })),
        writeValue,
      );
      return;
  }
}

/**
 * Writes the object of `properties` at the end of `out`, its names sorted as UTF-16 code units,
 * each value written by `write`.
 */
function writeObject<T>(
  out: string[],
  properties: readonly { readonly name: string; readonly node: T }[],
  write: (out: string[], value: T) => void,
): void {
  const sorted = [...properties].sort((left, right) => {
    if (left.name === right.name) {
      return 0;
    }
    return left.name < right.name ? -1 : 1;
  });
  out.push("{");
  sorted.forEach((property, index) => {
    if (index > 0) {
      out.push(",");
    }
    writeText(out, property.name);
    out.push(":");
    write(out, property.node);
  });
  out.push("}");
}

/** Writes `text` as a canonical JSON string at the end of `out` (RFC 8785, 3.2.2.2). */
function writeText(out: string[], text: string): void {
  out.push('"');
  for (const character of text) {
    const short = SHORT_ESCAPES[character];
    if (short !== undefined) {
      out.push(short);
    } else if (character.charCodeAt(0) < FIRST_PLAIN) {
      out.push(`\\u${character.charCodeAt(0).toString(16).padStart(4, "0")}`);
    } else {
      out.push(character);
    }
  }
  out.push('"');
}

/**
 * The identity of a document: `sha256:` and the 64 lowercase hexadecimal digits of the SHA-256
 * of its canonical bytes `canonical`, hashed by `sha256`, which the caller passes (CON-1.5);
 * `undefined` when the hash is not 32 bytes.
 */
export function documentIdentity(
  canonical: Uint8Array,
  sha256: (bytes: Uint8Array) => Uint8Array,
): string | undefined {
  const hash = sha256(canonical);
  if (hash.length !== HASH_BYTES) {
    return undefined;
  }
  const digits = Array.from(hash, (byte) => byte.toString(16).padStart(2, "0"));
  return `sha256:${digits.join("")}`;
}

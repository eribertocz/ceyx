/**
 * The position of a place in a document, to order findings (CON-1.19).
 */

import { DocumentPosition } from "./finding";
import type { JsonPointer, PointerStep } from "./pointer";
import type { Raw } from "./raw";

/** The code of the character `0`. */
const ZERO = 0x30;
/** The code of the character `9`. */
const NINE = 0x39;

/**
 * The position of `place` in the document whose root is `root`: the rank of its value or,
 * when it is not in the document, just after the last value inside its nearest ancestor that is.
 */
export function positionIn(root: Raw, place: JsonPointer): DocumentPosition {
  let current = root;
  for (const step of place.steps) {
    const inside = valueAt(current, step);
    if (inside === undefined) {
      return new DocumentPosition(current.last, true);
    }
    current = inside;
  }
  return new DocumentPosition(current.rank, false);
}

/**
 * The value at `step` inside `raw`, if there is one. As RFC 6901 does, an index is read on an
 * object as the property of that name, and a name on a list as an index when it is `0` or
 * digits without a leading zero.
 */
function valueAt(raw: Raw, step: PointerStep): Raw | undefined {
  if (raw.kind === "list") {
    const index = step.kind === "index" ? step.index : listIndex(step.name);
    return index === undefined ? undefined : raw.items[index];
  }
  if (raw.kind === "object") {
    const name = step.kind === "property" ? step.name : String(step.index);
    return raw.properties.find((property) => property.name === name)?.raw;
  }
  return undefined;
}

/** The index the name `name` stands for on a list: `0`, or digits without a leading zero. */
function listIndex(name: string): number | undefined {
  if (name.length === 0 || (name.length > 1 && name.charCodeAt(0) === ZERO)) {
    return undefined;
  }
  for (let index = 0; index < name.length; index += 1) {
    const code = name.charCodeAt(index);
    if (code < ZERO || code > NINE) {
      return undefined;
    }
  }
  return Number(name);
}

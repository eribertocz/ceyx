/**
 * The values of Accipiter (CON-1.27): a value kept with its form, its numbers written in the
 * form of RFC 8785, and the places of a contract marked to hold them.
 */

/** One property of an object value: its name and its value. */
export interface AccipiterProperty {
  /** The name of the property. */
  readonly name: string;
  /** The value of the property. */
  readonly value: AccipiterValue;
}

/**
 * A value of Accipiter (CON-1.27), kept with its form: one kind per kind of JSON value. A number
 * is the IEEE 754 binary64 value nearest to its characters, finite; Ceyx never computes with it
 * (CON-10.6), it only writes it.
 */
export type AccipiterValue =
  | { readonly kind: "null" }
  | { readonly kind: "boolean"; readonly value: boolean }
  | { readonly kind: "number"; readonly value: number }
  | { readonly kind: "text"; readonly value: string }
  | { readonly kind: "list"; readonly items: readonly AccipiterValue[] }
  | { readonly kind: "object"; readonly properties: readonly AccipiterProperty[] };

/**
 * The text of the number `value` in the form of RFC 8785, section 3.2.2.3, which is that of
 * `Number.prototype.toString`: `0` for both zeros; otherwise the shortest digits that read back
 * to the same value, as plain digits for an exponent from −6 to 20 and as
 * `<digits>e<sign><exponent>` otherwise.
 */
export function accipiterNumberText(value: number): string {
  return Object.is(value, -0) ? "0" : String(value);
}

/** Marked places themselves, or a function that gives them: a schema that names another. */
export type MarksReference = MarkedPlaces | (() => MarkedPlaces);

/**
 * The places of a contract marked by `x-ceyx-values` (CON-1.26, CON-1.27), as the generator
 * writes them for a schema that holds the keyword, in the form of the schema.
 */
export interface MarkedPlaces {
  /** Whether the value here is marked. */
  readonly marked: boolean;
  /** The places inside each named property. */
  readonly properties: readonly (readonly [string, MarksReference])[];
  /** The places inside each item of a list. */
  readonly items?: MarksReference;
  /** The places inside each entry of a map, a property its `properties` do not name. */
  readonly entries?: MarksReference;
  /** The places of the schemas that apply to the same value: `oneOf` and a `$ref` of `then` or `else`. */
  readonly also: readonly MarksReference[];
}

/** The marked places `reference` gives. */
function resolve(reference: MarksReference): MarkedPlaces {
  return typeof reference === "function" ? reference() : reference;
}

/** The marked places that apply to one value, inside a document. */
export class MarksCursor {
  /** The places that apply, each once. */
  readonly #places: MarkedPlaces[] = [];

  /** The places of a whole document, `root`, or none. */
  static of(root: MarkedPlaces | undefined): MarksCursor {
    const cursor = new MarksCursor();
    if (root !== undefined) {
      cursor.#add(root);
    }
    return cursor;
  }

  /** Adds `places` and those that apply to the same value, each once. */
  #add(places: MarkedPlaces): void {
    if (this.#places.includes(places)) {
      return;
    }
    this.#places.push(places);
    for (const other of places.also) {
      this.#add(resolve(other));
    }
  }

  /** Whether no place inside this value is marked. */
  isEmpty(): boolean {
    return this.#places.length === 0;
  }

  /** Whether this value is marked. */
  isMarked(): boolean {
    return this.#places.some((places) => places.marked);
  }

  /** The places of the property `name` of this value. */
  property(name: string): MarksCursor {
    const inside = new MarksCursor();
    for (const places of this.#places) {
      const named = places.properties.find(([known]) => known === name)?.[1] ?? places.entries;
      if (named !== undefined) {
        inside.#add(resolve(named));
      }
    }
    return inside;
  }

  /** The places of an item of this value. */
  item(): MarksCursor {
    const inside = new MarksCursor();
    for (const places of this.#places) {
      if (places.items !== undefined) {
        inside.#add(resolve(places.items));
      }
    }
    return inside;
  }
}

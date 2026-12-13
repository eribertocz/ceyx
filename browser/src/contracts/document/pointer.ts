/**
 * The place of a value in a document, as a JSON Pointer (RFC 6901, CON-1.19).
 */

/** One step of a pointer: a property of an object by its exact name, or an item of a list. */
export type PointerStep =
  | { readonly kind: "property"; readonly name: string }
  | { readonly kind: "index"; readonly index: number };

/** A JSON Pointer (RFC 6901), built only from the root by appending steps. */
export class JsonPointer {
  /** The text of the pointer: `""` for the root. */
  readonly text: string;
  /** The steps from the root, in order. */
  readonly steps: readonly PointerStep[];

  private constructor(text: string, steps: readonly PointerStep[]) {
    this.text = text;
    this.steps = steps;
  }

  /** The pointer to the whole document: the empty string. */
  static root(): JsonPointer {
    return new JsonPointer("", []);
  }

  /**
   * The pointer to the property `name` of the object this pointer names. The name is escaped
   * as RFC 6901 says: `~` as `~0`, then `/` as `~1`.
   */
  property(name: string): JsonPointer {
    const escaped = name.replaceAll("~", "~0").replaceAll("/", "~1");
    return new JsonPointer(`${this.text}/${escaped}`, [...this.steps, { kind: "property", name }]);
  }

  /** The pointer to the item `index` of the list this pointer names. */
  index(index: number): JsonPointer {
    return new JsonPointer(`${this.text}/${String(index)}`, [
      ...this.steps,
      { kind: "index", index },
    ]);
  }

  /** Whether this pointer is `ancestor` or a place inside it. */
  isWithin(ancestor: JsonPointer): boolean {
    return (
      ancestor.steps.length <= this.steps.length &&
      ancestor.steps.every((step, position) => sameStep(step, this.steps[position]))
    );
  }
}

/** Whether `left` and `right` are the same step. */
function sameStep(left: PointerStep, right: PointerStep | undefined): boolean {
  if (right === undefined) {
    return false;
  }
  if (left.kind === "property") {
    return right.kind === "property" && right.name === left.name;
  }
  return right.kind === "index" && right.index === left.index;
}

/**
 * The place of a value in a document, as a JSON Pointer (RFC 6901, CON-1.19).
 */

/** One step of a pointer: a property of an object by its exact name, or an item of a list. */
export type PointerStep =
  | { readonly kind: "property"; readonly name: string }
  | { readonly kind: "index"; readonly index: number };

/**
 * A JSON Pointer (RFC 6901), built only from the root by appending steps. One is made for each value
 * of a document and few are ever read, so it keeps the pointer above it and its own step, and its
 * text and its steps are worked out when they are asked for.
 */
export class JsonPointer {
  readonly #above: JsonPointer | undefined;
  readonly #step: PointerStep | undefined;

  private constructor(above?: JsonPointer, step?: PointerStep) {
    this.#above = above;
    this.#step = step;
  }

  /** The pointer to the whole document: the empty string. */
  static root(): JsonPointer {
    return new JsonPointer();
  }

  /** The pointer to the property `name` of the object this pointer names. */
  property(name: string): JsonPointer {
    return new JsonPointer(this, { kind: "property", name });
  }

  /** The pointer to the item `index` of the list this pointer names. */
  index(index: number): JsonPointer {
    return new JsonPointer(this, { kind: "index", index });
  }

  /** The text of the pointer: `""` for the root. */
  get text(): string {
    return this.steps.map((step) => `/${stepText(step)}`).join("");
  }

  /** The steps from the root, in order. */
  get steps(): readonly PointerStep[] {
    return this.#above === undefined || this.#step === undefined
      ? []
      : [...this.#above.steps, this.#step];
  }

  /** Whether this pointer is `ancestor` or a place inside it. */
  isWithin(ancestor: JsonPointer): boolean {
    const steps = this.steps;
    return ancestor.steps.every((step, position) => sameStep(step, steps[position]));
  }
}

/** The text of `step`; a name is escaped as RFC 6901 says: `~` as `~0`, then `/` as `~1`. */
function stepText(step: PointerStep): string {
  return step.kind === "index"
    ? String(step.index)
    : step.name.replaceAll("~", "~0").replaceAll("/", "~1");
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

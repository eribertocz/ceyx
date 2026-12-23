/**
 * A `ResizeObserver` that sees nothing, for the pages of the unit tests, which have none: the
 * placing of a menu beside its button asks for one. Importing this module gives it to the page.
 */

/** Sees nothing. */
class Unseeing implements ResizeObserver {
  observe(): void {}
  unobserve(): void {}
  disconnect(): void {}
}

globalThis.ResizeObserver ??= Unseeing;

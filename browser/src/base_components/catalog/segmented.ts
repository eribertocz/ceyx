/**
 * The options of a segmented control (DSG-10.3): one of 2 to 5 short options, applied at once.
 * A list of another length is refused when the control is built: by the type checker for a
 * list written in the code, and by `segmentedOptions` for a list made at run time.
 */

/** Two to five options, in the order they are shown. */
export type SegmentedOptions<Option> =
  | readonly [Option, Option]
  | readonly [Option, Option, Option]
  | readonly [Option, Option, Option, Option]
  | readonly [Option, Option, Option, Option, Option];

/** The fewest options of a segmented control. */
export const FEWEST_SEGMENTS = 2;

/** The most options of a segmented control; more is a select. */
export const MOST_SEGMENTS = 5;

/** The options of a segmented control, or why a list cannot be one. */
export type SegmentedOutcome<Option> =
  | { readonly ok: true; readonly options: SegmentedOptions<Option> }
  | { readonly ok: false; readonly problem: "two_to_five_options"; readonly count: number };

/** Whether `options` holds 2 to 5 options. */
function isSegmentedOptions<Option>(
  options: readonly Option[],
): options is SegmentedOptions<Option> {
  return options.length >= FEWEST_SEGMENTS && options.length <= MOST_SEGMENTS;
}

/** `options` as the options of a segmented control, refused unless they are 2 to 5. */
export function segmentedOptions<Option>(options: readonly Option[]): SegmentedOutcome<Option> {
  if (isSegmentedOptions(options)) {
    return { ok: true, options };
  }
  return { ok: false, problem: "two_to_five_options", count: options.length };
}

/** An option that can be turned off. */
export interface Choosable {
  /** Whether it cannot be chosen now. */
  readonly disabled?: boolean;
}

/**
 * The index of the option that Home (`first`) or End (`last`) chooses: the first or the last
 * that can be chosen (DSG-10.3); none when no option can be.
 */
export function edgeOption(
  options: readonly Choosable[],
  edge: "first" | "last",
): number | undefined {
  const enabled = options.flatMap((option, index) => (option.disabled === true ? [] : [index]));
  return edge === "first" ? enabled[0] : enabled[enabled.length - 1];
}

/** The edge a key chooses in a segmented control: Home the first, End the last. */
export function edgeOfKey(key: string): "first" | "last" | undefined {
  return key === "Home" ? "first" : key === "End" ? "last" : undefined;
}

/**
 * Whether the options of a segmented control fit side by side (DSG-10.6): the width they need,
 * each at the target of DSG-5.4 and no label cut or broken, is at most the width there is. When
 * they do not, the control is drawn as a Select with the same options, label and value.
 */
export function fitsSideBySide(needed: number, available: number): boolean {
  return needed <= available;
}

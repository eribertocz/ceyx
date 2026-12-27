/**
 * Formatting a parsed message with its arguments (ENG-3.17). A number inside a message is
 * formatted before it is given (DSG-4.5): a count comes with the number it counts, which chooses
 * the plural case, and the text that shows it, which replaces `#`. A plural case the language's
 * rules choose but the message lacks falls back to `other`, as in ICU MessageFormat.
 */
import type { Message, PluralCategory } from "./message";

/** A count given to a message: the number that chooses the plural case, and how it is shown. */
export interface Count {
  /** The number counted, an integer. */
  readonly count: number;
  /** The number as the interface shows it, already formatted (DSG-4.5). */
  readonly shown: string;
}

/** The value of one argument: a text, or a count. */
export type MessageArgument = string | Count;

/** The arguments of a message, by name. */
export type MessageArguments = Readonly<Record<string, MessageArgument>>;

/** Why a message could not be formatted with its arguments. */
export type FormatProblem = "missing_argument" | "count_expected" | "text_expected";

/** The outcome of formatting a message. */
export type FormatOutcome =
  | { readonly ok: true; readonly text: string }
  | { readonly ok: false; readonly problem: FormatProblem; readonly argument: string };

/** Chooses the plural category of a count, by the rules of one language. */
export type PluralRule = (count: number) => PluralCategory;

/**
 * The plural rule of `locale`, from `Intl.PluralRules`, which is made for the first count: few texts
 * have one, and making it takes longer than formatting the text.
 */
export function pluralRuleOf(locale: string): PluralRule {
  let rules: Intl.PluralRules | undefined;
  return (count) => {
    rules ??= new Intl.PluralRules(locale);
    return rules.select(count);
  };
}

/** A failure inside one formatting, carried to the outermost call. */
class FormatFailure {
  constructor(
    readonly problem: FormatProblem,
    readonly argument: string,
  ) {}
}

/** Formats `message` with `arguments_`, choosing plural cases by `plural`. */
export function formatMessage(
  message: Message,
  arguments_: MessageArguments,
  plural: PluralRule,
): FormatOutcome {
  try {
    return { ok: true, text: formatParts(message, arguments_, plural, undefined) };
  } catch (failure) {
    if (failure instanceof FormatFailure) {
      return { ok: false, problem: failure.problem, argument: failure.argument };
    }
    throw failure;
  }
}

/** Formats the parts of a message; `count` is the count of the plural case they are in. */
function formatParts(
  message: Message,
  arguments_: MessageArguments,
  plural: PluralRule,
  count: Count | undefined,
): string {
  let text = "";
  for (const part of message) {
    switch (part.kind) {
      case "literal":
        text += part.text;
        break;
      case "count":
        text += count === undefined ? "#" : count.shown;
        break;
      case "argument": {
        const value = argumentOf(arguments_, part.name);
        text += typeof value === "string" ? value : value.shown;
        break;
      }
      case "plural": {
        const value = countOf(arguments_, part.name);
        const chosen = part.cases.get(plural(value.count)) ?? part.cases.get("other") ?? [];
        text += formatParts(chosen, arguments_, plural, value);
        break;
      }
      case "select": {
        const value = textOf(arguments_, part.name);
        const chosen = part.cases.get(value) ?? part.cases.get("other") ?? [];
        text += formatParts(chosen, arguments_, plural, count);
        break;
      }
    }
  }
  return text;
}

/** The argument `name`, or a failure when it is not given. */
function argumentOf(arguments_: MessageArguments, name: string): MessageArgument {
  const value = Object.hasOwn(arguments_, name) ? arguments_[name] : undefined;
  if (value === undefined) {
    throw new FormatFailure("missing_argument", name);
  }
  return value;
}

/** The argument `name` as a count. */
function countOf(arguments_: MessageArguments, name: string): Count {
  const value = argumentOf(arguments_, name);
  if (typeof value === "string") {
    throw new FormatFailure("count_expected", name);
  }
  return value;
}

/** The argument `name` as a text. */
function textOf(arguments_: MessageArguments, name: string): string {
  const value = argumentOf(arguments_, name);
  if (typeof value !== "string") {
    throw new FormatFailure("text_expected", name);
  }
  return value;
}

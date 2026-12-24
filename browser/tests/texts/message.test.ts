import { describe, expect, test, vi } from "vitest";

import { type MessageArguments, parseMessage } from "../../src/texts/index";
import { formatMessage, pluralRuleOf } from "../../src/texts/format";

/** `text` formatted in `language` with `arguments_`, or the problem met. */
function format(text: string, language: string, arguments_: MessageArguments = {}): string {
  const parsed = parseMessage(text);
  if (!parsed.ok) {
    return `parse: ${parsed.problem} at ${parsed.offset}`;
  }
  const outcome = formatMessage(parsed.message, arguments_, pluralRuleOf(language));
  return outcome.ok ? outcome.text : `format: ${outcome.problem} ${outcome.argument}`;
}

const MORE_EN = "{others, plural, one {and # more} other {and # more}}";
const MORE_ES = "{others, plural, one {y # más} other {y # más}}";

describe("the subset of ICU MessageFormat", () => {
  test("prf_3_26_a_text_without_a_count_makes_no_plural_rules", () => {
    const made = vi.spyOn(Intl, "PluralRules");
    expect(format("Reviewed by {name}", "en", { name: "Ana" })).toBe("Reviewed by Ana");
    expect(made).not.toHaveBeenCalled();
    const outcome = format(MORE_EN, "en", { others: { count: 2, shown: "2" } });
    expect(outcome).toBe("and 2 more");
    expect(made).toHaveBeenCalledTimes(1);
    made.mockRestore();
  });

  test("eng_3_17_a_plain_argument_is_replaced_by_its_text", () => {
    expect(format("Request identifier: {id}", "en", { id: "r-1" })).toBe("Request identifier: r-1");
    expect(format("Example: { example }", "es", { example: "1.234,5" })).toBe("Example: 1.234,5");
  });

  test("eng_3_17_a_count_chooses_its_plural_case_and_shows_its_formatted_number", () => {
    const one = { others: { count: 1, shown: "1" } };
    const many = { others: { count: 37, shown: "37" } };
    expect(format(MORE_EN, "en", one)).toBe("and 1 more");
    expect(format(MORE_EN, "en", many)).toBe("and 37 more");
    expect(format(MORE_ES, "es", one)).toBe("y 1 más");
    expect(format(MORE_ES, "es", { others: { count: 1234, shown: "1.234" } })).toBe("y 1.234 más");
  });

  test("eng_3_17_a_category_the_message_lacks_falls_back_to_other", () => {
    const text = "{n, plural, one {# segundo} other {# segundos}}";
    expect(format(text, "es", { n: { count: 1_000_000, shown: "1.000.000" } })).toBe(
      "1.000.000 segundos",
    );
  });

  test("eng_3_17_select_chooses_its_case_or_other", () => {
    const text = "{device, select, phone {On the phone} other {Elsewhere}}";
    expect(format(text, "en", { device: "phone" })).toBe("On the phone");
    expect(format(text, "en", { device: "tablet" })).toBe("Elsewhere");
  });

  test("eng_3_17_cases_nest_and_the_count_reaches_into_a_select_inside_a_plural", () => {
    const text = "{n, plural, one {{kind, select, a {# A} other {# X}}} other {# items}}";
    expect(format(text, "en", { n: { count: 1, shown: "1" }, kind: "a" })).toBe("1 A");
    expect(format(text, "en", { n: { count: 2, shown: "2" }, kind: "a" })).toBe("2 items");
  });

  test("eng_3_17_an_apostrophe_and_a_hash_outside_a_plural_are_literal", () => {
    expect(format("Today's model #1", "en")).toBe("Today's model #1");
  });

  test("eng_3_17_a_text_outside_the_subset_is_refused_with_its_problem", () => {
    expect(format("Close }", "en")).toBe("parse: unexpected_closing_brace at 6");
    expect(format("Close {id", "en")).toBe("parse: unclosed_brace at 6");
    expect(format("{1d}", "en")).toBe("parse: invalid_argument_name at 1");
    expect(format("{n, number}", "en")).toBe("parse: unknown_argument_type at 4");
    expect(format("{n, plural, one {a}}", "en")).toBe("parse: missing_other_case at 0");
    expect(format("{n, plural, =0 {a} other {b}}", "en")).toBe("parse: invalid_case_name at 12");
    expect(format("{n, plural, lots {a} other {b}}", "en")).toBe("parse: invalid_case_name at 0");
    expect(format("{n, select, a {x} a {y} other {z}}", "en")).toBe("parse: repeated_case at 18");
  });

  test("eng_3_17_an_argument_missing_or_of_the_wrong_kind_fails_by_name", () => {
    expect(format("{id}", "en")).toBe("format: missing_argument id");
    expect(format(MORE_EN, "en", { others: "3" })).toBe("format: count_expected others");
    const select = "{kind, select, other {x}}";
    expect(format(select, "en", { kind: { count: 1, shown: "1" } })).toBe(
      "format: text_expected kind",
    );
  });
});

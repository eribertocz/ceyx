import { describe, expect, test } from "vitest";

import {
  catalogOf,
  catalogProblems,
  formatText,
  parseMessage,
  pseudoCatalog,
  pseudoText,
  textKeys,
} from "../../src/texts/index";

/** The literal characters of `text` once formatted with neutral arguments. */
function literalLength(text: string): number {
  const parsed = parseMessage(text);
  if (!parsed.ok) {
    throw new Error(parsed.problem);
  }
  return parsed.message
    .map((part) => (part.kind === "literal" ? part.text.length : 0))
    .reduce((total, length) => total + length, 0);
}

describe("the pseudo-language", () => {
  test("tst_2_3_a_text_takes_accented_letters_and_grows_by_40_percent", () => {
    expect(pseudoText("Skip to content")).toBe("Skíp tó çóñtéñtáéíóúá");
    expect(pseudoText("Request identifier: {id}")).toBe("Réqúést ídéñtífíér: {id}áéíóúáéí");
  });

  test("tst_2_3_placeholders_cases_and_the_count_stay_as_they_are", () => {
    expect(pseudoText("{n, plural, one {# minute} other {# minutes}}")).toBe(
      "{n, plural, one {# míñútéáéí} other {# míñútésáéíó}}",
    );
  });

  test("tst_2_3_every_key_has_the_placeholders_of_english_and_at_least_140_percent", () => {
    const english = catalogOf("en").texts;
    const pseudo = pseudoCatalog();
    expect(catalogProblems({ en: english, pseudo: pseudo.texts }, "en")).toEqual([]);
    for (const key of textKeys()) {
      expect(literalLength(pseudo.texts[key])).toBeGreaterThanOrEqual(
        Math.ceil(literalLength(english[key]) * 1.4),
      );
    }
    const seconds = { seconds: { count: 1, shown: "1" } };
    expect(formatText(pseudo, "signin.wait", seconds)).toEqual({
      ok: true,
      text: "Ýóú çáñ trý ágáíñ íñ 1 séçóñd.áéíóúáéíóúáé",
    });
  });
});

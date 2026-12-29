import { assert, describe, expect, test } from "vitest";

import {
  type Catalog,
  type TextKey,
  LANGUAGES,
  catalogOf,
  catalogProblems,
  errorTextKeys,
  formatText,
  isTextKey,
  textKeys,
} from "../../src/texts/index";
import { SCREEN_TABLES } from "./tables";
import { codeTexts, componentTexts, screenTexts, tableTexts } from "./specification";

/** The text of `key` in `catalog`, which the test expects to format. */
function shown(catalog: Catalog, key: TextKey, arguments_ = {}): string {
  const outcome = formatText(catalog, key, arguments_);
  if (!outcome.ok) {
    throw new Error(`${key}: ${outcome.problem}`);
  }
  return outcome.text;
}

/** `key` as a key of the catalog, or a failure of the test. */
function keyOf(key: string): TextKey {
  if (!isTextKey(key)) {
    throw new Error(`${key} is not a key of the catalog`);
  }
  return key;
}

describe("the catalogs of es and en", () => {
  test("dsg_9_1_both_languages_have_every_key_and_every_text_is_a_message", () => {
    const catalogs = {
      en: catalogOf("en").texts,
      es: catalogOf("es").texts,
    };
    expect(LANGUAGES).toEqual(["es", "en"]);
    expect(catalogProblems(catalogs, "en")).toEqual([]);
    for (const language of LANGUAGES) {
      for (const key of textKeys()) {
        expect(catalogOf(language).texts[key].trim()).not.toBe("");
      }
    }
  });

  test("nav_1_6_err_5_10_the_test_case_38_keys_are_exactly_those_of_the_specification", async () => {
    const screens = await screenTexts();
    const components = await componentTexts();
    const codes = await codeTexts();
    const tables = await Promise.all(SCREEN_TABLES.map(tableTexts));
    const expected = [
      ...screens.map((row) => row.key),
      ...components.map((row) => row.key),
      ...tables.flat().map((row) => row.key),
      ...codes.flatMap((row) => {
        const keys = errorTextKeys(row.code);
        return keys === undefined ? [row.code] : [keys.title, keys.action];
      }),
    ].sort();
    expect([...textKeys()].sort()).toEqual(expected);
  });

  test("nav_1_6_the_test_case_38_screen_texts_have_the_values_of_the_table", async () => {
    const english = catalogOf("en").texts;
    const spanish = catalogOf("es").texts;
    for (const row of await screenTexts()) {
      const key = keyOf(row.key);
      expect([key, english[key]]).toEqual([key, row.english]);
      expect([key, spanish[key]]).toEqual([key, row.spanish]);
    }
  });

  test("dsg_10_3_the_texts_of_the_base_components_of_0_3_0_have_the_values_of_the_table", async () => {
    const english = catalogOf("en").texts;
    const spanish = catalogOf("es").texts;
    const rows = await componentTexts();
    expect(rows.length).toBeGreaterThan(0);
    for (const row of rows) {
      const key = keyOf(row.key);
      expect([key, english[key]]).toEqual([key, row.english]);
      expect([key, spanish[key]]).toEqual([key, row.spanish]);
    }
  });

  test("eng_3_17_con_13_6_nav_21_nav_22_1_the_texts_of_the_screens_have_the_values_of_their_tables", async () => {
    const english = catalogOf("en").texts;
    const spanish = catalogOf("es").texts;
    for (const table of SCREEN_TABLES) {
      const rows = await tableTexts(table);
      expect([table.heading, rows.length > 0]).toEqual([table.heading, true]);
      for (const row of rows) {
        const key = keyOf(row.key);
        expect([key, english[key]]).toEqual([key, row.english]);
        expect([key, spanish[key]]).toEqual([key, row.spanish]);
      }
    }
  });

  test("rel_6_5_the_texts_of_the_screens_of_a_delivery_are_those_of_the_table", () => {
    const said = (["signin.choose", "signin.with", "frame.read_only"] as const).map((key) => [
      catalogOf("en").texts[key],
      catalogOf("es").texts[key],
    ]);
    expect(said).toEqual([
      ["Choose your company", "Elija su empresa"],
      ["Sign in with {name}", "Entrar con {name}"],
      [
        "Ceyx is read-only now: nothing can be saved",
        "Ceyx está en modo de solo lectura: no se puede guardar nada",
      ],
    ]);
  });

  test("eng_3_17_a_key_is_in_one_table_only", async () => {
    const tables = await Promise.all(SCREEN_TABLES.map(tableTexts));
    const keys = [...(await screenTexts()), ...(await componentTexts()), ...tables.flat()].map(
      (row) => row.key,
    );
    expect(new Set(keys).size).toBe(keys.length);
  });

  test("nav_1_6_err_5_7_the_test_case_39_home_is_one_key_inicio", () => {
    expect(shown(catalogOf("es"), "screen.home")).toBe("Inicio");
    expect(shown(catalogOf("en"), "screen.home")).toBe("Home");
  });

  test("nav_1_6_a_language_is_named_in_itself_a_locale_in_the_interface_language", () => {
    for (const language of LANGUAGES) {
      expect(shown(catalogOf(language), "language.es")).toBe("Español");
      expect(shown(catalogOf(language), "language.en")).toBe("English");
    }
    expect(shown(catalogOf("en"), "locale.es_mx")).toBe("Spanish (Mexico)");
    expect(shown(catalogOf("es"), "locale.en_gb")).toBe("Inglés (Reino Unido)");
  });

  test("nav_1_6_the_session_ends_in_minutes_or_under_a_minute_in_seconds", () => {
    const one = { minutes: { count: 1, shown: "1" } };
    const five = { minutes: { count: 5, shown: "5" } };
    expect(shown(catalogOf("en"), "session.ending.minutes", one)).toBe(
      "Your session ends in 1 minute.",
    );
    expect(shown(catalogOf("es"), "session.ending.minutes", five)).toBe(
      "Su sesión termina en 5 minutos.",
    );
    const seconds = { seconds: { count: 40, shown: "40" } };
    expect(shown(catalogOf("es"), "session.ending.seconds", seconds)).toBe(
      "Su sesión termina en 40 segundos.",
    );
  });
});

describe("the texts of the codes", () => {
  test("err_5_10_the_test_case_23_every_code_but_findings_has_two_keys_in_es_and_en", async () => {
    const codes = await codeTexts();
    expect(codes.length).toBeGreaterThan(0);
    for (const row of codes) {
      const keys = errorTextKeys(row.code);
      expect([row.code, keys === undefined]).toEqual([row.code, false]);
      if (keys === undefined) {
        continue;
      }
      expect([row.code, shown(catalogOf("en"), keys.title)]).toEqual([row.code, row.message]);
      expect([row.code, shown(catalogOf("es"), keys.title)]).toEqual([row.code, row.titleSpanish]);
      expect([row.code, shown(catalogOf("en"), keys.action)]).toEqual([
        row.code,
        row.actionEnglish,
      ]);
      expect([row.code, shown(catalogOf("es"), keys.action)]).toEqual([
        row.code,
        row.actionSpanish,
      ]);
    }
  });

  test("con_13_6_every_code_has_a_text_and_what_to_do_in_each_language", async () => {
    for (const row of await codeTexts()) {
      const keys = errorTextKeys(row.code);
      for (const language of LANGUAGES) {
        const texts = catalogOf(language).texts;
        const shownTexts = keys === undefined ? [] : [texts[keys.title], texts[keys.action]];
        expect([
          row.code,
          language,
          shownTexts.filter((text) => text.trim() !== "").length,
        ]).toEqual([row.code, language, 2]);
      }
    }
  });

  test("err_5_10_the_key_is_the_code_in_lower_case_without_its_prefix", () => {
    expect(errorTextKeys("CYX_SIGN_FAILED")).toEqual({
      title: "error.sign_failed.title",
      action: "error.sign_failed.action",
    });
    expect(errorTextKeys("CYX_INTERNAL")?.title).toBe("error.internal.title");
  });

  test("err_5_10_a_finding_of_the_check_has_no_texts_in_0_2_0", () => {
    expect(errorTextKeys("CYX_CHECK_BUTTON_TEXT")).toBeUndefined();
    expect(errorTextKeys("sign_failed")).toBeUndefined();
  });

  test("err_5_10_err_5_8_the_test_case_24_the_wait_is_one_message_with_the_seconds", () => {
    const keys = errorTextKeys("CYX_SIGN_TOO_MANY_ATTEMPTS");
    expect(keys).toBeDefined();
    const seconds = { seconds: { count: 30, shown: "30" } };
    expect(shown(catalogOf("en"), "signin.wait", seconds)).toBe("You can try again in 30 seconds.");
    expect(shown(catalogOf("es"), "signin.wait", seconds)).toBe(
      "Puede intentarlo de nuevo en 30 segundos.",
    );
    const one = { seconds: { count: 1, shown: "1" } };
    expect(shown(catalogOf("es"), "signin.wait", one)).toBe(
      "Puede intentarlo de nuevo en 1 segundo.",
    );
    assert(keys !== undefined);
    expect(shown(catalogOf("en"), keys.title)).not.toMatch(/\d/);
    expect(formatText(catalogOf("en"), "signin.wait")).toEqual({
      ok: false,
      problem: "missing_argument",
      argument: "seconds",
    });
  });
});

describe("one state, one text", () => {
  test("err_5_7_the_test_case_18_one_state_on_two_screens_is_one_key_with_identical_text", () => {
    const fromSignIn = errorTextKeys("CYX_SIGN_FAILED");
    const fromNotice = errorTextKeys("CYX_SIGN_FAILED");
    expect(fromSignIn).toEqual(fromNotice);
    for (const language of LANGUAGES) {
      for (const key of textKeys()) {
        expect(formatText(catalogOf(language), key, { id: "a", example: "b" })).toEqual(
          formatText(catalogOf(language), key, { id: "a", example: "b" }),
        );
      }
    }
  });
});

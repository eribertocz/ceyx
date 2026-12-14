import { describe, expect, test } from "vitest";

import { initialFormats, initialLanguage } from "../../../src/design_layer";

/** The default list of `formats` locales of DSG-4.12, as capabilities publish it. */
const OFFERED = [
  "es-ES",
  "es-MX",
  "es-AR",
  "es-BO",
  "es-CL",
  "es-CO",
  "es-PE",
  "es-US",
  "en-US",
  "en-GB",
];

describe("language and formats at first sign-in (DSG-4.12, DSG-9.2)", () => {
  test("dsg_4_12_browser_languages_fr_en_gb_es_give_en_and_en_gb_design_system_case_29", () => {
    const browser = ["fr", "en-GB", "es"];
    expect(initialLanguage(browser, "es")).toBe("en");
    expect(initialFormats(browser, OFFERED, "es-ES")).toBe("en-GB");
  });

  test("dsg_4_12_formats_is_the_first_browser_language_found_in_the_list", () => {
    expect(initialFormats(["es", "es-MX", "en-US"], OFFERED, "es-ES")).toBe("es-MX");
    expect(initialFormats(["pt-BR", "en-US", "es-AR"], OFFERED, "es-ES")).toBe("en-US");
  });

  test("dsg_4_12_a_browser_language_matches_the_list_whatever_its_letter_case", () => {
    expect(initialFormats(["en-gb"], OFFERED, "es-ES")).toBe("en-GB");
  });

  test("dsg_4_12_else_the_default_locale_of_the_installation", () => {
    expect(initialFormats(["fr-FR", "de"], OFFERED, "es-BO")).toBe("es-BO");
    expect(initialFormats([], OFFERED, "en-US")).toBe("en-US");
    expect(initialFormats(["en-GB"], ["es-ES"], "es-ES")).toBe("es-ES");
  });

  test("dsg_9_2_language_is_the_first_browser_language_that_is_es_or_en_else_the_default", () => {
    expect(initialLanguage(["es-MX", "en"], "en")).toBe("es");
    expect(initialLanguage(["fr", "de"], "en")).toBe("en");
    expect(initialLanguage([], "es")).toBe("es");
    expect(initialLanguage(["EN-us"], "es")).toBe("en");
    expect(initialLanguage(["est"], "en")).toBe("en");
  });
});

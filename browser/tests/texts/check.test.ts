import { describe, expect, test } from "vitest";

import { catalogProblems } from "../../src/texts/index";

const ENGLISH = {
  "screen.home": "Home",
  "common.request_id": "Request identifier: {id}",
  "signin.wait": "{seconds, plural, one {In # second.} other {In # seconds.}}",
};

const SPANISH = {
  "screen.home": "Inicio",
  "common.request_id": "Identificador de la solicitud: {id}",
  "signin.wait": "{seconds, plural, one {En # segundo.} other {En # segundos.}}",
};

describe("the check of the catalogs against each other", () => {
  test("dsg_9_1_catalogs_with_the_same_keys_and_placeholders_pass", () => {
    expect(catalogProblems({ en: ENGLISH, es: SPANISH }, "en")).toEqual([]);
  });

  test("nav_1_6_dsg_9_1_the_test_case_38_a_key_missing_in_one_language_fails", () => {
    const { "screen.home": _home, ...withoutHome } = SPANISH;
    expect(catalogProblems({ en: ENGLISH, es: withoutHome }, "en")).toEqual([
      { catalog: "es", key: "screen.home", kind: "missing_key" },
    ]);
    const extra = { ...SPANISH, "screen.extra": "Extra" };
    expect(catalogProblems({ en: ENGLISH, es: extra }, "en")).toEqual([
      { catalog: "es", key: "screen.extra", kind: "unknown_key" },
    ]);
  });

  test("dsg_9_1_eng_3_17_a_placeholder_only_in_spanish_fails", () => {
    const placeholder = { ...SPANISH, "screen.home": "Inicio de {name}" };
    expect(catalogProblems({ en: ENGLISH, es: placeholder }, "en")).toEqual([
      { catalog: "es", key: "screen.home", kind: "placeholders_differ" },
    ]);
    const kind = { ...SPANISH, "signin.wait": "En {seconds} segundos." };
    expect(catalogProblems({ en: ENGLISH, es: kind }, "en")).toEqual([
      { catalog: "es", key: "signin.wait", kind: "placeholders_differ" },
    ]);
  });

  test("dsg_9_1_eng_3_17_a_text_outside_the_subset_fails", () => {
    const broken = { ...SPANISH, "common.request_id": "Identificador: {id" };
    expect(catalogProblems({ en: ENGLISH, es: broken }, "en")).toEqual([
      { catalog: "es", key: "common.request_id", kind: "invalid_message" },
    ]);
  });
});

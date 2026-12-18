// The plain logic of the Sign-in screen: the fragment of a failed sign-in read once (CON-43.4,
// service test cases 27 to 29, navigation-sign-in test case 3), the language without a session
// (NAV-6.5, navigation test case 16), the address the button goes to (NAV-13.2, test case 4) and
// what the live region announces (NAV-13.2, NAV-6.9), with the texts of SGN-10.1.
import { describe, expect, test } from "vitest";

import { signInAddress } from "../../../src/shell/signin/address";
import { signInLanguage } from "../../../src/shell/signin/language";
import { noticeOfFragment } from "../../../src/shell/signin/notice";
import { SWITCH_OPTIONS, announcementOf } from "../../../src/shell/signin/screen";
import { catalogOf } from "../../../src/texts";

describe("the fragment of a failed sign-in (CON-43.4, NAV-13.2)", () => {
  test("nav_13_2_could_not_sign_in_keeps_the_request_identifier", () => {
    expect(noticeOfFragment("#signin?code=CYX_SIGN_FAILED&request=r1")).toEqual({
      kind: "could-not-sign-in",
      request: "r1",
    });
  });

  test("nav_13_2_too_many_attempts_keeps_the_seconds_to_wait", () => {
    expect(noticeOfFragment("#signin?code=CYX_SIGN_TOO_MANY_ATTEMPTS&request=r2&retry=3")).toEqual({
      kind: "too-many-attempts",
      seconds: 3,
    });
    expect(noticeOfFragment("#signin?code=CYX_SIGN_TOO_MANY_ATTEMPTS&retry=soon")).toEqual({
      kind: "too-many-attempts",
      seconds: 0,
    });
  });

  test("nav_13_2_no_role_is_its_own_notice", () => {
    expect(noticeOfFragment("#signin?code=CYX_SIGN_NO_ROLE&request=r1")).toEqual({
      kind: "no-role",
    });
  });

  test("nav_13_2_any_other_code_is_could_not_sign_in", () => {
    expect(noticeOfFragment("#signin?code=<script>")).toEqual({ kind: "could-not-sign-in" });
    expect(noticeOfFragment("#signin?code=CYX_SIGN_PROVIDER_UNAVAILABLE&request=r3")).toEqual({
      kind: "could-not-sign-in",
      request: "r3",
    });
  });

  test("nav_13_2_a_fragment_of_another_form_is_ignored", () => {
    for (const fragment of [
      "",
      "#",
      "#signin",
      "#signin?",
      "#signin?request=r1",
      "#other?code=X",
    ]) {
      expect(noticeOfFragment(fragment)).toBeUndefined();
    }
  });
});

describe("the language without a session (NAV-6.5)", () => {
  test("nav_6_5_the_first_browser_language_the_interface_has", () => {
    expect(signInLanguage(["de", "es"], "en")).toBe("es");
    expect(signInLanguage(["en-GB", "es-MX"], "es")).toBe("en");
    expect(signInLanguage(["ES-ar"], "en")).toBe("es");
  });

  test("nav_6_5_else_the_installation_default", () => {
    expect(signInLanguage(["de", "fr"], "es")).toBe("es");
    expect(signInLanguage([], "en")).toBe("en");
  });

  test("nav_13_3_the_switch_offers_each_interface_language_in_its_own_language", () => {
    expect(SWITCH_OPTIONS).toEqual([
      { value: "en", text: "language.en" },
      { value: "es", text: "language.es" },
    ]);
    expect(catalogOf("en").texts["language.es"]).toBe("Español");
    expect(catalogOf("es").texts["language.en"]).toBe("English");
  });
});

describe("the button goes to the provider (NAV-13.2)", () => {
  test("nav_13_2_the_button_goes_to_get_signin_with_the_current_path", () => {
    expect(signInAddress("/")).toBe("/signin?place=%2F");
    expect(signInAddress("/preferences")).toBe("/signin?place=%2Fpreferences");
  });
});

describe("the texts of sign-in (SGN-10.1, ERR-5.5)", () => {
  test("sgn_10_1_each_notice_is_announced_with_its_text", () => {
    const english = catalogOf("en");
    expect(announcementOf(english, { kind: "could-not-sign-in", request: "r1" })).toBe(
      "Could not sign in.",
    );
    expect(announcementOf(english, { kind: "too-many-attempts", seconds: 3 })).toBe(
      "Too many attempts. Try again in a moment.",
    );
    expect(announcementOf(english, { kind: "no-role" })).toBe(
      "You do not have access to Ceyx. Ask your administrator.",
    );
    expect(announcementOf(english, undefined)).toBe("");
  });

  test("sgn_10_1_the_texts_of_the_moments_of_sign_in", () => {
    const texts = catalogOf("en").texts;
    expect(texts["error.sign_failed.action"]).toBe(
      "Try signing in again. If it happens again, ask your administrator.",
    );
    expect(texts["common.retry"]).toBe("Retry");
    expect(texts["common.details"]).toBe("Details");
    expect(texts["signin.help"]).toBe("You will sign in with your company account.");
    expect(catalogOf("es").texts["signin.help"]).toBe(
      "Iniciará sesión con la cuenta de su empresa.",
    );
  });

  test("err_5_5_no_announcement_shows_a_code_or_says_error_alone", () => {
    for (const language of ["en", "es"] as const) {
      const catalog = catalogOf(language);
      for (const notice of [
        { kind: "could-not-sign-in", request: "r1" },
        { kind: "too-many-attempts", seconds: 3 },
        { kind: "no-role" },
      ] as const) {
        const text = announcementOf(catalog, notice);
        expect(text).not.toMatch(/CYX_/u);
        expect(text.trim()).not.toBe(catalog.texts["common.error"]);
      }
    }
  });
});

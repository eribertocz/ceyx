// The logic of the frame, read from its files, so that no component is loaded here: the screens the frame holds (NAV-1.1), the items of the
// person's menu (NAV-1.5), where the bar goes by width (NAV-2.1, NAV-2.3), the logo or the name
// (ADM-10.3) and the notice of an HTTP/1.1 connection (ADM-8.11).
import { describe, expect, test } from "vitest";

import { barPlaceOf, barWidthOf, otherBarWidth } from "../../../src/shell/frame/bars";
import { barBrandOf, brandOf, markDrawing } from "../../../src/shell/frame/brand";
import { connectionOf, navigationProtocol } from "../../../src/shell/frame/connection";
import { HOME_ALONE } from "../../../src/shell/frame/items";
import { personMenuOf, withShortcuts } from "../../../src/shell/frame/menu";
import { placeOf } from "../../../src/shell/frame/place";
import { addressOf } from "../../../src/router";
import { FRAMED_SCREENS, areaOf, screenOf, searchOf } from "../../../src/shell/frame/screens";

describe("the screens of the frame (NAV-1.1, NAV-1.2)", () => {
  test("nav_1_1_the_frame_of_0_3_0_holds_its_screens_and_no_other", () => {
    expect(FRAMED_SCREENS).toEqual([
      "home",
      "search",
      "preferences",
      "folders",
      "trash",
      "administration",
      "activity",
    ]);
  });

  test("nav_1_2_nav_1_7_nav_16_1_each_address_names_one_screen_or_the_notice_not_found", () => {
    const named = [
      ["/", "home"],
      ["/preferences", "preferences"],
      ["/folders", "folders"],
      ["/folders/f_sales", "folders"],
      ["/trash", "trash"],
      ["/admin", "administration"],
      ["/admin/people", "administration"],
      ["/activity", "activity"],
      ["/nothing-here", "not-found"],
      ["/preferences/", "not-found"],
      ["/home", "not-found"],
      ["/d/sales", "not-found"],
      ["/folders/F", "not-found"],
      ["/admin/nothing", "not-found"],
    ];
    expect(named.map(([path = ""]) => [path, screenOf(path)])).toEqual(named);
    expect(screenOf("/", "?search=sales")).toBe("search");
    expect(screenOf("/", "?search=")).toBe("search");
  });

  test("nav_1_2_nav_15_1_an_area_opens_only_when_the_capabilities_hold_it", () => {
    const held = ["library", "health"];
    expect(areaOf(addressOf("/admin"), held)).toBe("library");
    expect(areaOf(addressOf("/admin/health"), held)).toBe("health");
    expect(areaOf(addressOf("/admin/people"), held)).toBeUndefined();
    expect(areaOf(addressOf("/admin"), [])).toBeUndefined();
    expect(areaOf(addressOf("/activity"), held)).toBeUndefined();
  });

  test("nav_17_3_nav_21_4_the_search_text_is_that_of_its_address", () => {
    expect(searchOf(addressOf("/", "?search=stock%20level"))).toBe("stock level");
    expect(searchOf(addressOf("/", "?search="))).toBe("");
    expect(searchOf(addressOf("/"))).toBeUndefined();
    expect(searchOf(addressOf("/folders"))).toBeUndefined();
  });
});

describe("the person's menu (NAV-1.5)", () => {
  const help = "https://help.example.org/start";

  test("nav_1_5_help_comes_after_preferences_and_before_sign_out", () => {
    expect(personMenuOf(help)).toEqual([
      { href: "/preferences", text: "screen.preferences", icon: "settings-2" },
      { href: help, text: "frame.menu.help", icon: "circle-question-mark" },
      { value: "sign-out", text: "frame.menu.sign_out", icon: "log-out", separated: true },
    ]);
  });

  test("nav_1_5_without_a_help_address_help_is_absent", () => {
    expect(personMenuOf(undefined)).toEqual([
      { href: "/preferences", text: "screen.preferences", icon: "settings-2" },
      { value: "sign-out", text: "frame.menu.sign_out", icon: "log-out", separated: true },
    ]);
  });
});

describe("the shortcuts of a screen (NAV-1.5, NAV-10.6)", () => {
  test("nav_1_5_keyboard_shortcuts_stands_before_sign_out_on_a_screen_with_some", () => {
    expect(withShortcuts(personMenuOf(undefined))).toEqual([
      { href: "/preferences", text: "screen.preferences", icon: "settings-2" },
      { value: "shortcuts", text: "frame.menu.shortcuts", icon: "keyboard" },
      { value: "sign-out", text: "frame.menu.sign_out", icon: "log-out", separated: true },
    ]);
  });
});

describe("the bars of 0.2.0 (NAV-2.1, NAV-2.3)", () => {
  test("nav_2_1_from_640_px_the_bar_is_on_the_left", () => {
    expect(barPlaceOf("medium")).toBe("left");
    expect(barPlaceOf("computer")).toBe("left");
    expect(barPlaceOf("wide")).toBe("left");
  });

  test("nav_2_3_under_640_px_the_bar_is_at_the_bottom", () => {
    expect(barPlaceOf("narrow")).toBe("bottom");
  });

  test("nav_2_1_the_control_of_the_left_bar_asks_for_its_other_width", () => {
    expect(otherBarWidth("collapsed")).toBe("expanded");
    expect(otherBarWidth("expanded")).toBe("collapsed");
  });

  test("nav_2_1_nav_2_3_the_bars_of_0_2_0_hold_home_alone_a_link_to_the_root", () => {
    expect(HOME_ALONE).toEqual([{ screen: "home", href: "/", text: "screen.home", icon: "house" }]);
  });

  test("dsg_12_3_from_1024_px_the_bar_is_expanded_at_first_and_collapsed_below", () => {
    expect(barWidthOf("wide", undefined)).toBe("expanded");
    expect(barWidthOf("computer", undefined)).toBe("expanded");
    expect(barWidthOf("medium", undefined)).toBe("collapsed");
    expect(barWidthOf("wide", "collapsed")).toBe("collapsed");
    expect(barWidthOf("medium", "expanded")).toBe("expanded");
  });
});

describe("the logo of the frame (ADM-10.3)", () => {
  const light = `/brand/${"a".repeat(64)}`;
  const dark = `/brand/${"b".repeat(64)}`;

  test("adm_10_3_the_logo_has_the_company_name_as_its_text_alternative", () => {
    expect(brandOf({ name: "Acme", logo_light: light }, "light")).toEqual({
      kind: "logo",
      address: light,
      name: "Acme",
    });
  });

  test("adm_10_3_a_dark_theme_shows_the_dark_logo_or_else_the_light_one", () => {
    const both = { name: "Acme", logo_light: light, logo_dark: dark };
    expect(brandOf(both, "dark")).toMatchObject({ address: dark });
    expect(brandOf(both, "high-contrast-dark")).toMatchObject({ address: dark });
    expect(brandOf(both, "high-contrast-light")).toMatchObject({ address: light });
    expect(brandOf({ logo_light: light }, "dark")).toMatchObject({ address: light });
  });

  test("adm_10_3_a_logo_without_a_name_has_ceyx_as_its_text_alternative", () => {
    expect(brandOf({ logo_light: light }, "light")).toEqual({ kind: "logo", address: light });
  });

  test("adm_10_3_without_a_logo_the_name_is_text_and_without_a_name_ceyx", () => {
    expect(brandOf({ name: "Acme" }, "light")).toEqual({ kind: "name", name: "Acme" });
    expect(brandOf({}, "dark")).toEqual({ kind: "product" });
  });

  test("nav_21_1_the_deep_bar_shows_the_dark_logo_or_the_light_one_on_a_plate", () => {
    const both = { name: "Acme", logo_light: light, logo_dark: dark };
    for (const theme of ["light", "dark"] as const) {
      expect(barBrandOf(both, theme)).toEqual({
        brand: brandOf(both, "dark"),
        isOnPlate: false,
        surface: "deep",
      });
      expect(barBrandOf({ logo_light: light }, theme)).toEqual({
        brand: { kind: "logo", address: light },
        isOnPlate: true,
        surface: "deep",
      });
      expect(barBrandOf({ name: "Acme" }, theme).isOnPlate).toBe(false);
    }
  });

  test("nav_21_1_in_high_contrast_the_bar_shows_the_logo_of_the_theme_without_a_plate", () => {
    const both = { logo_light: light, logo_dark: dark };
    expect(barBrandOf(both, "high-contrast-light")).toEqual({
      brand: { kind: "logo", address: light },
      isOnPlate: false,
      surface: "deep",
    });
    expect(barBrandOf(both, "high-contrast-dark").brand).toMatchObject({ address: dark });
  });
});

describe("the place of the top bar (NAV-21.1)", () => {
  /** The names of the place of `screen`. */
  function names(...given: Parameters<typeof placeOf>): unknown[] {
    return placeOf(...given).map((each) => each.name);
  }

  test("nav_21_1_the_path_of_a_folder_the_area_of_administration_or_the_name_of_the_screen", () => {
    const sales = { name: { content: "Sales" }, href: "/folders/f_sales" };
    expect(names("folders", undefined, [])).toEqual(["screen.folders"]);
    expect(placeOf("folders", undefined, [sales])).toEqual([sales]);
    expect(names("trash", undefined, [])).toEqual(["screen.folders", "screen.trash"]);
    expect(names("administration", undefined, [])).toEqual(["screen.administration"]);
    expect(names("administration", "admin.area.people", [])).toEqual([
      "screen.administration",
      "admin.area.people",
    ]);
    expect(names("home", undefined, [])).toEqual(["screen.home"]);
    expect(names("search", undefined, [])).toEqual(["frame.search"]);
    expect(names("preferences", undefined, [])).toEqual(["screen.preferences"]);
    expect(names("activity", undefined, [])).toEqual(["screen.activity"]);
    expect(names("not-found", undefined, [])).toEqual(["notice.not_found.title"]);
  });
});

describe("an HTTP/1.1 connection (ADM-8.11, administration test case 40)", () => {
  test("adm_8_11_only_http_1_1_or_http_1_0_shows_the_notice", () => {
    expect(connectionOf("http/1.1")).toBe("too-old");
    expect(connectionOf("http/1.0")).toBe("too-old");
  });

  test("adm_8_11_h2_an_empty_or_an_unknown_protocol_shows_no_notice", () => {
    for (const protocol of ["h2", "h3", "", "spdy/3", "HTTP/1.1"]) {
      expect(connectionOf(protocol)).toBe("current");
    }
  });

  test("adm_8_11_the_protocol_is_that_of_the_navigation_of_the_document", () => {
    const navigation = { entryType: "navigation", nextHopProtocol: "http/1.1" };
    const resource = { entryType: "resource", nextHopProtocol: "h2" };
    expect(navigationProtocol([navigation])).toBe("http/1.1");
    expect(navigationProtocol([resource])).toBe("");
    expect(navigationProtocol([])).toBe("");
  });
});

describe("the mark of Ceyx (IDY-1)", () => {
  test("idy_1_2_the_test_case_1_the_small_drawing_under_40_px_and_the_whole_one_from_there", () => {
    expect([16, 24, 39, 40, 64].map(markDrawing)).toEqual([
      "small",
      "small",
      "small",
      "whole",
      "whole",
    ]);
  });

  test("idy_1_5_the_logo_of_the_installation_and_its_name_go_before_that_of_ceyx", () => {
    expect(brandOf({ name: "Acme", logo_light: "/brand/light" }, "light").kind).toBe("logo");
    expect(brandOf({ name: "Acme" }, "light").kind).toBe("name");
    expect(brandOf({}, "light").kind).toBe("product");
  });
});

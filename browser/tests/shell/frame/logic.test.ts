// The logic of the frame, read from its files, so that no component is loaded here: the screens the frame holds (NAV-1.1), the items of the
// person's menu (NAV-1.5), where the bar goes by width (NAV-2.1, NAV-2.3), the logo or the name
// (ADM-10.3) and the notice of an HTTP/1.1 connection (ADM-8.11).
import { describe, expect, test } from "vitest";

import { BAR_ITEMS, barPlaceOf, otherBarWidth } from "../../../src/shell/frame/bars";
import { brandOf } from "../../../src/shell/frame/brand";
import { connectionOf, navigationProtocol } from "../../../src/shell/frame/connection";
import { personMenuOf } from "../../../src/shell/frame/menu";
import { addressOf } from "../../../src/router";
import { FRAMED_SCREENS, areaOf, screenOf, searchOf } from "../../../src/shell/frame/screens";

describe("the screens of the frame (NAV-1.1, NAV-1.2)", () => {
  test("nav_1_1_the_frame_of_0_3_0_holds_its_screens_and_no_other", () => {
    expect(FRAMED_SCREENS).toEqual([
      "home",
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
    expect(screenOf("/", "?search=sales")).toBe("home");
  });

  test("nav_1_2_nav_15_1_an_area_opens_only_when_the_capabilities_hold_it", () => {
    const held = ["library", "health"];
    expect(areaOf(addressOf("/admin"), held)).toBe("library");
    expect(areaOf(addressOf("/admin/health"), held)).toBe("health");
    expect(areaOf(addressOf("/admin/people"), held)).toBeUndefined();
    expect(areaOf(addressOf("/admin"), [])).toBeUndefined();
    expect(areaOf(addressOf("/activity"), held)).toBeUndefined();
  });

  test("nav_17_3_the_search_text_of_home_is_that_of_its_address", () => {
    expect(searchOf(addressOf("/", "?search=stock%20level"))).toBe("stock level");
    expect(searchOf(addressOf("/"))).toBeUndefined();
    expect(searchOf(addressOf("/folders"))).toBeUndefined();
  });
});

describe("the person's menu (NAV-1.5)", () => {
  const help = "https://help.example.org/start";

  test("nav_1_5_help_and_keyboard_shortcuts_come_after_preferences_and_before_sign_out", () => {
    expect(personMenuOf(help)).toEqual([
      { href: "/preferences", text: "screen.preferences" },
      { href: help, text: "frame.menu.help" },
      { value: "shortcuts", text: "frame.menu.shortcuts" },
      { value: "sign-out", text: "frame.menu.sign_out" },
    ]);
  });

  test("nav_1_5_without_a_help_address_help_is_absent_and_keyboard_shortcuts_stays", () => {
    expect(personMenuOf(undefined)).toEqual([
      { href: "/preferences", text: "screen.preferences" },
      { value: "shortcuts", text: "frame.menu.shortcuts" },
      { value: "sign-out", text: "frame.menu.sign_out" },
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
    expect(BAR_ITEMS).toEqual([{ href: "/", text: "screen.home", icon: "house" }]);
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

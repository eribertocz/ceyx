// The addresses of 0.3.0 (NAV-16.1) and of 0.2.0 (NAV-1.7): what each address names, its
// percent-encoding (RFC 3986), and every other address as the notice screen "Not found" (NAV-1.3).
import { describe, expect, test } from "vitest";

import { parseIdentifier, type Identifier } from "../../src/contracts";
import { type Address, type ScreenAddress, addressOf, hrefOf } from "../../src/router";

/** The identifier `text`, which the test expects to be one. */
function id(text: string): Identifier {
  const parsed = parseIdentifier(text);
  if (parsed === undefined) {
    throw new Error(`${text} is not an identifier`);
  }
  return parsed;
}

/** What `href` names, as a plain value to compare. */
function named(href: string): unknown {
  const question = href.indexOf("?");
  const address: Address =
    question < 0 ? addressOf(href) : addressOf(href.slice(0, question), href.slice(question));
  return JSON.parse(
    JSON.stringify(address, (_key, value: unknown) =>
      typeof value === "object" && value !== null && "text" in value && !("screen" in value)
        ? value.text
        : value,
    ),
  );
}

describe("the addresses of 0.3.0 (NAV-16.1)", () => {
  test("nav_16_1_nav_21_4_each_address_of_the_table_names_its_screen", () => {
    expect(named("/?search=sales")).toEqual({ screen: "search", text: "sales" });
    expect(named("/folders")).toEqual({ screen: "folders" });
    expect(named("/folders/f_sales")).toEqual({ screen: "folders", folder: "f_sales" });
    expect(named("/folders/f_sales?item=d_q3")).toEqual({
      screen: "folders",
      folder: "f_sales",
      item: "d_q3",
    });
    expect(named("/trash")).toEqual({ screen: "trash" });
    expect(named("/admin")).toEqual({ screen: "administration" });
    expect(named("/admin/people")).toEqual({ screen: "administration", area: "people" });
    expect(named("/activity")).toEqual({ screen: "activity" });
  });

  test("nav_1_7_the_addresses_of_0_2_0_stay", () => {
    expect(named("/")).toEqual({ screen: "home" });
    expect(named("/preferences")).toEqual({ screen: "preferences" });
  });

  test("nav_16_1_the_search_text_is_percent_encoded_as_rfc_3986_says", () => {
    const address: ScreenAddress = { screen: "search", text: "sales & costs 100%" };
    const href = hrefOf(address);
    expect(href).toBe("/?search=sales%20%26%20costs%20100%25");
    expect(named(href)).toEqual({ screen: "search", text: "sales & costs 100%" });
    expect(named("/?search=caf%C3%A9")).toEqual({ screen: "search", text: "café" });
  });

  test("nav_16_1_the_address_of_a_folder_and_of_a_place", () => {
    expect(hrefOf({ screen: "folders" })).toBe("/folders");
    expect(hrefOf({ screen: "folders", folder: id("f_sales") })).toBe("/folders/f_sales");
    expect(hrefOf({ screen: "folders", folder: id("f_sales"), item: id("d_q3") })).toBe(
      "/folders/f_sales?item=d_q3",
    );
    expect(hrefOf({ screen: "trash" })).toBe("/trash");
    expect(hrefOf({ screen: "administration", area: "health" })).toBe("/admin/health");
    expect(hrefOf({ screen: "activity" })).toBe("/activity");
  });

  test("nav_16_1_nav_17_3_nav_21_4_a_search_text_out_of_its_bounds_opens_home_without_a_search", () => {
    expect(named("/?search=")).toEqual({ screen: "search", text: "" });
    expect(named("/?search=%20sales")).toEqual({ screen: "home" });
    expect(named("/?search=sales%20")).toEqual({ screen: "home" });
    expect(named("/?search=%09sales")).toEqual({ screen: "search", text: "\tsales" });
    expect(named(`/?search=${"a".repeat(201)}`)).toEqual({ screen: "home" });
    expect(named(`/?search=${"a".repeat(200)}`)).toEqual({
      screen: "search",
      text: "a".repeat(200),
    });
  });

  test("nav_16_1_a_parameter_named_twice_or_without_a_value_reads_its_first_value", () => {
    expect(named("/?search=sales&search=costs")).toEqual({ screen: "search", text: "sales" });
    expect(named("/?search")).toEqual({ screen: "search", text: "" });
    expect(named("/folders/f_sales?item")).toEqual({ screen: "not-found" });
    expect(hrefOf({ screen: "home" })).toBe("/");
    expect(hrefOf({ screen: "preferences" })).toBe("/preferences");
    expect(hrefOf({ screen: "administration" })).toBe("/admin");
  });

  test("nav_1_3_nav_1_7_any_other_address_is_the_notice_screen_not_found", () => {
    for (const href of [
      "/nothing-here",
      "/folders/",
      "/folders/F_Sales",
      "/folders/f_sales/more",
      "/folders/f_sales?item=",
      "/folders/f_sales?item=D!",
      "/admin/models",
      "/admin/people/p1",
      "/folders/%E0%A4%A",
      "/trash/f_sales",
      "/activity/today",
      "/preferences/",
      "/?search=%E0%A4%A",
      "folders",
    ]) {
      expect([href, named(href)]).toEqual([href, { screen: "not-found" }]);
    }
  });
});

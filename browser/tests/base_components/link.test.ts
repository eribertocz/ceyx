// @vitest-environment jsdom
// The Link and the link item of the Menu (DSG-10.3, components test cases 7 and 8): a native `a`
// with `href`, named by its text; an address of another origin opens in a new tab with
// `rel="noopener noreferrer"`.
import { cleanup, fireEvent, render } from "@testing-library/svelte";
import { tick } from "svelte";
import { afterEach, describe, expect, test } from "vitest";

import "./resize_observer";
import { Link, elementsOutsideTheCatalog, linkOpening } from "../../src/base_components";
import MenuWithLink from "./MenuWithLink.svelte";

afterEach(() => {
  cleanup();
});

describe("where a link opens (DSG-10.3)", () => {
  const page = "https://ceyx.example.org";

  test("dsg_10_3_an_address_of_the_same_origin_opens_in_the_same_tab", () => {
    for (const address of ["/", "#content", "/preferences?tab=sessions", `${page}/home`]) {
      expect(linkOpening(address, page)).toEqual({ tab: "same" });
    }
  });

  test("dsg_10_3_an_address_of_another_origin_opens_in_a_new_tab_without_opener_or_referrer", () => {
    for (const address of [
      "https://help.example.org/start",
      "http://ceyx.example.org/home",
      "https://ceyx.example.org:8443/home",
      "//other.example.org/",
    ]) {
      expect(linkOpening(address, page)).toEqual({ tab: "new", rel: "noopener noreferrer" });
    }
  });
});

describe("the Link (DSG-10.3, components test case 7)", () => {
  test("dsg_10_3_a_link_is_a_native_a_with_href_named_by_its_text", () => {
    const view = render(Link, { props: { text: "frame.skip_link", href: "#content" } });
    const link = view.getByRole("link", { name: "Skip to content" });
    expect(link.tagName).toBe("A");
    expect(link.getAttribute("href")).toBe("#content");
    expect(link.hasAttribute("target")).toBe(false);
    expect(link.hasAttribute("rel")).toBe(false);
    expect(elementsOutsideTheCatalog(view.container)).toEqual([]);
  });

  test("dsg_10_3_a_link_to_another_origin_opens_in_a_new_tab_with_rel_noopener_noreferrer", () => {
    const view = render(Link, {
      props: { text: "frame.menu.help", href: "https://help.example.org/start" },
    });
    const link = view.getByRole("link", { name: "Help" });
    expect(link.getAttribute("target")).toBe("_blank");
    expect(link.getAttribute("rel")).toBe("noopener noreferrer");
  });
});

describe("the link item of the Menu (DSG-10.3, components test case 8)", () => {
  test("dsg_10_3_a_link_item_of_the_menu_is_a_menuitem_that_is_an_a_with_href", async () => {
    const view = render(MenuWithLink);
    await fireEvent.click(view.getByRole("button", { name: "More" }));
    await tick();
    const help = await view.findByRole("menuitem", { name: "Help", hidden: true });
    expect(help.tagName).toBe("A");
    expect(help.getAttribute("href")).toBe("https://help.example.org/start");
    expect(help.getAttribute("target")).toBe("_blank");
    expect(help.getAttribute("rel")).toBe("noopener noreferrer");
    const shortcuts = await view.findByRole("menuitem", {
      name: "Keyboard shortcuts",
      hidden: true,
    });
    expect(shortcuts.getAttribute("href")).toBe("#shortcuts");
    expect(shortcuts.hasAttribute("target")).toBe(false);
    expect(view.getByRole("menuitem", { name: "Sign out", hidden: true }).tagName).not.toBe("A");
    expect(elementsOutsideTheCatalog(view.container)).toEqual([]);
  });

  test("dsg_10_3_choosing_a_link_item_follows_it_and_acts_on_nothing_else", async () => {
    const view = render(MenuWithLink);
    await fireEvent.click(view.getByRole("button", { name: "More" }));
    await tick();
    const shortcuts = await view.findByRole("menuitem", {
      name: "Keyboard shortcuts",
      hidden: true,
    });
    await fireEvent.click(shortcuts);
    await tick();
    expect(view.getByTestId("followed").textContent).toBe("#shortcuts");
    expect(view.getByTestId("acted").textContent).toBe("");
  });
});

describe("the current Link (NAV-16.2, NAV-15.2)", () => {
  test("nav_16_2_a_link_to_the_screen_shown_has_aria_current_page", () => {
    const view = render(Link, { props: { text: "screen.home", href: "/", current: true } });
    expect(view.getByRole("link", { name: "Home" }).getAttribute("aria-current")).toBe("page");
    cleanup();
    const other = render(Link, { props: { text: "screen.home", href: "/" } });
    expect(other.getByRole("link", { name: "Home" }).getAttribute("aria-current")).toBeNull();
  });
});

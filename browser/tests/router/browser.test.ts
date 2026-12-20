// @vitest-environment jsdom
// The router over the History API of the browser (NAV-1.7, NAV-16.1): a step added and replaced,
// Back heard, and a press on a link of the page read as the router opens it.
import { afterEach, describe, expect, test } from "vitest";

import { Router, browserHistory, linkPressOf, routedHref } from "../../src/router";

afterEach(() => {
  history.replaceState(null, "", "/");
  document.body.replaceChildren();
});

describe("the History API of the browser (NAV-16.1)", () => {
  test("nav_16_1_the_router_adds_and_replaces_steps_of_the_window_and_hears_back", async () => {
    const router = new Router(browserHistory());
    const heard: string[] = [];
    const stop = router.listen((address) => heard.push(address.screen));
    router.open("/folders/f_sales");
    expect(location.pathname).toBe("/folders/f_sales");
    router.replace("/trash");
    expect(router.location).toEqual({ path: "/trash", query: "" });
    const popped = new Promise((resolve) => {
      addEventListener("popstate", resolve, { once: true });
    });
    history.back();
    await popped;
    expect(heard).toEqual(["folders", "trash", "home"]);
    stop();
  });
});

describe("a press on a link of the page (NAV-1.7)", () => {
  test("nav_1_7_a_press_is_read_with_its_link_and_its_keys", () => {
    document.body.innerHTML =
      '<a href="/folders/f_sales"><span>Sales</span></a><a href="/x" target="_blank" download>X</a><p>Text</p>';
    const [sales, other] = [...document.querySelectorAll("a")];
    const span = sales?.querySelector("span");
    const presses: MouseEvent[] = [];
    document.body.addEventListener("click", (event) => {
      presses.push(event);
    });
    span?.click();
    other?.dispatchEvent(new MouseEvent("click", { bubbles: true, ctrlKey: true }));
    document.querySelector("p")?.click();
    const [first, second, third] = presses.map(linkPressOf);
    expect(first === undefined ? undefined : routedHref(first, location.origin)).toBe(
      "/folders/f_sales",
    );
    expect(second?.modified).toBe(true);
    expect(second?.link?.target).toBe("_blank");
    expect(second?.link?.download).toBe(true);
    expect(third?.link).toBeUndefined();
    const fromWindow = linkPressOf(new MouseEvent("click"));
    expect(fromWindow.link).toBeUndefined();
  });
});

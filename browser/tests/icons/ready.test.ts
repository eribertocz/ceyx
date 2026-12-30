// @vitest-environment jsdom
// The icons made ready once the application is drawn (UXQ-5.6): one after another, as a mask asks for
// them, one that fails stopping none, and none after the application is gone.
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";

import { ICON_NAMES, iconAddress, readyIcons, type IconName } from "../../src/icons";

const asked: HTMLImageElement[] = [];
const idle: (() => void)[] = [];

/** The page has nothing to do, once. */
function rest(): void {
  idle.shift()?.();
}

/** Nothing moves on the page. */
function atOnce(next: () => void): void {
  next();
}

beforeEach(() => {
  vi.stubGlobal("requestIdleCallback", (next: () => void) => idle.push(next));
  vi.stubGlobal("Image", function picture() {
    const element = document.createElement("img");
    asked.push(element);
    return element;
  });
});

afterEach(() => {
  asked.length = 0;
  idle.length = 0;
  vi.unstubAllGlobals();
});

describe("the icons made ready (UXQ-5.6)", () => {
  test("uxq_5_6_they_are_read_one_after_another_while_the_page_rests", () => {
    readyIcons(atOnce, ["/one.svg", "/two.svg", "/three.svg"]);
    expect(asked).toHaveLength(0);
    rest();
    expect(asked.map((each) => each.getAttribute("src"))).toEqual(["/one.svg"]);
    expect(asked[0]?.crossOrigin).toBe("anonymous");
    rest();
    expect(asked).toHaveLength(1);
    asked[0]?.dispatchEvent(new Event("load"));
    rest();
    asked[1]?.dispatchEvent(new Event("error"));
    rest();
    asked[2]?.dispatchEvent(new Event("load"));
    rest();
    expect(asked.map((each) => each.getAttribute("src"))).toEqual([
      "/one.svg",
      "/two.svg",
      "/three.svg",
    ]);
  });

  test("uxq_5_3_the_next_one_waits_until_nothing_moves", () => {
    const moving: (() => void)[] = [];
    readyIcons((next) => moving.push(next), ["/one.svg", "/two.svg"]);
    rest();
    asked[0]?.dispatchEvent(new Event("load"));
    rest();
    expect(asked).toHaveLength(1);
    moving.shift()?.();
    rest();
    expect(asked).toHaveLength(2);
  });

  test("uxq_5_6_uxq_6_2_every_icon_is_made_ready_but_those_only_a_figure_draws", () => {
    readyIcons(atOnce);
    rest();
    for (let read = 0; read < ICON_NAMES.length; read += 1) {
      asked.at(-1)?.dispatchEvent(new Event("load"));
      rest();
    }
    const ofFigures: readonly IconName[] = [
      "arrow-down-right",
      "arrow-up-right",
      "circle-minus",
      "funnel",
      "minus",
    ];
    const others = ICON_NAMES.filter((name) => !ofFigures.includes(name));
    const addressOf = (name: IconName): string => new URL(iconAddress(name), location.href).href;
    expect(asked.map((each) => each.src).sort()).toEqual(others.map(addressOf).sort());
  });

  test("uxq_5_3_those_a_press_opens_are_read_before_the_others", () => {
    const opened: readonly IconName[] = ["star", "pin", "pencil", "tag", "folder-input", "trash"];
    readyIcons(atOnce);
    rest();
    while (asked.length < 16) {
      asked.at(-1)?.dispatchEvent(new Event("load"));
      rest();
    }
    const read = asked.map((each) => each.src);
    expect(read).toEqual(expect.arrayContaining(opened.map(iconAddress)));
  });

  test("uxq_5_6_none_is_read_after_the_application_is_gone", () => {
    const stop = readyIcons(atOnce, ["/one.svg", "/two.svg"]);
    rest();
    stop();
    asked[0]?.dispatchEvent(new Event("load"));
    rest();
    expect(asked).toHaveLength(1);
  });
});

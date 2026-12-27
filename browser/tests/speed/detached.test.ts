// What a screen holds after it was left (UXQ-6.2): every element that was in the page, and of the
// pictures of the icons made ready, which never were in it, only a second one of the same icon.
import { expect, test } from "vitest";

import { heldElements, type DetachedNode } from "./detached";

/** The element `nodeName` with the `attributes`. */
function element(nodeName: string, ...attributes: string[]): DetachedNode {
  return { nodeType: 1, nodeName, attributes };
}

/** The picture at `address`. */
function picture(address: string): DetachedNode {
  return element("IMG", "crossorigin", "anonymous", "src", address);
}

const HOST = "https://ceyx.example.invalid";
const CHECK = `${HOST}/assets/check-Bx1_-9aZ.svg`;

test("uxq_6_2_the_picture_of_an_icon_made_ready_never_was_in_the_page", () => {
  const down = picture(`${HOST}/assets/chevron-down-C0ffee12.svg`);
  expect(heldElements([picture(CHECK), down])).toEqual([]);
});

test("uxq_6_2_a_second_picture_of_the_same_icon_is_held", () => {
  expect(heldElements([picture(CHECK), picture(CHECK)])).toEqual([
    `IMG crossorigin anonymous src ${CHECK}`,
  ]);
});

test("uxq_6_2_another_picture_is_held_and_so_is_any_other_element", () => {
  const logo = picture(`${HOST}/logo.svg`);
  const alike = picture(`${HOST}/assets/check.svg`);
  const nodes = [logo, alike, element("IMG"), element("DIV", "class", "row")];
  expect(heldElements(nodes)).toHaveLength(4);
});

test("uxq_6_2_a_template_and_a_text_are_no_element_that_left_the_page", () => {
  expect(heldElements([element("TEMPLATE"), { nodeType: 3, nodeName: "#text" }])).toEqual([]);
});

// @vitest-environment jsdom
// The catalog of base components (DSG-10.1, DSG-10.3) and the check that a screen is drawn only
// with it (components test case 1).
import { cleanup, render } from "@testing-library/svelte";
import { afterEach, describe, expect, test } from "vitest";

import {
  COMPONENTS,
  FEWEST_SEGMENTS,
  MOST_SEGMENTS,
  edgeOfKey,
  edgeOption,
  elementsOutsideTheCatalog,
  segmentedOptions,
  type SegmentedOptions,
} from "../../src/base_components";
import CatalogScreen from "./CatalogScreen.svelte";

afterEach(() => {
  cleanup();
});

describe("the catalog only grows (DSG-10.1)", () => {
  test("dsg_10_1_dsg_10_3_the_components_of_0_2_0_and_0_3_0_are_those_of_their_rows", () => {
    expect(COMPONENTS).toEqual({
      button: "0.2.0",
      "icon-button": "0.2.0",
      link: "0.2.0",
      "segmented-control": "0.2.0",
      "menu-button": "0.2.0",
      menu: "0.2.0",
      select: "0.2.0",
      dialog: "0.2.0",
      tooltip: "0.2.0",
      notice: "0.2.0",
      checkbox: "0.3.0",
      "radio-group": "0.3.0",
      "text-field": "0.3.0",
      "search-field": "0.3.0",
      tree: "0.3.0",
      "list-with-columns": "0.3.0",
      card: "0.3.0",
      breadcrumb: "0.3.0",
      "load-more": "0.3.0",
      "file-chooser": "0.3.0",
    });
  });

  test("dsg_10_1_a_screen_drawn_with_an_element_outside_the_catalog_fails_naming_it", () => {
    const view = render(CatalogScreen, { props: { withStrayElements: true } });
    expect(elementsOutsideTheCatalog(view.container)).toEqual([
      'input[type="text"]',
      'div[role="button"]',
    ]);
  });

  test("dsg_10_1_a_screen_drawn_only_with_the_catalog_passes", () => {
    const view = render(CatalogScreen, { props: { withStrayElements: false } });
    expect(view.getAllByRole("button").length).toBeGreaterThan(0);
    expect(elementsOutsideTheCatalog(view.container)).toEqual([]);
  });
});

describe("a segmented control holds 2 to 5 options (DSG-10.3, components test case 4)", () => {
  const six = ["a", "b", "c", "d", "e", "f"] as const;

  test("dsg_10_3_a_segmented_control_given_6_options_is_refused_when_built", () => {
    // @ts-expect-error -- six options do not build a segmented control (DSG-10.3), which is this test
    const refused: SegmentedOptions<string> = six;
    expect(refused).toHaveLength(6);
    expect(segmentedOptions(six)).toEqual({ ok: false, problem: "two_to_five_options", count: 6 });
    expect(segmentedOptions(["a"])).toEqual({
      ok: false,
      problem: "two_to_five_options",
      count: 1,
    });
  });

  test("dsg_10_3_a_segmented_control_takes_2_to_5_options", () => {
    expect([FEWEST_SEGMENTS, MOST_SEGMENTS]).toEqual([2, 5]);
    for (const count of [2, 3, 4, 5]) {
      const options = six.slice(0, count);
      expect(segmentedOptions(options)).toEqual({ ok: true, options });
    }
  });
});

describe("Home and End in a segmented control (DSG-10.3)", () => {
  test("dsg_10_3_home_and_end_choose_the_first_and_the_last_option_that_can_be_chosen", () => {
    const options = [{ disabled: true }, {}, {}, { disabled: true }];
    expect(edgeOfKey("Home")).toBe("first");
    expect(edgeOfKey("End")).toBe("last");
    expect(edgeOfKey("ArrowLeft")).toBeUndefined();
    expect(edgeOption(options, "first")).toBe(1);
    expect(edgeOption(options, "last")).toBe(2);
    expect(edgeOption([{ disabled: true }], "first")).toBeUndefined();
  });
});

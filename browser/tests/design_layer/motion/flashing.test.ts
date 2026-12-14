import { describe, expect, test } from "vitest";

import { mayFlash, needsPauseControl } from "../../../src/design_layer";

describe("no flashing (DSG-7.4)", () => {
  test("dsg_7_4_a_fourth_flash_within_one_second_is_refused", () => {
    expect(mayFlash([], 0)).toBe(true);
    expect(mayFlash([0], 100)).toBe(true);
    expect(mayFlash([0, 100], 200)).toBe(true);
    expect(mayFlash([0, 100, 200], 300)).toBe(false);
    expect(mayFlash([0, 100, 200], 999)).toBe(false);
  });

  test("dsg_7_4_a_flash_one_second_after_the_third_before_it_is_allowed", () => {
    expect(mayFlash([0, 100, 200], 1000)).toBe(true);
    expect(mayFlash([0, 500, 999], 1000)).toBe(true);
    expect(mayFlash([100, 500, 999], 1000)).toBe(false);
    expect(mayFlash([0, 500, 999], 1500)).toBe(true);
  });

  test("dsg_7_4_the_order_of_the_flashes_before_does_not_matter", () => {
    expect(mayFlash([200, 0, 100], 300)).toBe(false);
    expect(mayFlash([900, -500, 950], 1000)).toBe(true);
  });

  test("dsg_7_4_a_movement_that_starts_by_itself_beside_content_over_5_s_can_be_paused", () => {
    const beside = { startsByItself: true, besideOtherContent: true };
    expect(needsPauseControl({ ...beside, lastsMilliseconds: 5001 })).toBe(true);
    expect(needsPauseControl({ ...beside, lastsMilliseconds: 5000 })).toBe(false);
    expect(
      needsPauseControl({
        startsByItself: false,
        besideOtherContent: true,
        lastsMilliseconds: 9000,
      }),
    ).toBe(false);
    expect(
      needsPauseControl({
        startsByItself: true,
        besideOtherContent: false,
        lastsMilliseconds: 9000,
      }),
    ).toBe(false);
  });
});

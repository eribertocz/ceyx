// @vitest-environment jsdom
// The Segmented control as it is drawn (DSG-10.3): a `radiogroup` of native `radio`, its keys, the
// label that leads to the option chosen, and a drawing that never lays the page out before its frame
// (PRF-3.26).
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { afterEach, describe, expect, test, vi } from "vitest";

import "./resize_observer";
import Segments from "./Segments.svelte";

/** The control, of three options, the second one chosen and the last one not to be chosen now. */
function draw(onChoose: (value: string) => void = () => undefined) {
  return render(Segments, { onChoose });
}

/** The radio named `name`. */
function radio(name: string): HTMLInputElement {
  return screen.getByRole<HTMLInputElement>("radio", { name });
}

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

describe("the segmented control (DSG-10.3)", () => {
  test("dsg_10_3_it_is_a_radiogroup_of_radios_named_by_its_label", () => {
    draw();
    const group = screen.getByRole("radiogroup", { name: "Show as" });
    expect(group.querySelectorAll("input[type='radio']")).toHaveLength(3);
    expect(["List", "Cards", "Open its folder"].map((name) => radio(name).checked)).toEqual([
      false,
      true,
      false,
    ]);
    expect(radio("Open its folder").disabled).toBe(true);
  });

  test("dsg_10_3_a_press_chooses_and_the_radio_has_the_focus", async () => {
    const onChoose = vi.fn<(value: string) => void>();
    draw(onChoose);
    await fireEvent.click(radio("List"));
    expect(onChoose).toHaveBeenCalledExactlyOnceWith("list");
    expect(document.activeElement).toBe(radio("List"));
  });

  test("dsg_10_3_home_and_end_choose_the_first_and_the_last_that_can_be_chosen", async () => {
    const onChoose = vi.fn<(value: string) => void>();
    draw(onChoose);
    await fireEvent.keyDown(radio("Cards"), { key: "Home" });
    expect(document.activeElement).toBe(radio("List"));
    await fireEvent.keyDown(radio("List"), { key: "End" });
    expect(document.activeElement).toBe(radio("Cards"));
    expect(onChoose.mock.calls).toEqual([["list"], ["cards"]]);
  });

  test("dsg_10_3_a_press_of_its_label_gives_the_focus_to_the_option_chosen", async () => {
    draw();
    await fireEvent.click(screen.getByText("Show as"));
    expect(document.activeElement).toBe(radio("Cards"));
  });

  test("prf_3_26_a_change_around_it_that_leaves_its_option_measures_nothing", async () => {
    draw();
    await new Promise((resolve) => requestAnimationFrame(resolve));
    const places = vi.spyOn(HTMLElement.prototype, "getBoundingClientRect");
    await fireEvent.click(screen.getByRole("button", { name: "Change what is around it" }));
    expect(places).not.toHaveBeenCalled();
    await fireEvent.click(radio("List"));
    expect(places).toHaveBeenCalled();
  });

  test("prf_3_26_drawing_it_lays_nothing_out_before_the_frame_that_shows_it", async () => {
    const styles = vi.spyOn(globalThis, "getComputedStyle");
    const places = vi.spyOn(HTMLElement.prototype, "getBoundingClientRect");
    draw();
    expect(styles).not.toHaveBeenCalled();
    expect(places).not.toHaveBeenCalled();
    await vi.waitFor(() => expect(places).toHaveBeenCalled());
  });
});

// @vitest-environment jsdom
// The unit tests of components run in a document (CIN-1.4): this one mounts a component made for
// it, presses it and reads what it draws.
import { cleanup, fireEvent, render } from "@testing-library/svelte";
import { afterEach, describe, expect, test } from "vitest";

import PressCounter from "./PressCounter.svelte";

afterEach(() => {
  cleanup();
});

describe("a Svelte component in the unit tests", () => {
  test("cin_1_4_a_component_is_mounted_pressed_and_redrawn", async () => {
    const view = render(PressCounter, { props: { label: "counter" } });
    const button = view.getByRole("button", { name: "counter" });
    expect(button.textContent).toBe("0");
    await fireEvent.click(button);
    await fireEvent.click(button);
    expect(button.textContent).toBe("2");
  });
});

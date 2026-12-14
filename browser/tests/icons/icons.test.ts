// @vitest-environment jsdom
// The icons (DSG-8.1) at the sizes 16, 20 and 24 of the tokens `icon.<size>`, in the color of the
// text beside them, and never read by a screen reader.
import { cleanup, render } from "@testing-library/svelte";
import { afterEach, describe, expect, test } from "vitest";

import { TOKENS_DOCUMENT } from "../../src/design_layer";
import { ICON_SIZES, Icon } from "../../src/icons";

afterEach(() => {
  cleanup();
});

describe("the icons of the application (DSG-8.1)", () => {
  test("dsg_8_1_the_sizes_are_the_tokens_icon_16_20_and_24", () => {
    expect(ICON_SIZES).toEqual([16, 20, 24]);
    for (const size of ICON_SIZES) {
      expect(TOKENS_DOCUMENT.icon[String(size)]).toEqual({
        $type: "dimension",
        $value: { value: size, unit: "px" },
      });
    }
  });

  test("dsg_8_1_an_icon_is_hidden_from_a_screen_reader_and_drawn_at_its_size", () => {
    const view = render(Icon, { props: { name: "check", size: 16 } });
    const icon = view.container.querySelector("[data-icon='check']");
    expect(icon?.getAttribute("aria-hidden")).toBe("true");
    expect(icon?.getAttribute("data-size")).toBe("16");
    cleanup();
    const usual = render(Icon, { props: { name: "check" } });
    expect(usual.container.querySelector("[data-icon]")?.getAttribute("data-size")).toBe("20");
  });
});

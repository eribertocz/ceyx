// @vitest-environment jsdom
// The icons (DSG-8.1) at the sizes 16, 20 and 24 of the tokens `icon.<size>`, in the color of the
// text beside them, and never read by a screen reader; the icons of the frame (DSG-8.2).
import { cleanup, render } from "@testing-library/svelte";
import { afterEach, describe, expect, test } from "vitest";

import { TOKENS_DOCUMENT } from "../../src/design_layer";
import { ICON_NAMES, ICON_SIZES, Icon, iconAddress } from "../../src/icons";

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

describe("the icons of the frame (DSG-8.2)", () => {
  const frameIcons = ["house", "panel-left-open", "panel-left-close"] as const;

  test("dsg_8_2_home_and_the_control_of_the_left_bar_have_their_lucide_icons", () => {
    expect(ICON_NAMES).toEqual(expect.arrayContaining([...frameIcons]));
  });

  test("dsg_8_2_each_icon_of_the_frame_is_drawn_hidden_from_a_screen_reader", () => {
    for (const name of frameIcons) {
      const view = render(Icon, { props: { name } });
      const icon = view.container.querySelector(`[data-icon='${name}']`);
      expect(icon?.getAttribute("aria-hidden")).toBe("true");
      expect(icon?.getAttribute("style")).toContain(iconAddress(name));
      cleanup();
    }
  });
});

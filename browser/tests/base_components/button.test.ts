// @vitest-environment jsdom
// The Primary and busy Button (DSG-10.5, components test case 9): `text-on-action` on `action`
// with no border; with an icon and an act that leaves the page, busy from the press, with
// `loader-circle` turning in place of its icon, also under reduced motion, `aria-busy`, and one
// act for two presses. The loading state keeps its skeleton (DSG-6.3).
import { cleanup, fireEvent, render } from "@testing-library/svelte";
import { afterEach, describe, expect, test, vi } from "vitest";

import { Button } from "../../src/base_components";
import { ICON_NAMES } from "../../src/icons";
import { fileSystem } from "../contracts/node";

/** The text of the source file `name` of the base components. */
async function sourceOf(name: string): Promise<string> {
  const files = await fileSystem();
  const here = import.meta.url;
  const address = new URL(`../../src/base_components/${name}`, here);
  return new TextDecoder().decode(files.readFileSync(address));
}

afterEach(() => {
  cleanup();
  document.documentElement.removeAttribute("data-motion");
});

/** The declarations of the first rule of `sheet` whose selector starts with `selector`. */
function ruleOf(sheet: string, selector: string): string {
  const start = sheet.indexOf(`${selector}`);
  return start < 0 ? "" : sheet.slice(start, sheet.indexOf("}", start));
}

describe("the Primary emphasis (DSG-10.5)", () => {
  test("dsg_10_5_a_button_is_standard_unless_it_is_primary", () => {
    const standard = render(Button, {
      props: { text: "common.continue", onActivate: vi.fn<() => void>() },
    });
    expect(standard.getByRole("button").dataset["emphasis"]).toBe("standard");
    cleanup();
    const primary = render(Button, {
      props: { text: "signin.button", onActivate: vi.fn<() => void>(), emphasis: "primary" },
    });
    expect(primary.getByRole("button", { name: "Sign in" }).dataset["emphasis"]).toBe("primary");
  });

  test("dsg_10_5_primary_draws_text_on_action_on_action_with_no_border", async () => {
    const controlSheet = await sourceOf("control.css");
    const rule = ruleOf(controlSheet, '.ceyx-control[data-emphasis="primary"]');
    expect(rule).toContain("background-color: var(--color-action);");
    expect(rule).toContain("color: var(--color-text-on-action);");
    expect(rule).toContain("border-color: transparent;");
    const contrast = ruleOf(
      controlSheet,
      '[data-theme^="high-contrast"]\n  .ceyx-control:is([data-emphasis="primary"]',
    );
    expect(contrast).toContain("border-color: var(--color-border-control);");
  });
});

describe("the busy state (DSG-10.5)", () => {
  test("dsg_10_5_pressed_twice_one_act_busy_with_loader_circle_in_place_of_its_icon", async () => {
    const onActivate = vi.fn<() => void>();
    const view = render(Button, {
      props: {
        text: "signin.button",
        onActivate,
        icon: "log-in",
        emphasis: "primary",
        leavesPage: true,
      },
    });
    const button = view.getByRole("button", { name: "Sign in" });
    expect(button.getAttribute("aria-busy")).toBeNull();
    await fireEvent.click(button);
    await fireEvent.click(button);
    expect(onActivate).toHaveBeenCalledTimes(1);
    expect(button.getAttribute("aria-busy")).toBe("true");
    expect(button.hasAttribute("data-busy")).toBe(true);
    expect(button.querySelector('[data-icon="log-in"]')).toBeNull();
    expect(button.querySelector('[data-icon="loader-circle"]')).not.toBeNull();
    expect(button.textContent?.trim()).toBe("Sign in");
  });

  test("dsg_10_5_under_reduced_motion_the_loader_still_turns", async () => {
    document.documentElement.dataset["motion"] = "reduced";
    const view = render(Button, {
      props: {
        text: "signin.button",
        onActivate: vi.fn<() => void>(),
        icon: "log-in",
        leavesPage: true,
      },
    });
    await fireEvent.click(view.getByRole("button"));
    expect(view.getByRole("button").querySelector('[data-icon="loader-circle"]')).not.toBeNull();
    expect(view.container.querySelector(".ceyx-turning")).not.toBeNull();
    const movement = await sourceOf("movement/movement.css");
    expect(movement).toContain("animation: ceyx-turn var(--duration-move) linear infinite;");
    expect(movement).toMatch(
      /\[data-motion="reduced"\] \.ceyx-turning \{\s*animation: ceyx-turn var\(--duration-move\) linear infinite !important;/u,
    );
  });

  test("dsg_10_5_a_button_whose_act_stays_on_the_page_is_never_busy", async () => {
    const onActivate = vi.fn<() => void>();
    const view = render(Button, {
      props: { text: "common.continue", onActivate, icon: "check" },
    });
    await fireEvent.click(view.getByRole("button"));
    await fireEvent.click(view.getByRole("button"));
    expect(onActivate).toHaveBeenCalledTimes(2);
    expect(view.getByRole("button").getAttribute("aria-busy")).toBeNull();
  });

  test("dsg_10_5_busy_is_not_the_skeleton_of_loading", async () => {
    const controlSheet = await sourceOf("control.css");
    const view = render(Button, {
      props: { text: "common.retry", onActivate: vi.fn<() => void>(), status: "loading" },
    });
    const button = view.getByRole("button");
    expect(button.getAttribute("aria-busy")).toBe("true");
    expect(button.hasAttribute("data-busy")).toBe(false);
    expect(controlSheet).toContain('.ceyx-control[aria-busy="true"]:not([data-busy]) {');
  });

  test("dsg_10_5_the_icons_of_the_sign_in_screen_are_copied", () => {
    expect(ICON_NAMES).toEqual(
      expect.arrayContaining(["log-in", "lock", "loader-circle", "clock", "globe"]),
    );
  });
});

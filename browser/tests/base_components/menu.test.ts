// @vitest-environment jsdom
// The Menu button of the menu of an item (NAV-18.4): its icon alone, named by its text; a
// separator before Rename and before Delete; Pin disabled with its reason as its tooltip; and the
// menu opened by the screen, as Shift+F10 or the Menu key on a row asks.
import { cleanup, fireEvent, render } from "@testing-library/svelte";
import { tick } from "svelte";
import { afterEach, describe, expect, test, vi } from "vitest";

import "./resize_observer";
import { REST_DELAY } from "../../src/base_components/timing";
import ItemMenu from "./ItemMenu.svelte";

afterEach(() => {
  vi.useRealTimers();
  cleanup();
});

describe("the menu of an item (NAV-18.4)", () => {
  test("nav_18_4_the_menu_button_is_its_icon_alone_named_by_its_text", () => {
    const view = render(ItemMenu);
    const button = view.getByRole("button", { name: "Actions for Budget review" });
    expect(button.getAttribute("aria-haspopup")).toBe("menu");
    expect(button.querySelector("[data-icon='ellipsis']")).not.toBeNull();
    expect(button.textContent?.trim()).toBe("");
    const tips = view.getAllByRole("tooltip", { hidden: true }).map((tip) => tip.textContent);
    expect(tips.some((tip) => tip?.includes("Actions for Budget review"))).toBe(true);
  });

  test("nav_18_4_a_separator_stands_before_rename_and_before_delete", async () => {
    const view = render(ItemMenu);
    await fireEvent.click(view.getByRole("button", { name: "Open from the row" }));
    await tick();
    const menu = await view.findByRole("menu", { hidden: true });
    const order = [...menu.querySelectorAll("[role='separator'], [role='menuitem']")].map(
      (element) =>
        element.getAttribute("role") === "separator" ? "|" : (element.textContent ?? "").trim(),
    );
    expect(order).toEqual([
      "Add to favorites",
      "Pin to the side bar",
      "|",
      "Rename",
      "|",
      "Move to the trash bin",
    ]);
  });

  test("nav_18_4_with_20_pinned_pin_is_disabled_with_its_reason_as_its_tooltip", async () => {
    const view = render(ItemMenu);
    await fireEvent.click(view.getByRole("button", { name: "Open from the row" }));
    await tick();
    const pin = await view.findByRole("menuitem", { name: "Pin to the side bar", hidden: true });
    expect(pin.getAttribute("aria-disabled")).toBe("true");
    const describedBy = pin.getAttribute("aria-describedby") ?? "";
    expect(document.getElementById(describedBy)?.textContent).toContain(
      "You can pin up to 20 items. Unpin one first.",
    );
  });

  test("uxq_1_4_the_tooltip_of_a_menu_button_does_not_come_over_its_open_menu", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const view = render(ItemMenu);
    const trigger = view.getByRole("button", { name: "Actions for Budget review" });
    const holder = trigger.closest("[data-component='tooltip']") as HTMLElement;
    const tip = (): boolean => !(holder.querySelector("[role='tooltip']") as HTMLElement).hidden;
    const point = async (): Promise<void> => {
      await fireEvent.pointerLeave(holder);
      await fireEvent.pointerEnter(holder);
      await vi.advanceTimersByTimeAsync(REST_DELAY * 2);
    };
    await point();
    expect(tip()).toBe(true);
    await fireEvent.click(view.getByRole("button", { name: "Open from the row" }));
    await vi.waitFor(() => expect(trigger.getAttribute("aria-expanded")).toBe("true"));
    await point();
    expect(tip()).toBe(false);
  });

  test("nav_18_4_the_screen_opens_the_menu_as_shift_f10_on_a_row_does", async () => {
    const view = render(ItemMenu);
    const trigger = view.getByRole("button", { name: "Actions for Budget review" });
    expect(trigger.getAttribute("aria-expanded")).toBe("false");
    await fireEvent.click(view.getByRole("button", { name: "Open from the row" }));
    await tick();
    expect(trigger.getAttribute("aria-expanded")).toBe("true");
  });

  test("dsg_10_3_arrow_down_opens_the_menu_and_another_key_does_not", async () => {
    const view = render(ItemMenu);
    const button = view.getByRole("button", { name: "Actions for Budget review" });
    await fireEvent.keyDown(button, { key: "a" });
    expect(button.getAttribute("aria-expanded")).toBe("false");
    await fireEvent.keyDown(button, { key: "ArrowDown" });
    expect(button.getAttribute("aria-expanded")).toBe("true");
  });

  test("dsg_10_3_a_second_press_closes_the_menu", async () => {
    const view = render(ItemMenu);
    const button = view.getByRole("button", { name: "Actions for Budget review" });
    await fireEvent.pointerDown(button);
    await fireEvent.click(button, { detail: 1 });
    expect(button.getAttribute("aria-expanded")).toBe("true");
    await fireEvent.click(button, { detail: 1 });
    expect(button.getAttribute("aria-expanded")).toBe("false");
  });

  test("prf_3_26_the_entries_are_made_before_the_menu_opens_and_nobody_reaches_them", async () => {
    const view = render(ItemMenu);
    const button = view.getByRole("button", { name: "Actions for Budget review" });
    // A press that goes down makes the menu; it opens when the press ends.
    await fireEvent.pointerDown(button);
    const rename = await view.findByRole("menuitem", { name: "Rename", hidden: true });
    expect(button.getAttribute("aria-expanded")).toBe("false");
    expect(rename.closest("[role='menu']")?.hasAttribute("hidden")).toBe(true);
    expect(view.queryByRole("menuitem", { name: "Rename" })).toBeNull();
  });

  test("uxq_1_3_a_page_nobody_sees_opens_the_menu_without_waiting_for_a_paint", async () => {
    const seen = vi.spyOn(document, "visibilityState", "get").mockReturnValue("hidden");
    const view = render(ItemMenu);
    await fireEvent.click(view.getByRole("button", { name: "Open from the row" }));
    expect(await view.findByRole("menuitem", { name: "Rename", hidden: true })).toBeTruthy();
    seen.mockRestore();
  });
});

// @vitest-environment jsdom
// An identifier for machines (DSG-11.6, components test case 23), the initials of a person
// (NAV-21.11) and the place of a tooltip (DSG-6.1).
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { afterEach, describe, expect, test, vi } from "vitest";

import { Identifier, initialsOf } from "../../src/base_components";
import { shortIdentifier } from "../../src/base_components/catalog/identifier";
import { tooltipPlace } from "../../src/base_components/catalog/tooltip-place";

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

const IDENTITY = `sha256:${"d4".repeat(32)}`;

/** Gives the page a clipboard that keeps what is copied, or refuses it. */
function clipboard(isRefused = false): string[] {
  const copied: string[] = [];
  vi.stubGlobal("navigator", {
    clipboard: {
      writeText: (text: string) => {
        if (isRefused) {
          return Promise.reject(new DOMException("refused", "NotAllowedError"));
        }
        copied.push(text);
        return Promise.resolve();
      },
    },
  });
  return copied;
}

describe("an identifier (DSG-11.6)", () => {
  test("dsg_11_6_the_test_case_23_8_characters_without_an_ellipsis_and_71_copied", async () => {
    vi.useFakeTimers();
    const copied = clipboard();
    render(Identifier, { props: { value: IDENTITY } });
    const shown = document.querySelector(".ceyx-identifier > [aria-hidden]");
    expect(shown?.textContent).toBe("d4d4d4d4");
    expect(screen.getByText(IDENTITY, { selector: ".ceyx-hidden" })).toBeTruthy();
    const button = screen.getByRole("button", { name: `Copy ${IDENTITY}` });
    await fireEvent.click(button);
    await vi.advanceTimersByTimeAsync(0);
    expect(copied).toEqual([IDENTITY]);
    expect(copied[0]).toHaveLength(71);
    expect(button.querySelector("[data-icon='check']")).not.toBeNull();
    await vi.advanceTimersByTimeAsync(2_000);
    expect(button.querySelector("[data-icon='copy']")).not.toBeNull();
  });

  test("dsg_11_6_what_the_browser_refuses_to_copy_is_not_said_to_be_copied", async () => {
    clipboard(true);
    render(Identifier, { props: { value: "r-1" } });
    const button = screen.getByRole("button", { name: "Copy r-1" });
    await fireEvent.click(button);
    await Promise.resolve();
    expect(button.querySelector("[data-icon='check']")).toBeNull();
  });

  test("dsg_11_6_the_first_8_characters_after_the_name_of_the_algorithm", () => {
    expect(shortIdentifier(IDENTITY)).toBe("d4d4d4d4");
    expect(shortIdentifier("0194c3d2-1a2b-7c3d")).toBe("0194c3d2");
    expect(shortIdentifier("r-1")).toBe("r-1");
  });
});

describe("the initials of a person (NAV-14.2, NAV-21.11)", () => {
  test("nav_21_11_the_first_letter_of_the_first_and_of_the_last_word", () => {
    expect(initialsOf("Mariana Rojas")).toBe("MR");
    expect(initialsOf("  ana  maría  ruiz ")).toBe("AR");
    expect(initialsOf("ana@example.invalid")).toBe("A");
    expect(initialsOf("")).toBe("");
  });
});

describe("where a tooltip stands (DSG-6.1)", () => {
  const view = { width: 400, height: 300 };
  const size = { width: 100, height: 20 };

  test("dsg_6_1_under_its_trigger_at_its_start_or_at_its_end", () => {
    const trigger = { left: 150, top: 50, right: 190, bottom: 90 };
    expect(tooltipPlace(trigger, size, view, "start")).toEqual({ left: 150, top: 94 });
    expect(tooltipPlace(trigger, size, view, "end")).toEqual({ left: 90, top: 94 });
    expect(tooltipPlace(trigger, size, view, "beside")).toEqual({ left: 198, top: 60 });
  });

  test("dsg_6_1_over_it_without_room_under_it_and_always_whole_in_the_window", () => {
    const low = { left: 380, top: 260, right: 396, bottom: 290 };
    expect(tooltipPlace(low, size, view, "start")).toEqual({ left: 296, top: 236 });
    const wide = { width: 900, height: 20 };
    expect(tooltipPlace(low, wide, view, "start").left).toBe(4);
  });
});

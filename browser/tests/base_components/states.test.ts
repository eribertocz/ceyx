// @vitest-environment jsdom
// The states every component draws as DSG-6.3 states them, and empty never drawn like error
// (DSG-6.4); the texts of the components come from the catalog (DSG-10.2).
import { cleanup, fireEvent, render } from "@testing-library/svelte";
import { tick } from "svelte";
import { afterEach, describe, expect, test, vi } from "vitest";

import {
  Button,
  EmptyState,
  ErrorState,
  IconButton,
  Notice,
  elementsWithoutAName,
} from "../../src/base_components";
import EmptyInDialog from "./EmptyInDialog.svelte";
import InSpanish from "./InSpanish.svelte";
import NamelessIconButton from "./NamelessIconButton.svelte";

afterEach(() => {
  cleanup();
});

describe("the states of a button (DSG-6.3)", () => {
  test("dsg_6_3_a_pressed_button_acts_and_shows_selection_for_duration_touch", async () => {
    const onActivate = vi.fn<() => void>();
    const view = render(Button, { props: { text: "common.continue", onActivate } });
    const button = view.getByRole("button", { name: "Continue" });
    vi.useFakeTimers();
    await fireEvent.click(button);
    expect(onActivate).toHaveBeenCalledOnce();
    expect(button.hasAttribute("data-pressed")).toBe(true);
    await vi.advanceTimersByTimeAsync(119);
    expect(button.hasAttribute("data-pressed")).toBe(true);
    await vi.advanceTimersByTimeAsync(1);
    expect(button.hasAttribute("data-pressed")).toBe(false);
    vi.useRealTimers();
  });

  test("dsg_6_3_a_disabled_button_has_aria_disabled_no_focus_and_no_action", async () => {
    const onActivate = vi.fn<() => void>();
    const view = render(Button, {
      props: { text: "common.continue", onActivate, status: "disabled" },
    });
    const button = view.getByRole("button", { name: "Continue" });
    expect(button.getAttribute("aria-disabled")).toBe("true");
    button.focus();
    expect(document.activeElement).not.toBe(button);
    await fireEvent.click(button);
    expect(onActivate).not.toHaveBeenCalled();
  });

  test("dsg_6_3_a_loading_button_is_busy_and_does_not_act", async () => {
    const onActivate = vi.fn<() => void>();
    const view = render(Button, {
      props: { text: "common.continue", onActivate, status: "loading" },
    });
    const button = view.getByRole("button", { name: "Continue" });
    expect(button.getAttribute("aria-busy")).toBe("true");
    await fireEvent.click(button);
    expect(onActivate).not.toHaveBeenCalled();
  });
});

describe("empty is never drawn like error (DSG-6.3, DSG-6.4)", () => {
  test("dsg_6_3_empty_shows_no_results_its_cause_and_one_action", async () => {
    const onAction = vi.fn<() => void>();
    const view = render(EmptyState, {
      props: { cause: "notice.not_found.title", action: "notice.go_home", onAction },
    });
    const state = view.container.querySelector("[data-state='empty']");
    expect(state?.textContent).toContain("No results");
    expect(state?.textContent).toContain("This page does not exist.");
    expect(view.getAllByRole("button")).toHaveLength(1);
    await fireEvent.click(view.getByRole("button", { name: "Go to Home" }));
    expect(onAction).toHaveBeenCalledOnce();
  });

  test("dsg_6_3_empty_inside_a_dialog_is_no_results_alone_and_the_close_of_the_dialog_closes_it", async () => {
    const view = render(EmptyInDialog);
    const dialog = await view.findByRole("dialog", { name: "Preferences" });
    const state = dialog.querySelector("[data-state='empty']");
    expect(state?.textContent?.trim()).toBe("No results");
    expect(state?.querySelectorAll("button, a[href]")).toHaveLength(0);
    expect(
      Array.from(dialog.querySelectorAll("button")).map((button) => button.textContent?.trim()),
    ).toEqual(["Close", ""]);
    const [close] = view.getAllByRole("button", { name: "Close" });
    await fireEvent.click(close ?? dialog);
    await tick();
    expect(dialog.getAttribute("data-state")).toBe("closed");
  });

  test("dsg_6_3_error_shows_its_cause_the_request_identifier_and_retry", async () => {
    const onRetry = vi.fn<() => void>();
    const view = render(ErrorState, {
      props: { cause: "notice.not_found.title", requestId: "req-7", onRetry },
    });
    const state = view.container.querySelector("[data-state='error']");
    expect(state?.textContent).toContain("This page does not exist.");
    expect(state?.textContent).toContain("Request identifier: req-7");
    await fireEvent.click(view.getByRole("button", { name: "Retry" }));
    expect(onRetry).toHaveBeenCalledOnce();
  });

  test("nav_18_5_an_error_with_no_answer_shows_no_request_identifier", () => {
    const view = render(ErrorState, {
      props: { cause: "connection.lost", onRetry: () => {} },
    });
    const state = view.container.querySelector("[data-state='error']");
    expect(state?.textContent).toContain("The connection was lost.");
    expect(state?.textContent).not.toContain("Request identifier");
    expect(view.getByRole("button", { name: "Retry" })).toBeTruthy();
  });

  test("nav_19_8_a_notice_with_a_button_shows_it_after_its_message", async () => {
    const onPress = vi.fn<() => void>();
    const view = render(Notice, {
      props: {
        tone: "positive",
        message: { key: "dialog.deleted", arguments: { name: "Budget review" } },
        onClose: () => {},
        action: { kind: "button", text: "dialog.deleted.undo", onPress },
      },
    });
    await fireEvent.click(view.getByRole("button", { name: "Undo" }));
    expect(onPress).toHaveBeenCalledOnce();
  });

  test("nav_20_3_a_notice_with_a_link_shows_it_after_its_message", () => {
    const view = render(Notice, {
      props: {
        tone: "positive",
        message: { key: "trash.recovered", arguments: { name: "Budget review" } },
        onClose: () => {},
        action: { kind: "link", text: "trash.recovered.show", href: "/folders/f_1?item=d_1" },
      },
    });
    expect(view.getByRole("link", { name: "Show it" }).getAttribute("href")).toBe(
      "/folders/f_1?item=d_1",
    );
  });

  test("dsg_6_4_nav_21_16_error_has_its_icon_and_the_word_error_and_empty_has_neither", () => {
    const error = render(ErrorState, {
      props: { cause: "notice.not_found.title", requestId: "req-7", onRetry: () => {} },
    });
    const errorState = error.container.querySelector("[data-state='error']");
    expect(errorState?.textContent).toContain("Error");
    expect(errorState?.querySelector("[data-icon='circle-exclamation-point']")).not.toBeNull();
    cleanup();
    const empty = render(EmptyState, {
      props: { cause: "notice.not_found.title", action: "notice.go_home", onAction: () => {} },
    });
    const emptyState = empty.container.querySelector("[data-state='empty']");
    expect(emptyState?.textContent).not.toContain("Error");
    expect(emptyState?.querySelector("[data-icon='circle-exclamation-point']")).toBeNull();
  });
});

describe("what every component has (DSG-10.2, DSG-8.1, DSG-10.3)", () => {
  test("dsg_10_2_a_component_draws_its_texts_in_the_catalog_of_the_screen", () => {
    const view = render(InSpanish);
    expect(view.getByRole("button", { name: "Continuar" })).toBeDefined();
    expect(view.getByRole("button", { name: "Cerrar" })).toBeDefined();
  });

  test("dsg_8_1_an_icon_button_is_named_by_its_tooltip_and_its_icon_is_not_read", () => {
    const view = render(IconButton, {
      props: { text: "common.close", icon: "x", onActivate: () => {} },
    });
    const button = view.getByRole("button", { name: "Close" });
    expect(button.querySelector("[data-icon='x']")?.getAttribute("aria-hidden")).toBe("true");
    expect(button.textContent?.trim()).toBe("");
  });

  test("dsg_10_3_an_icon_button_without_a_tooltip_text_fails_the_test_it_has_no_name", () => {
    const view = render(NamelessIconButton);
    expect(elementsWithoutAName(view.container)).toEqual(['button[type="button"]']);
  });

  test("dsg_10_3_an_icon_button_with_its_tooltip_text_has_a_name", () => {
    const view = render(IconButton, {
      props: { text: "common.close", icon: "x", onActivate: () => {} },
    });
    expect(elementsWithoutAName(view.container)).toEqual([]);
  });

  test("dsg_10_3_a_negative_notice_shows_the_word_error_and_escape_closes_it_after_its_tooltip", async () => {
    const onClose = vi.fn<() => void>();
    const view = render(Notice, {
      props: { tone: "negative", message: "notice.not_found.title", onClose },
    });
    const notice = view.container.querySelector("[data-component='notice']");
    expect(notice?.textContent).toContain("Error");
    expect(notice?.querySelector("[data-icon='circle-exclamation-point']")).not.toBeNull();
    const close = view.getByRole("button", { name: "Close" });
    vi.useFakeTimers();
    close.focus();
    await vi.advanceTimersByTimeAsync(300);
    await tick();
    expect(view.getByRole("tooltip").hidden).toBe(false);
    await fireEvent.keyDown(close, { key: "Escape" });
    expect(view.getByRole("tooltip", { hidden: true }).hidden).toBe(true);
    expect(onClose).not.toHaveBeenCalled();
    await fireEvent.keyDown(close, { key: "Escape" });
    expect(onClose).toHaveBeenCalledOnce();
    vi.useRealTimers();
  });

  test("dsg_10_3_positive_and_warning_notices_differ_by_their_icon_not_by_a_word", () => {
    for (const [tone, icon] of [
      ["positive", "circle-check"],
      ["warning", "triangle-exclamation-point"],
    ] as const) {
      const view = render(Notice, {
        props: { tone, message: "notice.not_found.title", onClose: () => {} },
      });
      const notice = view.container.querySelector("[data-component='notice']");
      expect(notice?.querySelector(`[data-icon='${icon}']`)).not.toBeNull();
      expect(notice?.textContent).not.toContain("Error");
      cleanup();
    }
  });
});

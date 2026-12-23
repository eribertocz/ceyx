// @vitest-environment jsdom
// The form components of 0.3.0 (DSG-10.3): Checkbox, Radio group, Text field and Search field,
// each with the role, name, keys and states of its row (components test cases 10 and 17).
import { cleanup, fireEvent, render } from "@testing-library/svelte";
import { tick } from "svelte";
import { afterEach, describe, expect, test, vi } from "vitest";

import {
  Checkbox,
  RadioGroup,
  SearchField,
  TextField,
  characterCount,
  limitIsSaid,
} from "../../src/base_components";

afterEach(() => {
  cleanup();
});

describe("the Checkbox (DSG-10.3)", () => {
  test("dsg_10_3_a_checkbox_is_named_by_its_label_and_space_turns_it", async () => {
    const onChange = vi.fn<(checked: boolean) => void>();
    const view = render(Checkbox, {
      props: { label: "preferences.high_contrast", checked: false, onChange },
    });
    const box = view.getByRole("checkbox", { name: "High contrast" });
    expect(box.getAttribute("type")).toBe("checkbox");
    await fireEvent.click(box);
    expect(onChange).toHaveBeenCalledWith(true);
  });

  test("dsg_10_3_a_chosen_checkbox_shows_a_check_mark", () => {
    const view = render(Checkbox, {
      props: {
        label: "preferences.high_contrast",
        checked: true,
        onChange: vi.fn<(checked: boolean) => void>(),
      },
    });
    const box = view.getByRole("checkbox", { name: "High contrast" });
    expect(box).toHaveProperty("checked", true);
    expect(view.container.querySelector("[data-icon='check']")).not.toBeNull();
  });

  test("dsg_10_3_a_checkbox_in_a_tree_can_be_mixed", () => {
    const view = render(Checkbox, {
      props: {
        label: "preferences.high_contrast",
        checked: "mixed",
        onChange: vi.fn<(checked: boolean) => void>(),
      },
    });
    const box = view.getByRole("checkbox", { name: "High contrast" });
    expect(box).toHaveProperty("indeterminate", true);
    expect(view.container.querySelector("[data-icon='check']")).toBeNull();
  });

  test("dsg_10_3_a_disabled_checkbox_has_aria_disabled_and_does_not_turn", async () => {
    const onChange = vi.fn<(checked: boolean) => void>();
    const view = render(Checkbox, {
      props: { label: "preferences.high_contrast", checked: false, onChange, disabled: true },
    });
    const box = view.getByRole("checkbox", { name: "High contrast" });
    expect(box.getAttribute("aria-disabled")).toBe("true");
    expect(box).toHaveProperty("disabled", true);
    await fireEvent.click(box);
    expect(onChange).not.toHaveBeenCalled();
  });
});

describe("the Radio group (DSG-10.3)", () => {
  const options = [
    { value: "on", text: "preferences.on", sentence: "preferences.high_contrast.hint" },
    { value: "off", text: "preferences.off", sentence: "preferences.reduced_motion.hint" },
    {
      value: "system",
      text: "preferences.as_system",
      sentence: "preferences.density.hint",
      disabled: true,
    },
  ] as const;

  test("dsg_10_3_a_radio_group_is_named_by_its_label_and_each_option_by_its_text", () => {
    const view = render(RadioGroup, {
      props: {
        label: "preferences.theme",
        options,
        value: "on",
        onChoose: vi.fn<(value: string) => void>(),
      },
    });
    const group = view.getByRole("radiogroup", { name: "Theme" });
    const radios = Array.from(group.querySelectorAll("input[type='radio']"));
    expect(radios).toHaveLength(3);
    const on = view.getByRole("radio", { name: "On" });
    expect(on).toHaveProperty("checked", true);
    const sentence = on.getAttribute("aria-describedby") ?? "";
    expect(document.getElementById(sentence)?.textContent?.trim()).toBe(
      "Stronger text and borders, for easier reading.",
    );
  });

  test("dsg_10_3_choosing_an_option_of_a_radio_group_chooses_its_value", async () => {
    const onChoose = vi.fn<(value: string) => void>();
    const view = render(RadioGroup, {
      props: { label: "preferences.theme", options, value: "on", onChoose },
    });
    await fireEvent.click(view.getByRole("radio", { name: "Off" }));
    expect(onChoose).toHaveBeenCalledWith("off");
  });

  test("dsg_10_3_a_disabled_option_of_a_radio_group_cannot_be_chosen", () => {
    const view = render(RadioGroup, {
      props: {
        label: "preferences.theme",
        options,
        value: "on",
        onChoose: vi.fn<(value: string) => void>(),
      },
    });
    const system = view.getByRole("radio", { name: "As the system" });
    expect(system.getAttribute("aria-disabled")).toBe("true");
    expect(system).toHaveProperty("disabled", true);
  });
});

describe("the Text field (DSG-10.3)", () => {
  test("dsg_10_3_a_text_field_is_a_native_input_named_by_its_joined_label", async () => {
    const onInput = vi.fn<(value: string) => void>();
    const view = render(TextField, {
      props: { label: "preferences.language", value: "", onInput },
    });
    const field = view.getByRole("textbox", { name: "Language" });
    expect(field.tagName).toBe("INPUT");
    await fireEvent.input(field, { target: { value: "Ventas" } });
    expect(onInput).toHaveBeenCalledWith("Ventas");
  });

  test("dsg_10_3_the_test_case_17_the_limit_is_said_once_90_percent_is_reached", () => {
    expect(limitIsSaid(179, 200)).toBe(false);
    expect(limitIsSaid(180, 200)).toBe(true);
    expect(characterCount("ñandú")).toBe(5);
    const view = render(TextField, {
      props: {
        label: "preferences.language",
        value: "a".repeat(181),
        onInput: vi.fn<(value: string) => void>(),
        limit: 200,
      },
    });
    const field = view.getByRole("textbox", { name: "Language" });
    expect(view.getByText("181 of 200 characters")).toBeTruthy();
    expect(field.getAttribute("aria-describedby")).toContain("limit");
    expect(field.getAttribute("maxlength")).toBe("200");
  });

  test("dsg_10_3_under_90_percent_the_limit_is_not_said", () => {
    const view = render(TextField, {
      props: {
        label: "preferences.language",
        value: "a".repeat(179),
        onInput: vi.fn<(value: string) => void>(),
        limit: 200,
      },
    });
    expect(view.queryByText(/of 200 characters/)).toBeNull();
  });

  test("dsg_10_3_dsg_6_4_an_error_says_what_to_change_with_the_word_error", () => {
    const view = render(TextField, {
      props: {
        label: "preferences.language",
        value: "x",
        onInput: vi.fn<(value: string) => void>(),
        error: "component.file.too_large",
      },
    });
    const field = view.getByRole("textbox", { name: "Language" });
    expect(field.getAttribute("aria-invalid")).toBe("true");
    const error = view.container.querySelector(".ceyx-field-error");
    expect(error?.textContent).toContain("Error");
    expect(error?.querySelector("[data-icon='circle-exclamation-point']")).not.toBeNull();
    expect(field.getAttribute("aria-describedby")).toContain(error?.id ?? "none");
  });

  test("dsg_10_3_a_text_field_can_be_read_only_or_disabled", () => {
    const readOnly = render(TextField, {
      props: {
        label: "preferences.language",
        value: "x",
        onInput: vi.fn<(value: string) => void>(),
        status: "read-only",
      },
    });
    expect(readOnly.getByRole("textbox")).toHaveProperty("readOnly", true);
    cleanup();
    const disabled = render(TextField, {
      props: {
        label: "preferences.language",
        value: "x",
        onInput: vi.fn<(value: string) => void>(),
        status: "disabled",
      },
    });
    const field = disabled.getByRole("textbox");
    expect(field).toHaveProperty("disabled", true);
    expect(field.getAttribute("aria-disabled")).toBe("true");
  });
});

describe("the Search field (DSG-10.3)", () => {
  test("dsg_10_3_a_search_field_is_a_searchbox_inside_a_search_landmark", () => {
    const view = render(SearchField, {
      props: { label: "frame.more", onSearch: vi.fn<(text: string) => void>() },
    });
    const box = view.getByRole("searchbox", { name: "More" });
    expect(box.closest("[role='search']")).not.toBeNull();
    expect(view.container.querySelector("[data-icon='search']")).not.toBeNull();
  });

  test("dsg_10_3_the_test_case_10_one_search_on_enter_escape_clears_then_leaves", async () => {
    const onSearch = vi.fn<(text: string) => void>();
    const view = render(SearchField, { props: { label: "frame.more", onSearch } });
    const box = view.getByRole("searchbox", { name: "More" });
    box.focus();
    for (const letter of "venta") {
      await fireEvent.input(box, {
        target: { value: `${(box as HTMLInputElement).value}${letter}` },
      });
    }
    expect(onSearch).not.toHaveBeenCalled();
    await fireEvent.keyDown(box, { key: "Enter" });
    expect(onSearch).toHaveBeenCalledOnce();
    expect(onSearch).toHaveBeenCalledWith("venta");
    await fireEvent.keyDown(box, { key: "Escape" });
    await tick();
    expect(box).toHaveProperty("value", "");
    expect(document.activeElement).toBe(box);
    await fireEvent.keyDown(box, { key: "Escape" });
    expect(document.activeElement).not.toBe(box);
    expect(onSearch).toHaveBeenCalledOnce();
  });

  test("nav_17_3_the_field_holds_the_text_of_the_search_shown", () => {
    const view = render(SearchField, {
      props: { label: "search.label", onSearch: vi.fn<(text: string) => void>(), value: "sales" },
    });
    expect(view.getByRole("searchbox", { name: "Search the library" })).toHaveProperty(
      "value",
      "sales",
    );
  });

  test("nav_17_3_escape_clears_the_field_and_tells_the_screen", async () => {
    const onClear = vi.fn<() => void>();
    const view = render(SearchField, {
      props: {
        label: "search.label",
        onSearch: vi.fn<(text: string) => void>(),
        value: "sales",
        onClear,
      },
    });
    const box = view.getByRole("searchbox", { name: "Search the library" });
    box.focus();
    await fireEvent.keyDown(box, { key: "Escape" });
    await tick();
    expect(box).toHaveProperty("value", "");
    expect(onClear).toHaveBeenCalledOnce();
    await fireEvent.keyDown(box, { key: "Escape" });
    expect(onClear).toHaveBeenCalledOnce();
  });

  test("dsg_10_3_a_loading_search_field_is_busy_and_enter_searches_nothing_more", async () => {
    const onSearch = vi.fn<(text: string) => void>();
    const view = render(SearchField, { props: { label: "frame.more", onSearch, loading: true } });
    const box = view.getByRole("searchbox", { name: "More" });
    expect(box.getAttribute("aria-busy")).toBe("true");
    await fireEvent.keyDown(box, { key: "Enter" });
    expect(onSearch).not.toHaveBeenCalled();
  });
});

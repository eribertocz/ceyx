// @vitest-environment jsdom
// The File chooser (DSG-10.3): one file to send, chosen through the picker or dropped; its kinds,
// its largest size, the size of a file in decimal units, and its two errors (components test case
// 14, "The texts of the base components of 0.3.0").
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { tick } from "svelte";
import { afterEach, describe, expect, test } from "vitest";

import { fileChoice, sizeText } from "../../src/base_components";
import ChosenFile from "./ChosenFile.svelte";

afterEach(() => {
  cleanup();
});

/** A file named `name` of `size` bytes. */
function fileOf(name: string, size: number): File {
  return new File([new Uint8Array(size)], name);
}

/** Drop `file` on the chooser of `view`. */
async function drop(file: File): Promise<void> {
  const group = screen.getByRole("group", { name: "Language" });
  await fireEvent.drop(group, { dataTransfer: { files: [file] } });
  await tick();
}

describe("the size of a file (DSG-10.3)", () => {
  test("dsg_10_3_a_size_is_in_the_largest_decimal_unit_that_keeps_it_at_1_or_more", () => {
    expect(sizeText(5_000_000, "en-US")).toBe("5 MB");
    expect(sizeText(1_250_000, "es-ES")).toBe("1,3 MB");
    expect(sizeText(999_999, "en-US")).toBe("1,000 kB");
    expect(sizeText(2_000, "en-US")).toBe("2 kB");
    expect(sizeText(1_500_000_000, "en-US")).toBe("1.5 GB");
    expect(sizeText(300, "en-US")).toBe("0.3 kB");
  });

  test("dsg_10_3_a_file_of_another_kind_or_too_large_is_refused_kind_first", () => {
    const rule = { endings: [".zip"], largestBytes: 10 };
    expect(fileChoice({ name: "a.ZIP", size: 10 }, rule)).toEqual({ ok: true });
    expect(fileChoice({ name: "a.csv", size: 99 }, rule)).toEqual({
      ok: false,
      problem: "wrong_kind",
    });
    expect(fileChoice({ name: "a.zip", size: 11 }, rule)).toEqual({
      ok: false,
      problem: "too_large",
    });
  });
});

describe("the File chooser (DSG-10.3)", () => {
  test("dsg_10_3_a_file_chooser_names_its_kinds_and_largest_size_and_opens_the_picker", async () => {
    const view = render(ChosenFile);
    const group = view.getByRole("group", { name: "Language" });
    expect(group.textContent).toContain("ZIP, up to 5 MB");
    expect(group.textContent).toContain("or drop it here");
    const input = group.querySelector<HTMLInputElement>("input[type='file']");
    expect(input?.hidden).toBe(true);
    expect(input?.accept).toBe(".zip");
    let opened = 0;
    input?.addEventListener("click", () => (opened += 1));
    await fireEvent.click(view.getByRole("button", { name: "Choose a file" }));
    expect(opened).toBe(1);
  });

  test("dsg_10_3_the_test_case_14_a_file_dropped_then_removed_through_the_keyboard", async () => {
    const view = render(ChosenFile);
    await drop(fileOf("sales.zip", 2_000));
    const group = view.getByRole("group", { name: "Language" });
    expect(group.textContent).toContain("sales.zip");
    expect(group.textContent).toContain("2 kB");
    const remove = view.getByRole("button", { name: "Remove sales.zip" });
    expect(remove.querySelector("[data-icon='x']")).not.toBeNull();
    remove.focus();
    await fireEvent.click(remove);
    await tick();
    expect(group.textContent).not.toContain("sales.zip");
    expect(document.activeElement).toBe(view.getByRole("button", { name: "Choose a file" }));
  });

  test("dsg_5_8_the_focus_goes_on_from_the_button_that_takes_the_place_of_the_one_pressed", async () => {
    const view = render(ChosenFile);
    view.getByRole("button", { name: "Choose a file" }).focus();
    await drop(fileOf("sales.zip", 2_000));
    expect(document.activeElement).toBe(view.getByRole("button", { name: "Remove sales.zip" }));
    cleanup();
    render(ChosenFile);
    await drop(fileOf("sales.zip", 2_000));
    expect(document.activeElement).toBe(document.body);
  });

  test("dsg_10_3_the_test_case_14_a_file_of_a_kind_not_accepted_names_the_kinds", async () => {
    const view = render(ChosenFile);
    await drop(fileOf("sales.csv", 10));
    const group = view.getByRole("group", { name: "Language" });
    expect(group.textContent).not.toContain("sales.csv");
    const error = group.querySelector(".ceyx-field-error");
    expect(error?.textContent).toContain("Error");
    expect(error?.textContent).toContain("This kind of file cannot be used. Use ZIP, up to 5 MB.");
    expect(group.getAttribute("aria-describedby")).toContain(error?.id ?? "none");
  });

  test("dsg_10_3_a_file_larger_than_the_largest_size_is_not_chosen", async () => {
    const view = render(ChosenFile);
    await drop(fileOf("sales.zip", 5_000_001));
    const group = view.getByRole("group", { name: "Language" });
    expect(group.textContent).not.toContain("sales.zip");
    expect(group.textContent).toContain("This file is larger than 5 MB.");
  });

  test("dsg_10_3_a_disabled_file_chooser_takes_no_file", async () => {
    const view = render(ChosenFile, { props: { disabled: true } });
    expect(view.getByRole("button", { name: "Choose a file" }).getAttribute("aria-disabled")).toBe(
      "true",
    );
    await drop(fileOf("sales.zip", 10));
    expect(view.getByRole("group", { name: "Language" }).textContent).not.toContain("sales.zip");
  });
});

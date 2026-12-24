// @vitest-environment jsdom
// What is typed in a dialog of an item (UXQ-1.6, UXQ-1.9): Enter does what the field is for, a tag
// typed and not added is saved with the others, and a group typed and not added keeps the act from
// going without it.
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, describe, expect, test, vi } from "vitest";

import "../base_components/resize_observer";
import FolderView from "../../src/administration/folders/FolderView.svelte";
import { VisitView } from "../../src/administration/folders/visit.svelte";
import { ServerCalls } from "../../src/server_client/calls/index";
import { Library, entry, folder } from "./library";
import { TestPorts, id } from "./ports.svelte";

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

/** Draws the folder Sales, with the folder North and the dashboard Budget review in it. */
async function drawSales(): Promise<Library> {
  const library = new Library(
    [
      folder("f_sales", "Sales", ["view", "folders", "create", "organize"]),
      folder("f_north", "North", ["view", "organize", "grant"], {
        parent: "f_sales",
        grants: [{ group: "north", level: "edit" }],
        effective: [{ group: "north", level: "edit", from: "f_north" }],
      }),
    ],
    [entry("d_budget", "Budget review", "f_sales", ["view", "organize"], { tags: ["budget"] })],
  );
  const called = await new ServerCalls(library.ports()).library().folder(id("f_sales"), "act");
  if (called.kind !== "document") {
    throw new Error("the folder was not read");
  }
  render(FolderView, {
    props: { ports: new TestPorts(library).ports, folder: called.value, visit: new VisitView() },
  });
  return library;
}

/** Opens the dialog of `act` of the item `name`. */
async function openDialog(name: string, act: string): Promise<HTMLElement> {
  await screen.findByText(name, { selector: "a, span" });
  await fireEvent.click(screen.getByRole("button", { name: `Actions for ${name}` }));
  await fireEvent.click(await screen.findByRole("menuitem", { name: act }));
  return screen.findByRole("dialog");
}

/** Types `value` in the field `name` of `dialog`, and gives the field. */
async function type(dialog: HTMLElement, name: RegExp, value: string): Promise<HTMLElement> {
  const field = within(dialog).getByRole("textbox", { name });
  await fireEvent.input(field, { target: { value } });
  return field;
}

describe("what is typed in a dialog (UXQ-1.6, UXQ-1.9)", () => {
  test("uxq_1_9_enter_in_the_name_renames_once_and_without_a_name_does_nothing", async () => {
    const library = await drawSales();
    const dialog = await openDialog("Budget review", "Rename");
    const field = await type(dialog, /Name/, " ");
    await fireEvent.keyDown(field, { key: "Enter" });
    expect(library.sent("POST", "/entries/d_budget/acts")).toEqual([]);
    await type(dialog, /Name/, "Budget 2027");
    await fireEvent.keyDown(field, { key: "Enter", isComposing: true });
    expect(library.sent("POST", "/entries/d_budget/acts")).toEqual([]);
    await fireEvent.keyDown(field, { key: "Enter" });
    await fireEvent.keyDown(field, { key: "Enter" });
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(library.sent("POST", "/entries/d_budget/acts")).toHaveLength(1);
  });

  test("uxq_1_9_enter_adds_the_tag_typed", async () => {
    await drawSales();
    const dialog = await openDialog("Budget review", "Tags");
    const field = await type(dialog, /New tag/, "costs");
    await fireEvent.keyDown(field, { key: "Enter" });
    expect(within(dialog).getByText("costs")).toBeTruthy();
    expect(field).toHaveProperty("value", "");
  });

  test("uxq_1_6_a_tag_typed_and_not_added_is_saved_with_the_others", async () => {
    const library = await drawSales();
    const dialog = await openDialog("Budget review", "Tags");
    await type(dialog, /New tag/, "costs");
    await fireEvent.click(within(dialog).getByRole("button", { name: "Save the tags" }));
    await waitFor(() =>
      expect(library.sent("POST", "/entries/d_budget/acts")[0]?.body["tags"]).toEqual([
        "budget",
        "costs",
      ]),
    );
  });

  test("uxq_1_2_what_changes_scrolls_in_its_place_and_the_keyboard_reaches_it", async () => {
    vi.spyOn(HTMLElement.prototype, "scrollHeight", "get").mockReturnValue(400);
    vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(192);
    await drawSales();
    const dialog = await openDialog("North", "Who can view, edit and manage");
    const field = await type(dialog, /Group/, "finance");
    await fireEvent.keyDown(field, { key: "Enter" });
    const said = await within(dialog).findByText("No one gains or loses access.");
    expect(said.closest(".preview")?.getAttribute("tabindex")).toBe("0");
  });

  test("uxq_1_6_access_is_not_applied_while_a_group_is_typed_and_not_added", async () => {
    await drawSales();
    const dialog = await openDialog("North", "Who can view, edit and manage");
    const field = await type(dialog, /Group/, "finance");
    await fireEvent.keyDown(field, { key: "Enter" });
    const apply = within(dialog).getByRole("button", { name: "Apply the change" });
    await waitFor(() => expect(apply.getAttribute("aria-disabled")).not.toBe("true"));
    await type(dialog, /Group/, "legal");
    expect(apply.getAttribute("aria-disabled")).toBe("true");
  });
});

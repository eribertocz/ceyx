// @vitest-environment jsdom
// The Trash bin (NAV-20): its two sections, where each item was, its dates, recovering a row and
// a folder with its entries, the one line of an empty trash bin, and a refused recovery.
import { cleanup, fireEvent, render, waitFor, within } from "@testing-library/svelte";
import { afterEach, describe, expect, test } from "vitest";

import { noticeDeleted } from "../../src/administration/folders/done";
import TrashView from "../../src/administration/folders/TrashView.svelte";
import { Library, entry, errorAnswer, folder } from "./library";
import { TestPorts, english, id } from "./ports.svelte";

afterEach(() => {
  cleanup();
});

/** The trash state of an item deleted from `from`, with `withFolder` when given. */
function trashed(from: string | undefined, withFolder?: string) {
  return {
    trash: {
      since: "2026-12-10T09:00:00Z",
      until: "2027-01-09T09:00:00Z",
      ...(from === undefined ? {} : { from }),
      ...(withFolder === undefined ? {} : { with: withFolder }),
    },
  };
}

/** The test case 19: a folder deleted with 3 entries, and one entry deleted alone. */
function withDeleted(): Library {
  const may = ["view", "delete"];
  return new Library(
    [
      folder("f_sales", "Sales", ["view"]),
      folder("f_old", "Old reports", may, { parent: "f_sales", ...trashed("f_sales") }),
    ],
    [
      entry("d_one", "One", "f_old", may, trashed("f_old", "f_old")),
      entry("d_two", "Two", "f_old", may, trashed("f_old", "f_old")),
      entry("d_three", "Three", "f_old", may, trashed("f_old", "f_old")),
      entry("d_alone", "Alone", "f_sales", may, trashed("f_sales")),
    ],
  );
}

/** Draws the Trash bin `width` px wide. */
function drawAt(library: Library, width = 1440) {
  globalThis.innerWidth = width;
  const test = new TestPorts(library);
  const view = render(TrashView, { props: { ports: test.ports } });
  return { view, test };
}

describe("the Trash bin (NAV-20.1, NAV-20.2)", () => {
  test("nav_20_1_the_test_case_19_folders_then_dashboards_with_deleted_with", async () => {
    const { view } = drawAt(withDeleted());
    expect(view.getByRole("heading", { level: 1 }).textContent?.trim()).toBe("Trash bin");
    expect(view.getByText(english("trash.intro"))).toBeTruthy();
    await view.findByText("Old reports");
    const folders = view.getByRole("table", { name: "Folders" });
    expect(folders.textContent).toContain("Old reports");
    await view.findByText("Alone");
    const entries = view.getByRole("table", { name: "Dashboards and other items" });
    expect(entries.getAttribute("aria-rowcount")).toBe("4");
    await waitFor(() =>
      expect(entries.textContent?.match(/Deleted with Old reports/g)).toHaveLength(3),
    );
    await waitFor(() =>
      expect(within(entries).getByText("Alone").closest("[role='row']")?.textContent).toContain(
        "Sales",
      ),
    );
  });

  test("nav_20_2_the_dates_are_in_the_persons_formats", async () => {
    const { view } = drawAt(withDeleted());
    await view.findByText("Old reports");
    const folders = view.getByRole("table", { name: "Folders" });
    expect(folders.textContent).toContain("12/10/2026");
    expect(folders.textContent).toContain("01/09/2027");
  });

  test("nav_20_2_a_folder_that_no_longer_exists_is_said_so", async () => {
    const library = withDeleted();
    library.entries[3] = entry("d_alone", "Alone", "f_gone", ["view"], trashed("f_gone"));
    const { view } = drawAt(library);
    await view.findByText("Alone");
    const entries = view.getByRole("table", { name: "Dashboards and other items" });
    await waitFor(() => expect(entries.textContent).toContain("A folder that no longer exists"));
  });

  test("nav_20_1_the_test_case_21_an_empty_trash_bin_is_one_line", async () => {
    const { view } = drawAt(new Library([folder("f_sales", "Sales", ["view"])]));
    expect(await view.findByText("Nothing is in the trash bin.")).toBeTruthy();
    expect(view.queryByRole("heading", { level: 2 })).toBeNull();
  });

  test("nav_20_4_at_390_px_a_row_is_its_name_with_the_date_it_is_removed", async () => {
    const { view } = drawAt(withDeleted(), 390);
    await view.findByText("Old reports");
    const folders = view.getByRole("table", { name: "Folders" });
    expect(within(folders).getAllByRole("columnheader")).toHaveLength(1);
    expect(folders.textContent).toContain("01/09/2027");
  });
});

describe("recovering (NAV-20.3)", () => {
  test("nav_20_3_the_test_case_20_the_folder_and_its_3_entries_leave_and_show_it_is_offered", async () => {
    const library = withDeleted();
    const { view, test } = drawAt(library);
    await view.findByText("Old reports");
    const folders = view.getByRole("table", { name: "Folders" });
    await fireEvent.click(within(folders).getByRole("button", { name: "Recover" }));
    await waitFor(() => expect(test.notices).toHaveLength(1));
    expect(library.sent("POST", "/folders/f_old/acts")[0]?.body["request"]).toBe("recover_folder");
    const notice = test.notices[0];
    expect(english(notice?.message ?? "common.error")).toBe("Old reports recovered.");
    expect(notice?.action).toMatchObject({ kind: "link", href: "/folders/f_old" });
    const entries = view.getByRole("table", { name: "Dashboards and other items" });
    await waitFor(() => expect(entries.getAttribute("aria-rowcount")).toBe("1"));
    expect(view.queryByRole("table", { name: "Folders" })).toBeNull();
  });

  test("uxq_1_6_two_presses_on_recover_or_on_undo_ask_once", async () => {
    const library = withDeleted();
    const { view, test } = drawAt(library);
    await view.findByText("Old reports");
    const folders = view.getByRole("table", { name: "Folders" });
    const button = within(folders).getByRole("button", { name: "Recover" });
    await Promise.all([fireEvent.click(button), fireEvent.click(button)]);
    await waitFor(() => expect(test.notices).toHaveLength(1));
    expect(library.sent("POST", "/folders/f_old/acts")).toHaveLength(1);

    const read = await test.ports.calls.library().folder(id("f_old"), "act");
    if (read.kind !== "document") {
      throw new Error("the folder was not read");
    }
    noticeDeleted(test.ports, { kind: "folder", folder: read.value }, () => undefined);
    const undo = test.notices[1]?.action;
    if (undo?.kind !== "button") {
      throw new Error("no Undo");
    }
    undo.onPress();
    undo.onPress();
    await waitFor(() => expect(test.notices).toHaveLength(3));
    expect(library.sent("POST", "/folders/f_old/acts")).toHaveLength(2);
  });

  test("nav_20_3_a_refused_recovery_is_a_negative_notice_with_its_code", async () => {
    const library = withDeleted();
    library.refuse(
      (request) => request.path.endsWith("/acts"),
      () => errorAnswer("CYX_LIB_NOT_ALLOWED", "not_allowed", 403),
    );
    const { view, test } = drawAt(library);
    await view.findByText("Alone");
    const entries = view.getByRole("table", { name: "Dashboards and other items" });
    const row = within(entries).getByText("Alone").closest<HTMLElement>("[role='row']") ?? entries;
    await fireEvent.click(within(row).getByRole("button", { name: "Recover" }));
    await waitFor(() => expect(test.notices[0]?.tone).toBe("negative"));
    expect(english(test.notices[0]?.message ?? "common.retry")).toBe(
      english("error.lib_not_allowed.title"),
    );
  });

  test("nav_20_3_the_menu_holds_recover_only_when_its_may_holds_delete", async () => {
    const library = withDeleted();
    library.entries[3] = entry("d_alone", "Alone", "f_sales", ["view"], trashed("f_sales"));
    const { view } = drawAt(library);
    await view.findByText("Alone");
    const entries = view.getByRole("table", { name: "Dashboards and other items" });
    expect(within(entries).queryByRole("button", { name: "Actions for Alone" })).toBeNull();
  });
});

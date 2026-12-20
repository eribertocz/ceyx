// @vitest-environment jsdom
// The Card, the Breadcrumb and Load more (DSG-10.3): their roles and names, the Breadcrumb at a
// wide and a narrow width, and Load more through the keyboard (components test cases 13 and 15).
import { cleanup, fireEvent, render, waitFor } from "@testing-library/svelte";
import { afterEach, describe, expect, test } from "vitest";

import { breadcrumbItems } from "../../src/base_components";
import Folders from "./Folders.svelte";

afterEach(() => {
  cleanup();
  globalThis.innerWidth = 1024;
});

describe("the Card (DSG-10.3)", () => {
  test("dsg_10_3_a_card_is_an_article_named_by_its_heading", () => {
    const view = render(Folders);
    const card = view.getByRole("article", { name: "Sales" });
    expect(card.querySelector("h2")?.textContent?.trim()).toBe("Sales");
  });
});

describe("the Breadcrumb (DSG-10.3)", () => {
  const path = [
    { name: "Company", href: "/c" },
    { name: "Sales", href: "/s" },
    { name: "North", href: "/n" },
  ];

  test("dsg_10_3_every_folder_of_the_path_or_only_the_parent_on_a_narrow_screen", () => {
    expect(breadcrumbItems(path, false)).toEqual({ links: path.slice(0, 2), current: path[2] });
    expect(breadcrumbItems(path, true)).toEqual({ links: [path[1]], current: undefined });
    expect(breadcrumbItems(path.slice(0, 1), true)).toEqual({ links: [], current: path[0] });
  });

  test("dsg_10_3_the_test_case_15_a_breadcrumb_at_1_280_px", () => {
    globalThis.innerWidth = 1280;
    const view = render(Folders);
    const navigation = view.getByRole("navigation", { name: "Folder path" });
    const links = Array.from(navigation.querySelectorAll("a"), (link) => link.textContent.trim());
    expect(links).toEqual(["Company", "Sales"]);
    const current = navigation.querySelector("[aria-current='page']");
    expect(current?.textContent?.trim()).toBe("North");
    expect(navigation.querySelectorAll("[data-icon='chevron-right']")).toHaveLength(2);
  });

  test("dsg_10_3_the_test_case_15_a_breadcrumb_at_360_px", () => {
    globalThis.innerWidth = 360;
    const view = render(Folders);
    const navigation = view.getByRole("navigation", { name: "Folder path" });
    const links = Array.from(navigation.querySelectorAll("a"), (link) => link.textContent.trim());
    expect(links).toEqual(["Sales"]);
    expect(navigation.querySelector("[aria-current='page']")).toBeNull();
  });
});

describe("Load more (DSG-10.3)", () => {
  test("dsg_10_3_the_test_case_13_load_more_through_the_keyboard", async () => {
    const view = render(Folders);
    const button = view.getByRole("button", { name: "Load 50 more" });
    button.focus();
    await fireEvent.click(button);
    await waitFor(() => {
      expect(view.getByTestId("announced").textContent).toBe("50 more loaded");
    });
    expect(view.getByTestId("pages").textContent).toBe("2");
    expect(document.activeElement).toBe(button);
    await fireEvent.scroll(globalThis.window);
    expect(view.getByTestId("pages").textContent).toBe("2");
  });
});

// @vitest-environment jsdom
// Administration when its chunk cannot be loaded (NAV-15.10, ERR-5.4): the Error state "connection
// lost" in the place of its screen, whose Retry loads the page again.
import { cleanup, fireEvent, screen, within } from "@testing-library/svelte";
import { afterEach, expect, test, vi } from "vitest";

import "../../base_components/resize_observer";
import { english } from "../../administration/ports.svelte";
import { invented, start, stopAll } from "./application";

vi.mock("../../../src/shell/screens/AdministrationScreen.svelte", () => {
  throw new TypeError("Failed to fetch dynamically imported module");
});

afterEach(() => {
  stopAll();
  cleanup();
  vi.unstubAllGlobals();
});

test("err_5_4_administration_that_does_not_load_says_so_and_retry_loads_the_page_again", async () => {
  const reload = vi.fn<() => void>();
  vi.stubGlobal("location", {
    toString: () => "https://ceyx.invalid/admin",
    origin: "https://ceyx.invalid",
    pathname: "/admin",
    search: "",
    reload,
  });
  await start(invented(), "/admin");
  const main = screen.getByRole("main");
  expect(await within(main).findByText(english("connection.lost"))).toBeTruthy();
  await fireEvent.click(within(main).getByRole("button", { name: /retry/iu }));
  expect(reload).toHaveBeenCalledOnce();
});

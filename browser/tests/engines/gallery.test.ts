// @vitest-environment jsdom
/// <reference types="vite/client" />
// The gallery of the types of panel (UXQ-3.1), and what its address asks for.
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { afterEach, expect, test, vi } from "vitest";

import { galleryAddress, withAsked } from "../../gallery/address";
import Gallery from "../../gallery/Gallery.svelte";
import { SCENE_STATES } from "../../gallery/scene";
import { SHEETS } from "../../gallery/sheets";
import { PANEL_TYPES } from "../../src/engines";

afterEach(cleanup);

const BROWSER = { language: "es-BO", prefersDark: true, prefersMoreContrast: false };

test("uxq_3_1_every_type_of_the_catalog_has_its_sheet_in_the_gallery", () => {
  expect(Object.keys(SHEETS)).toEqual(Object.keys(PANEL_TYPES));
});

/** The sources of the types of panel, by their path. */
const TYPES = import.meta.glob<string>("../../src/engines/types/**/*.{ts,svelte}", {
  query: "?raw",
  import: "default",
  eager: true,
});

test("uxq_3_6_a_type_draws_with_the_shared_frame_window_and_lines_and_makes_none_of_its_own", () => {
  const sources = Object.values(TYPES);
  expect(sources.length).toBeGreaterThan(0);
  for (const source of sources) {
    expect(source).not.toMatch(/from "d3-|<dialog|role="tooltip"|createElementNS/u);
  }
  const all = sources.join("\n");
  for (const shared of ["PanelFrame.svelte", "DetailWindow.svelte", "own/sparkline"]) {
    expect(all).toContain(shared);
  }
});

test("kpi_1_26_forecast_and_anomalies_are_neither_drawn_nor_offered", () => {
  for (const source of Object.values(TYPES)) {
    expect(source).not.toMatch(/forecast|anomal/iu);
  }
});

test("uxq_3_1_the_address_says_for_whom_and_the_browser_what_it_does_not_say", () => {
  expect(galleryAddress("", BROWSER)).toEqual({
    theme: "dark",
    language: "es",
    formats: "es-ES",
    density: "comfortable",
    isStill: false,
    isPlain: false,
  });
  const asked =
    "?theme=light&language=en&formats=en-GB&density=compact&motion=reduced&section=a&plain";
  expect(galleryAddress(asked, BROWSER)).toEqual({
    theme: "light",
    language: "en",
    formats: "en-GB",
    density: "compact",
    isStill: true,
    section: "a",
    isPlain: true,
  });
  expect(withAsked("?theme=light&plain=", "theme", "dark")).toBe("?theme=dark&plain=");
});

test("uxq_3_1_it_draws_the_scene_in_each_state_and_opens_another_theme", async () => {
  const onOpen = vi.fn<(query: string) => void>();
  const address = galleryAddress("?section=scene&language=en", BROWSER);
  const { container } = render(Gallery, {
    props: { address, query: "?section=scene&language=en", onOpen },
  });
  for (const state of SCENE_STATES) {
    await fireEvent.change(screen.getByLabelText("state"), { target: { value: state } });
    const drawn = [...container.querySelectorAll("[data-panel-state]")];
    expect(new Set(drawn.map((panel) => panel.getAttribute("data-panel-state")))).toEqual(
      new Set([state]),
    );
  }
  await fireEvent.change(screen.getByLabelText("Theme"), { target: { value: "light" } });
  expect(onOpen).toHaveBeenCalledWith("?section=scene&language=en&theme=light");
});

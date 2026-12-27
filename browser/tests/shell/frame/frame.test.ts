// @vitest-environment jsdom
// The frame of 0.2.0 around Home, drawn by the root of the Shell: the skip link (NAV-6.1), the
// headings and landmarks (NAV-6.6), the left bar and its two widths (NAV-2.1), the person's menu
// with Help and "Keyboard shortcuts" (NAV-1.5, navigation test case 40), the logo or the name
// (ADM-10.3, administration test case 32), the development-mode mark (ADM-8.8) and the notice of
// an HTTP/1.1 connection (ADM-8.11, administration test cases 28 and 40).
// The start of the Shell draws nothing until `GET /installation` has answered (NAV-1.8), then the
// root in the installation's language; "Sign out" goes to the address of its answer, or else to
// `/` (NAV-1.9); the entry of the application mounts it into the body.
import { cleanup, fireEvent, render, waitFor, within } from "@testing-library/svelte";
import { tick } from "svelte";
import { afterEach, describe, expect, test, vi } from "vitest";

import "../../base_components/resize_observer";
import { elementsOutsideTheCatalog } from "../../../src/base_components";
import type { Ports } from "../../../src/server_client";
import type { InstallationDocument } from "../../../src/server_client/calls/index";
import { Root, browserEnvironment, startShell, type ShellEnvironment } from "../../../src/shell";
import { catalogOf } from "../../../src/texts";
import MenuWithShortcuts from "./MenuWithShortcuts.svelte";

/** What removes each Shell a test started. */
const stops: (() => void)[] = [];

/** Starts the Shell in `target` with `given`, to be removed after the test. */
async function started(target: HTMLElement, given: ShellEnvironment): Promise<void> {
  stops.push(await startShell(document, target, given));
}

afterEach(() => {
  for (const stop of stops.splice(0)) {
    stop();
  }
  cleanup();
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

const HELP = "https://help.example.org/start";
const LOGO = `/brand/${"c".repeat(64)}`;

/** An installation of 0.2.0, with `changes` over the one without brand. */
function installation(changes: Partial<InstallationDocument> = {}): InstallationDocument {
  return {
    contract: "ceyx.installation",
    contract_version: "1.0.0",
    development: false,
    language: "en",
    locale: "en-US",
    ...changes,
  };
}

/** The root at `/`, over `document`, reached by `protocol`, in `language` and `theme`. */
function drawRoot(
  document: InstallationDocument = installation(),
  protocol = "h2",
  language: "en" | "es" = "en",
  theme: "light" | "dark" = "light",
) {
  return render(Root, {
    props: {
      installation: document,
      protocol,
      theme,
      path: "/",
      catalog: catalogOf(language),
      onSignOut: () => undefined,
    },
  });
}

/** The bar of the frame of `view`. */
function mainBar(view: ReturnType<typeof drawRoot>): HTMLElement {
  return view.getByRole("navigation", { name: "Main navigation" });
}

/** A window `width` CSS px wide, whose resize observers observe nothing. */
function windowOf(width: number): void {
  vi.stubGlobal("innerWidth", width);
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe(): void {}
      unobserve(): void {}
      disconnect(): void {}
    },
  );
}

/** The elements the keyboard reaches, in document order. */
function focusable(container: HTMLElement): Element[] {
  return [...container.querySelectorAll("a[href], button:not([disabled]), [tabindex='0']")];
}

describe("the skip link (NAV-6.1)", () => {
  test("nav_6_1_skip_to_content_is_the_first_stop_of_the_keyboard_and_goes_to_main", () => {
    const view = drawRoot();
    const first = focusable(view.container)[0];
    expect(first?.textContent?.trim()).toBe("Skip to content");
    const main = view.getByRole("main");
    expect(first?.getAttribute("href")).toBe(`#${main.id}`);
  });
});

describe("headings and landmarks (NAV-6.6)", () => {
  test("nav_6_6_home_has_one_h1_and_the_landmarks_banner_navigation_and_main", () => {
    const view = drawRoot();
    expect(view.getAllByRole("banner")).toHaveLength(1);
    expect(view.getAllByRole("navigation", { name: "Main navigation" })).toHaveLength(1);
    expect(view.getAllByRole("main")).toHaveLength(1);
    const headings = view.getAllByRole("heading");
    expect(headings.map((heading) => heading.tagName)).toEqual(["H1"]);
    expect(within(view.getByRole("main")).getByRole("heading", { level: 1 }).textContent).toBe(
      "Home",
    );
  });

  test("nav_6_6_the_frame_is_drawn_only_with_the_base_components", () => {
    const view = drawRoot(installation({ help: HELP }));
    expect(elementsOutsideTheCatalog(view.container)).toEqual([]);
  });
});

describe("the left bar of 0.2.0 (NAV-2.1, navigation test case 41)", () => {
  test("nav_2_1_the_left_bar_holds_home_alone_a_link_to_the_root", () => {
    const view = drawRoot();
    const bar = view.getByRole("navigation", { name: "Main navigation" });
    const links = within(bar).getAllByRole("link");
    expect(links.map((link) => [link.textContent?.trim(), link.getAttribute("href")])).toEqual([
      ["Home", "/"],
    ]);
  });

  test("nav_2_1_dsg_12_3_the_left_bar_is_collapsed_on_a_tablet_and_expands_on_request", async () => {
    windowOf(834);
    const view = drawRoot();
    const bar = view.getByRole("navigation", { name: "Main navigation" });
    expect(bar.dataset["width"]).toBe("collapsed");
    await fireEvent.click(within(bar).getByRole("button", { name: "Expand the bar" }));
    expect(bar.dataset["width"]).toBe("expanded");
    await fireEvent.click(within(bar).getByRole("button", { name: "Collapse the bar" }));
    expect(bar.dataset["width"]).toBe("collapsed");
  });

  test("nav_21_1_the_left_bar_starts_with_the_name_and_the_top_bar_holds_the_place_and_the_menu", () => {
    const view = drawRoot(installation({ name: "Acme" }));
    const banner = view.getByRole("banner");
    expect(
      view
        .getByRole("navigation", { name: "Main navigation" })
        .firstElementChild?.textContent?.trim(),
    ).toBe("Acme");
    expect(within(banner).getByRole("navigation").textContent?.trim()).toBe("Home");
    expect(within(banner).getByRole("button", { name: /Your menu/u })).toBeTruthy();
  });
});

describe("the bottom bar of 0.2.0 (NAV-2.3, navigation test case 41)", () => {
  test("nav_2_3_under_640_px_a_bottom_bar_holds_home_alone_and_no_more", () => {
    windowOf(390);
    const view = drawRoot(installation({ name: "Acme" }));
    const bar = view.getByRole("navigation", { name: "Main navigation" });
    expect(bar.dataset["place"]).toBe("bottom");
    expect(bar.dataset["width"]).toBeUndefined();
    expect(
      within(bar)
        .getAllByRole("link")
        .map((link) => link.textContent?.trim()),
    ).toEqual(["Home"]);
    expect(within(bar).queryByRole("button")).toBeNull();
    expect(within(bar).queryByText("More")).toBeNull();
  });

  test("nav_2_3_the_top_bar_stays_with_the_logo_and_the_persons_menu", () => {
    windowOf(390);
    const view = drawRoot(installation({ name: "Acme" }));
    const banner = view.getByRole("banner");
    expect(within(banner).getByText("Acme")).toBeTruthy();
    expect(within(banner).getByRole("button", { name: /Your menu/u })).toBeTruthy();
  });

  test("nav_2_3_the_bottom_bar_never_covers_the_focused_element", () => {
    windowOf(390);
    const view = drawRoot();
    const bar = view.getByRole("navigation", { name: "Main navigation" });
    expect(bar.parentElement?.getAttribute("data-covers")).toBe("bottom");
    expect(document.documentElement.style.getPropertyValue("scroll-padding-bottom")).toBe("0px");
  });
});

describe("the person's menu (NAV-1.5, navigation test case 40)", () => {
  /** The names of the items of the person's menu, once it is open. */
  async function menuItems(view: ReturnType<typeof drawRoot>): Promise<HTMLElement[]> {
    await fireEvent.click(view.getByRole("button", { name: /Your menu/u }));
    return view.findAllByRole("menuitem");
  }

  test("nav_1_5_with_help_the_menu_is_preferences_help_sign_out", async () => {
    const view = drawRoot(installation({ help: HELP }));
    const items = await menuItems(view);
    expect(items.map((item) => item.textContent?.trim())).toEqual([
      "Preferences",
      "Help",
      "Sign out",
    ]);
    const help = items[1];
    expect(help?.getAttribute("href")).toBe(HELP);
    expect(help?.getAttribute("target")).toBe("_blank");
    expect(items[0]?.getAttribute("href")).toBe("/preferences");
  });

  test("nav_1_5_without_help_the_menu_has_no_help", async () => {
    const view = drawRoot();
    const items = await menuItems(view);
    expect(items.map((item) => item.textContent?.trim())).toEqual(["Preferences", "Sign out"]);
  });

  test("nav_1_5_keyboard_shortcuts_is_absent_from_a_screen_without_any", async () => {
    const view = drawRoot();
    await menuItems(view);
    expect(view.queryByRole("menuitem", { name: "Keyboard shortcuts" })).toBeNull();
    expect(view.queryByRole("dialog")).toBeNull();
  });
});

describe("the shortcuts of a screen (NAV-1.5, NAV-10.6)", () => {
  test("nav_1_5_on_a_screen_with_some_a_dialog_lists_them_and_the_menu_still_signs_out", async () => {
    const onSignOut = vi.fn<() => void>();
    // Its Button and the one in its corner.
    for (const close of [0, 1]) {
      const view = render(MenuWithShortcuts, { onSignOut });
      await fireEvent.click(view.getByRole("button", { name: /Your menu/u }));
      await fireEvent.click(await view.findByRole("menuitem", { name: "Keyboard shortcuts" }));
      const dialog = await view.findByRole("dialog", { name: "Keyboard shortcuts" });
      expect(within(dialog).getByRole("listitem").textContent).toMatch(/Search\s*Ctrl\+K/u);
      await fireEvent.click(
        within(dialog).getAllByRole("button", { name: "Close" })[close] ?? dialog,
      );
      await waitFor(() => {
        expect(view.queryByRole("dialog")).toBeNull();
      });
      view.unmount();
    }
    const again = render(MenuWithShortcuts, { onSignOut });
    await fireEvent.click(again.getByRole("button", { name: /Your menu/u }));
    await fireEvent.click(await again.findByRole("menuitem", { name: "Sign out" }));
    await waitFor(() => {
      expect(onSignOut).toHaveBeenCalledOnce();
    });
  });
});

describe("the logo (ADM-10.3, administration test case 32)", () => {
  test("adm_10_3_without_a_logo_the_name_is_shown_as_text", () => {
    const view = drawRoot(installation({ name: "Acme" }));
    const bar = mainBar(view);
    expect(within(bar).queryByRole("img")).toBeNull();
    expect(within(bar).getByText("Acme")).toBeTruthy();
  });

  test("adm_10_3_without_a_name_ceyx_is_shown", () => {
    const view = drawRoot();
    expect(within(mainBar(view)).getByText("Ceyx")).toBeTruthy();
  });

  test("adm_10_3_a_logo_without_a_name_is_named_ceyx_and_a_dark_theme_shows_its_dark_logo", () => {
    const dark = `/brand/${"d".repeat(64)}`;
    const view = drawRoot(installation({ logo_light: LOGO, logo_dark: dark }), "h2", "en", "dark");
    const logo = within(mainBar(view)).getByRole("img", { name: "Ceyx" });
    expect(logo.getAttribute("src")).toBe(dark);
  });

  test("adm_10_3_a_logo_is_an_image_named_by_the_company_name", () => {
    const view = drawRoot(installation({ name: "Acme", logo_light: LOGO }));
    const logo = within(mainBar(view)).getByRole("img", { name: "Acme" });
    expect(logo.getAttribute("src")).toBe(LOGO);
  });
});

describe("development mode (ADM-8.8)", () => {
  test("adm_8_8_development_mode_says_so_on_the_screen", () => {
    const view = drawRoot(installation({ development: true }));
    expect(view.getByText("Development mode: not for real use")).toBeTruthy();
  });

  test("adm_8_8_outside_development_mode_nothing_says_it", () => {
    const view = drawRoot();
    expect(view.queryByText("Development mode: not for real use")).toBeNull();
  });
});

describe("an HTTP/1.1 connection (ADM-8.11, administration test cases 28 and 40)", () => {
  test("adm_8_11_over_http_1_1_the_notice_replaces_the_screen_inside_the_frame", () => {
    const view = drawRoot(installation(), "http/1.1");
    const main = view.getByRole("main");
    const heading = within(main).getByRole("heading", { level: 1 });
    expect(heading.textContent).toBe("This connection is too old for Ceyx");
    expect(
      within(main).getByText("Ask your administrator to serve Ceyx over HTTP/2."),
    ).toBeTruthy();
    expect(within(main).queryByText("Home")).toBeNull();
    expect(view.getByRole("banner")).toBeTruthy();
    expect(mainBar(view)).toBeTruthy();
  });

  test("adm_8_11_over_h2_or_an_empty_protocol_there_is_no_notice", () => {
    for (const protocol of ["h2", ""]) {
      const view = drawRoot(installation(), protocol);
      expect(view.queryByText("This connection is too old for Ceyx")).toBeNull();
      expect(within(view.getByRole("main")).getByRole("heading", { level: 1 }).textContent).toBe(
        "Home",
      );
      cleanup();
    }
  });

  test("adm_8_11_the_notice_is_in_the_interface_language", () => {
    const view = drawRoot(installation(), "http/1.0", "es");
    const heading = within(view.getByRole("main")).getByRole("heading", { level: 1 });
    expect(heading.textContent).toBe(catalogOf("es").texts["frame.connection_too_old.title"]);
  });
});

describe("the frame follows its values in place (ADM-8.8, ADM-8.11, ADM-10.3, NAV-2.3)", () => {
  test("adm_8_8_adm_8_11_adm_10_3_new_installation_values_change_the_frame_without_drawing_it_again", async () => {
    const view = drawRoot(installation({ name: "Acme", logo_light: LOGO }));
    const banner = view.getByRole("banner");
    const bar = mainBar(view);
    await view.rerender({ installation: installation({ name: "Acme" }) });
    expect(within(bar).queryByRole("img")).toBeNull();
    await view.rerender({ installation: installation({ development: true }) });
    expect(within(bar).getByText("Ceyx")).toBeTruthy();
    expect(view.getByText("Development mode: not for real use")).toBeTruthy();
    await view.rerender({ installation: installation({ logo_light: LOGO }), protocol: "http/1.1" });
    expect(within(bar).getByRole("img", { name: "Ceyx" })).toBeTruthy();
    expect(view.queryByText("Development mode: not for real use")).toBeNull();
    expect(within(view.getByRole("main")).getByRole("heading", { level: 1 }).textContent).toBe(
      "This connection is too old for Ceyx",
    );
    expect(view.getByRole("banner")).toBe(banner);
  });

  test("nav_1_1_another_path_changes_the_screen_inside_the_same_frame", async () => {
    const view = drawRoot();
    const banner = view.getByRole("banner");
    await view.rerender({ path: "/preferences" });
    expect(within(view.getByRole("main")).queryByRole("heading")).toBeNull();
    await view.rerender({ path: "/" });
    expect(within(view.getByRole("main")).getByRole("heading", { level: 1 }).textContent).toBe(
      "Home",
    );
    expect(view.getByRole("banner")).toBe(banner);
  });

  test("nav_2_3_a_window_narrowed_under_640_px_moves_the_bar_to_the_bottom", async () => {
    const view = drawRoot();
    const bar = view.getByRole("navigation", { name: "Main navigation" });
    expect(bar.dataset["place"]).toBe("left");
    windowOf(390);
    window.dispatchEvent(new Event("resize"));
    await tick();
    expect(bar.dataset["place"]).toBe("bottom");
    expect(within(bar).queryByRole("button")).toBeNull();
  });
});

/** An answer of `status` with the JSON `body`. */
function answer(status: number, body: unknown): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "Content-Type": "application/json" },
  });
}

/** The installation of these tests, in `language`. */
function installationIn(language: "en" | "es") {
  return {
    contract: "ceyx.installation",
    contract_version: "1.0.0",
    development: false,
    language,
    locale: language === "es" ? "es-ES" : "en-US",
  };
}

/** The event stream (CON-33): a request that stays open until it is aborted. */
function openEvents(init: RequestInit): Promise<Response> {
  return new Promise((_resolve, reject) => {
    init.signal?.addEventListener("abort", () => {
      reject(new DOMException("aborted", "AbortError"));
    });
  });
}

/**
 * Ports whose `fetch` answers each path with `answers`, the event stream with a request that
 * stays open, or fails when none is given.
 */
function ports(answers: Readonly<Record<string, () => Response>>): Ports {
  return {
    fetch: (url, init) => {
      if (url === "/api/v1/events") {
        return openEvents(init);
      }
      const reply = answers[url];
      return reply === undefined
        ? Promise.reject(new TypeError("offline"))
        : Promise.resolve(reply());
    },
    now: () => 0,
    random: () => 0,
    wait: () => Promise.resolve(),
  };
}

/** An environment of the browser at `/`, over `protocol`, with `answers`. */
function environment(
  answers: Readonly<Record<string, () => Response>>,
  protocol: string,
  leave: (address: string) => void = () => undefined,
): ShellEnvironment {
  return {
    ports: ports(answers),
    timeline: [{ entryType: "navigation", nextHopProtocol: protocol }],
    system: { prefersDark: true, prefersMoreContrast: false },
    path: "/",
    leave,
  };
}

/** Opens the person's menu of `body` and chooses "Sign out". */
async function chooseSignOut(body: HTMLElement): Promise<void> {
  await fireEvent.click(within(body).getByRole("button", { name: /Your menu/u }));
  const items = await within(body).findAllByRole("menuitem");
  const signOut = items.find((item) => item.textContent?.trim() === "Sign out");
  if (signOut !== undefined) {
    await fireEvent.click(signOut);
  }
}

describe("the start of the Shell (NAV-1.1)", () => {
  test("nav_1_1_the_root_draws_home_in_the_frame_once_the_installation_is_read", async () => {
    const body = document.body;
    await started(
      body,
      environment({ "/installation": () => answer(200, installationIn("es")) }, "h2"),
    );
    expect(document.documentElement.lang).toBe("es");
    expect(document.documentElement.dataset["theme"]).toBe("dark");
    expect(document.adoptedStyleSheets).toHaveLength(1);
    const heading = await within(body).findByRole("heading", { level: 1 });
    expect(heading.textContent?.trim()).toBe("¿Qué quiere encontrar?");
  });

  test("nav_1_8_nothing_is_drawn_when_the_installation_cannot_be_read", async () => {
    const body = document.body;
    await started(body, environment({}, "h2"));
    expect(body.childElementCount).toBe(0);
  });

  test("adm_8_11_the_protocol_is_read_from_the_navigation_of_the_document", async () => {
    const body = document.body;
    await started(
      body,
      environment({ "/installation": () => answer(200, installationIn("en")) }, "http/1.1"),
    );
    expect(within(body).getByRole("heading", { level: 1 }).textContent).toBe(
      "This connection is too old for Ceyx",
    );
  });
});

describe("sign out from the person's menu (NAV-1.9, navigation test case 44)", () => {
  test("nav_1_9_sign_out_goes_to_the_address_of_the_answer_or_else_to_the_root_or_stays", async () => {
    const leave = vi.fn<(address: string) => void>();
    const signOuts = [
      () => Promise.reject(new TypeError("offline")),
      () =>
        Promise.resolve(
          answer(200, {
            contract: "ceyx.sign_out",
            contract_version: "1.0.0",
            address: "https://id.example.org/end",
          }),
        ),
      () => Promise.resolve(answer(200, { contract: "ceyx.sign_out", contract_version: "1.0.0" })),
    ];
    const given: ShellEnvironment = {
      ...environment({ "/installation": () => answer(200, installationIn("en")) }, "h2", leave),
      ports: {
        fetch: (url, init) =>
          url === "/installation"
            ? Promise.resolve(answer(200, installationIn("en")))
            : url === "/api/v1/events"
              ? openEvents(init)
              : url === "/api/v1/me" || url === "/api/v1/capabilities"
                ? Promise.reject(new TypeError("offline"))
                : (signOuts.shift() ?? (() => Promise.reject(new TypeError("none"))))(),
        now: () => 0,
        random: () => 0,
        wait: () => Promise.resolve(),
      },
    };
    await started(document.body, given);
    await chooseSignOut(document.body);
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(leave).not.toHaveBeenCalled();
    const heading = await within(document.body).findByRole("heading", { level: 1 });
    expect(heading.textContent?.trim()).toBe("What do you want to find?");
    await chooseSignOut(document.body);
    await waitFor(() => {
      expect(leave).toHaveBeenLastCalledWith("https://id.example.org/end");
    });
    await chooseSignOut(document.body);
    await waitFor(() => {
      expect(leave).toHaveBeenLastCalledWith("/");
    });
  });
});

describe("the environment of the browser (NAV-1.1)", () => {
  test("nav_1_1_the_browser_gives_its_timeline_appearance_path_and_way_to_leave", () => {
    const replace = vi.fn<(address: string) => void>();
    vi.stubGlobal("matchMedia", (query: string) => ({ matches: query.includes("dark") }));
    vi.stubGlobal("location", { pathname: "/preferences", replace });
    const given = browserEnvironment();
    expect(given.system).toEqual({ prefersDark: true, prefersMoreContrast: false });
    expect(given.path).toBe("/preferences");
    expect(Array.isArray(given.timeline)).toBe(true);
    given.leave("/");
    expect(replace).toHaveBeenCalledWith("/");
  });

  test("nav_1_1_the_entry_of_the_application_starts_the_shell_in_the_body", async () => {
    vi.stubGlobal("matchMedia", () => ({ matches: false }));
    vi.stubGlobal("fetch", () => Promise.resolve(answer(200, installationIn("en"))));
    // Nothing stops the application of the page, so what it leaves for after a paint never comes.
    vi.stubGlobal("requestAnimationFrame", () => 0);
    await import("../../../src/main");
    await waitFor(() => {
      expect(within(document.body).getByRole("heading", { level: 1 }).textContent?.trim()).toBe(
        "What do you want to find?",
      );
    });
  });
});

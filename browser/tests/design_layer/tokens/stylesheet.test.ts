import { describe, expect, test } from "vitest";

import tokensDocument from "../../../../contracts/design-tokens/ceyx.design_tokens.json" with { type: "json" };
import { designTokensStylesheet, stylesheetOf } from "../../../src/design_layer/tokens/index";
import { flatten } from "./flatten";
import { THEMES } from "./specification";

/** The blocks of a stylesheet: each selector with its custom properties, in order. */
function blocksOf(css: string): Map<string, Map<string, string>> {
  const blocks = new Map<string, Map<string, string>>();
  for (const match of css.matchAll(/([^{}]+)\{([^{}]*)\}/g)) {
    const properties = new Map<string, string>();
    for (const declaration of (match[2] ?? "").split(";")) {
      const colon = declaration.indexOf(":");
      if (colon > 0) {
        properties.set(declaration.slice(0, colon).trim(), declaration.slice(colon + 1).trim());
      }
    }
    blocks.set((match[1] ?? "").trim(), properties);
  }
  return blocks;
}

/** The CSS value of a token written as `flatten.ts` writes it. */
function cssValueOf(value: string): string {
  const alias = /^\{([^}]+)\}$/.exec(value);
  if (alias) {
    const path = (alias[1] ?? "").split(".");
    const inTheme = (THEMES as readonly string[]).includes(path[0] ?? "");
    return `var(--${(inTheme ? path.slice(1) : path).join("-")})`;
  }
  return value.replaceAll(
    /#(..)(..)(..) alpha ([\d.]+)/g,
    (_, red: string, green: string, blue: string, alpha: string) =>
      `rgb(${[red, green, blue].map((pair) => Number.parseInt(pair, 16)).join(" ")} / ${alpha})`,
  );
}

/** The selector and custom property each token of the document is expected under. */
function expectedBlocks(): Map<string, Map<string, string>> {
  const blocks = new Map<string, Map<string, string>>([[":root", new Map()]]);
  for (const theme of THEMES) {
    blocks.set(`[data-theme="${theme}"]`, new Map());
  }
  for (const [path, value] of flatten(tokensDocument).tokens) {
    const segments = path.split(".");
    const theme = THEMES.find((name) => name === segments[0]);
    const selector = theme === undefined ? ":root" : `[data-theme="${theme}"]`;
    const name = `--${(theme === undefined ? segments : segments.slice(1)).join("-")}`;
    const kebab = name.replace(/[A-Z]/g, (letter) => `-${letter.toLowerCase()}`);
    const css = path.startsWith("easing.") ? `cubic-bezier(${value})` : cssValueOf(value);
    blocks.get(selector)?.set(kebab, css);
  }
  for (const density of ["comfortable", "compact"]) {
    blocks.set(
      `[data-density="${density}"]`,
      new Map([
        ["--row", `var(--row-${density})`],
        ["--panel-header", `var(--panel-header-${density})`],
      ]),
    );
  }
  return blocks;
}

describe("the custom properties of the door design/ (DSG-1.4)", () => {
  test("con_23_1_every_token_is_a_custom_property_of_its_theme_or_of_the_root", () => {
    expect(blocksOf(designTokensStylesheet)).toEqual(expectedBlocks());
  });

  test("con_23_5_the_tokens_of_a_theme_group_follow_the_theme", () => {
    const blocks = blocksOf(designTokensStylesheet);
    expect(blocks.get('[data-theme="dark"]')?.get("--color-surface")).toBe("#16191d");
    expect(blocks.get('[data-theme="light"]')?.get("--color-chart-ceyx-4")).toBe("#d93a88");
    expect(blocks.get('[data-theme="light"]')?.get("--map-land")).toBe(
      "var(--color-surface-sunken)",
    );
    expect(blocks.get('[data-theme="light"]')?.get("--color-scrim")).toBe("rgb(14 17 22 / 0.6)");
    expect(blocks.get(":root")?.has("--color-surface")).toBe(false);
  });

  test("dsg_12_2_a_shadow_is_the_layers_of_a_css_shadow_with_the_transparency_in_the_color", () => {
    const blocks = blocksOf(designTokensStylesheet);
    expect(blocks.get('[data-theme="light"]')?.get("--shadow-panel")).toBe(
      "0px 1px 2px 0px rgb(10 45 92 / 0.058824), 0px 4px 14px 0px rgb(10 45 92 / 0.05098)",
    );
    expect(blocks.get('[data-theme="dark"]')?.get("--shadow-over")).toBe(
      "0px 18px 48px 0px rgb(14 17 22 / 0.658824)",
    );
    for (const theme of ["high-contrast-light", "high-contrast-dark"]) {
      for (const name of ["panel", "raised", "over"]) {
        expect(blocks.get(`[data-theme="${theme}"]`)?.get(`--shadow-${name}`)).toBe(
          "0px 0px 0px 0px rgb(14 17 22 / 0)",
        );
      }
    }
  });

  test("dsg_4_2_dsg_5_10_the_six_sizes_with_weight_and_line_height", () => {
    const root = blocksOf(designTokensStylesheet).get(":root");
    expect(root?.get("--font-family-interface")).toBe("Inter, system-ui, sans-serif");
    expect(root?.get("--font-size-figure-font-size")).toBe("2.5rem");
    expect(root?.get("--font-size-figure-font-weight")).toBe("600");
    expect(root?.get("--font-size-label-line-height")).toBe("1.45");
    expect(root?.get("--font-size-text-font-family")).toBe("var(--font-family-interface)");
  });

  test("dsg_5_1_dsg_5_2_dsg_5_3_dsg_7_1_space_radius_layers_and_motion", () => {
    const root = blocksOf(designTokensStylesheet).get(":root");
    expect(root?.get("--space-2")).toBe("2px");
    expect(root?.get("--space-48")).toBe("48px");
    expect(root?.get("--radius-control")).toBe("6px");
    expect(root?.get("--layer-2")).toBe("2");
    expect(root?.get("--stroke-1-5")).toBe("1.5px");
    expect(root?.get("--duration-move")).toBe("320ms");
    expect(root?.get("--easing-move")).toBe("cubic-bezier(0.4, 0, 0.2, 1)");
  });

  test("dsg_1_2_every_reference_names_a_custom_property_that_exists", () => {
    const defined = new Set(
      [...blocksOf(designTokensStylesheet).values()].flatMap((block) => [...block.keys()]),
    );
    const references = [...designTokensStylesheet.matchAll(/var\((--[a-z0-9-]+)\)/g)];
    expect(references.length).toBeGreaterThan(0);
    expect(references.map((match) => match[1]).filter((name) => !defined.has(name ?? ""))).toEqual(
      [],
    );
  });

  test("dsg_1_1_same_document_same_bytes", () => {
    expect(stylesheetOf(tokensDocument)).toBe(designTokensStylesheet);
    expect(designTokensStylesheet.endsWith("}\n")).toBe(true);
  });

  test("dsg_4_2_a_family_name_that_is_not_an_identifier_is_quoted", () => {
    const document = {
      ...tokensDocument,
      font: {
        ...tokensDocument.font,
        family: { interface: { $type: "fontFamily", $value: ['Source "Serif" 4', "serif"] } },
      },
    };
    const root = blocksOf(stylesheetOf(document)).get(":root");
    expect(root?.get("--font-family-interface")).toBe('"Source \\"Serif\\" 4", serif');
  });
});

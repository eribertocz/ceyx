import { describe, expect, test } from "vitest";

import tokensDocument from "../../../../contracts/design-tokens/ceyx.design_tokens.json" with { type: "json" };
import { flatten } from "./flatten";
import {
  CATEGORICAL,
  PRIMITIVE_SCALES,
  SIZE_CLASS_TOKENS,
  THEMES,
  expectedTokens,
} from "./specification";

/** The document as data, without the type the JSON import gives it. */
const DOCUMENT: unknown = tokensDocument;

/** Every difference between `document` and the values the rules of 0.4.0 name, both ways. */
function differences(document: unknown): string[] {
  const { tokens, problems } = flatten(document);
  const expected = expectedTokens();
  const found = [...problems];
  for (const [path, named] of expected) {
    const value = tokens.get(path);
    if (value === undefined) {
      found.push(`${path}: ${named.rule} names ${named.value}, which is not a token`);
    } else if (value !== named.value) {
      found.push(`${path}: ${named.rule} names ${named.value}, the token is ${value}`);
    }
  }
  for (const path of tokens.keys()) {
    if (!expected.has(path) && !SIZE_CLASS_TOKENS.includes(path)) {
      found.push(`${path}: no rule of 0.4.0 names this token`);
    }
  }
  for (const path of SIZE_CLASS_TOKENS) {
    if (!tokens.has(path)) {
      found.push(`${path}: DSG-5.10 names this token, which is missing`);
    }
  }
  return found;
}

/** The document with one more group at the top level. */
function withGroup(name: string, group: unknown): unknown {
  return { ...(DOCUMENT as object), [name]: group };
}

describe("the tokens document against the design system (host test case 22)", () => {
  test("con_23_1_con_23_4_every_value_named_is_a_token_and_every_token_is_named", () => {
    expect(differences(DOCUMENT)).toEqual([]);
  });

  test("con_23_4_a_token_no_rule_names_fails_the_check", () => {
    const extra = withGroup("glow", {
      "1": { $type: "dimension", $value: { value: 1, unit: "px" } },
    });
    expect(differences(extra)).toEqual(["glow.1: no rule of 0.4.0 names this token"]);
  });

  test("con_23_4_a_value_that_differs_from_its_rule_fails_the_check", () => {
    const changed = withGroup("space", {
      ...(tokensDocument.space as object),
      "48": { $type: "dimension", $value: { value: 40, unit: "px" } },
    });
    expect(differences(changed)).toEqual(["space.48: DSG-5.1 names 48px, the token is 40px"]);
  });

  test("con_23_5_a_pattern_token_in_a_file_before_0_6_0_fails (host test case 26)", () => {
    const pattern = { "1": { $type: "string", $value: "dots" } };
    expect(differences(withGroup("pattern", pattern))).toEqual([
      "pattern.1: no rule of 0.4.0 names this token",
    ]);
  });
});

describe("the file (CON-23.5)", () => {
  test("con_23_5_one_group_per_theme_and_the_other_groups_at_the_top_level", () => {
    const groups = Object.keys(DOCUMENT as object).filter((name) => !name.startsWith("$"));
    expect(groups.slice(0, 4)).toEqual([...THEMES]);
    for (const theme of THEMES) {
      expect(Object.keys(tokensDocument[theme])).toEqual(["color", "map", "shadow", "$extensions"]);
    }
    expect(groups.slice(4)).not.toContain("color");
  });

  test("con_23_5_colors_in_srgb_with_their_hex_sizes_in_px_or_rem_durations_in_ms", () => {
    expect(flatten(DOCUMENT).problems).toEqual([]);
  });

  test("con_23_5_a_color_whose_components_differ_from_its_hex_is_reported", () => {
    const color = {
      $type: "color",
      $value: { colorSpace: "srgb", components: [1, 1, 1], hex: "#fffffe" },
    };
    expect(flatten({ a: color }).problems).toEqual([
      "a: the components and the hex #fffffe differ",
    ]);
  });

  test("con_23_5_row_and_panel_header_have_one_token_per_density", () => {
    expect(Object.keys(tokensDocument.row)).toEqual(["comfortable", "compact"]);
    expect(Object.keys(tokensDocument["panel-header"])).toEqual(["comfortable", "compact"]);
  });

  test("con_23_5_the_map_tokens_are_aliases_of_the_roles_of_their_theme", () => {
    for (const theme of THEMES) {
      const map = tokensDocument[theme].map;
      expect(map.land.$value).toBe(`{${theme}.color.surface-sunken}`);
      expect(map.boundary.$value).toBe(`{${theme}.color.border-control}`);
      expect(map.road.$value).toBe(`{${theme}.color.border}`);
      expect(map.label.$value).toBe(`{${theme}.color.text-muted}`);
    }
  });
});

describe("the layers of values (DSG-1)", () => {
  test("dsg_1_1_every_color_is_a_step_of_a_primitive_scale", () => {
    const steps = new Set([
      ...Object.values(PRIMITIVE_SCALES).flat(),
      ...Object.values(CATEGORICAL).flat(),
    ]);
    const outside = [...flatten(DOCUMENT).tokens]
      .filter(([, value]) => value.startsWith("#"))
      .filter(([, value]) => !steps.has(value.split(" ")[0] ?? ""))
      .map(([path, value]) => `${path}: ${value}`);
    expect(outside).toEqual([]);
  });

  test("dsg_1_2_dsg_12_1_four_themes_each_with_every_role", () => {
    const roles = (theme: string) =>
      [...flatten(DOCUMENT).tokens.keys()]
        .filter((path) => path.startsWith(`${theme}.color.`) && !path.includes(".chart."))
        .map((path) => path.slice(`${theme}.color.`.length));
    const light = roles("light");
    expect(light).toHaveLength(44);
    for (const theme of THEMES) {
      expect(roles(theme)).toEqual(light);
    }
  });

  test("dsg_2_3_dsg_2_6_dsg_3_1_dsg_12_1_dsg_12_2_the_colors_of_each_theme", () => {
    const colors = differences(DOCUMENT).filter((line) => /\.(color|map|shadow)\./.test(line));
    expect(colors).toEqual([]);
  });

  test("dsg_4_2_dsg_5_1_dsg_5_2_dsg_5_3_dsg_5_10_dsg_7_1_the_shared_groups", () => {
    const shared = differences(DOCUMENT).filter(
      (line) => !/^(light|dark|high-contrast)/.test(line),
    );
    expect(shared).toEqual([]);
    const sizes = Object.keys(tokensDocument.font.size);
    expect(sizes).toEqual([
      "display",
      "figure",
      "title",
      "panel-title",
      "text",
      "table-value",
      "label",
    ]);
  });
});

/** The relative luminance of a `#rrggbb` color (WCAG 2.2). */
function luminance(hex: string): number {
  const channel = (offset: number) => {
    const value = Number.parseInt(hex.slice(offset, offset + 2), 16) / 255;
    return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * channel(1) + 0.7152 * channel(3) + 0.0722 * channel(5);
}

/** The contrast of two colors (WCAG 2.2). */
function contrast(first: string, second: string): number {
  const [lighter, darker] = [luminance(first), luminance(second)].sort((a, b) => b - a);
  return ((lighter ?? 0) + 0.05) / ((darker ?? 0) + 0.05);
}

/** The least contrast of a kind: DSG-2.1, or DSG-1.5 in high contrast. */
function least(theme: string, kind: string): number {
  const high = theme.startsWith("high-contrast");
  if (kind === "text") {
    return high ? 7 : 4.5;
  }
  return high ? 4.5 : 3;
}

describe("the declared pairs (host test case 25)", () => {
  test("con_23_5_dsg_12_1_74_pairs_per_theme_296_in_all_each_passing_dsg_2_1_or_dsg_1_5", () => {
    const tokens = flatten(DOCUMENT).tokens;
    const failing: string[] = [];
    let count = 0;
    for (const theme of THEMES) {
      const pairs = tokensDocument[theme].$extensions.ceyx.pairs;
      expect(pairs).toHaveLength(74);
      for (const { foreground, background, kind } of pairs) {
        count += 1;
        const ratio = contrast(
          tokens.get(`${theme}.color.${foreground}`) ?? "",
          tokens.get(`${theme}.color.${background}`) ?? "",
        );
        if (!(ratio >= least(theme, kind))) {
          failing.push(`${theme} ${foreground} on ${background}: ${ratio.toFixed(2)}`);
        }
      }
    }
    expect(count).toBe(296);
    expect(failing).toEqual([]);
  });
});

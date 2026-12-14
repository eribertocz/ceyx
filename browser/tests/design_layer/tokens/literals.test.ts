import { describe, expect, test } from "vitest";

import { literalsIn } from "../../../scripts/design_literals/find.mjs";
import { runNode } from "../../contracts/node";

/** The check, from the folder `browser/`. */
const CHECK = "scripts/check-design-literals.mjs";

describe("component values (DSG-1.3, design system test case 1)", () => {
  test("dsg_1_3_a_component_with_a_literal_color_fails_and_names_it", async () => {
    const run = await runNode([CHECK, "tests/design_layer/tokens/literals"]);
    expect(run.status).toBe(1);
    expect(run.stderr).toBe(
      [
        "tests/design_layer/tokens/literals/Literal.svelte:2: 12px",
        "tests/design_layer/tokens/literals/Literal.svelte:6: #1463c9",
        "tests/design_layer/tokens/literals/Literal.svelte:7: 200ms",
        "tests/design_layer/tokens/literals/Literal.svelte:8: font-family: Inter, sans-serif",
        "",
      ].join("\n"),
    );
  });

  test("dsg_1_3_the_components_of_the_application_use_only_tokens", async () => {
    const run = await runNode([CHECK]);
    expect(run.stderr).toBe("");
    expect(run.status).toBe(0);
  });

  test("dsg_1_3_tokens_comments_and_a_bare_zero_are_not_literals", () => {
    const css = [
      "/* 12px in a comment */",
      "a { margin: 0; padding: var(--space-8); color: var(--color-text); }",
      "b { font-family: var(--font-family-interface); }",
    ].join("\n");
    expect(literalsIn("tokens.css", css)).toEqual([]);
  });

  test("dsg_1_3_colors_sizes_and_durations_in_every_form", () => {
    const css = "a { color: rgb(0 0 0); width: 1.5rem; transition: color 0.2s; fill: #fff; }";
    expect(literalsIn("a.css", css).map((found) => found.literal)).toEqual([
      "rgb(",
      "1.5rem",
      "0.2s",
      "#fff",
    ]);
  });

  test("dsg_1_3_only_the_styles_of_a_svelte_file_are_read", () => {
    const svelte = '<script>const width = "12px";</script>\n<p class="a">#1 of 3</p>';
    expect(literalsIn("A.svelte", svelte)).toEqual([]);
  });
});

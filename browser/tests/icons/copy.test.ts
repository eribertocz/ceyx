// The icons (DSG-8.1): Lucide, copied as SVG files at build time (technology 9.4), with a stroke
// of 1.5 px whatever their size.
import { describe, expect, test } from "vitest";

import { ICON_NAMES } from "../../src/icons/names";
import { fileSystem, runNode } from "../contracts/node";

/** The folder the copies of this test go to, from the folder `browser/`, under `target/`. */
const COPIES = "../target/icons-copy";

/** Copy the icons into the folder `name` of the copies and return its address. */
async function copiedIcons(name: string): Promise<URL> {
  const run = await runNode(["scripts/copy-icons.mjs", `${COPIES}/${name}`]);
  expect(run.stderr).toBe("");
  expect(run.status).toBe(0);
  return new URL(`../../${COPIES}/${name}/`, import.meta.url);
}

/** The text of the file `name` of `folder`. */
async function textOf(folder: URL, name: string): Promise<string> {
  const files = await fileSystem();
  return new TextDecoder().decode(files.readFileSync(new URL(name, folder)));
}

describe("the icons of Lucide (DSG-8.1)", () => {
  test("dsg_8_1_every_icon_of_the_application_is_copied_as_an_svg_file", async () => {
    const folder = await copiedIcons("names");
    const files = await fileSystem();
    expect(files.readdirSync(folder).sort()).toEqual(
      ICON_NAMES.map((name) => `${name}.svg`).sort(),
    );
  });

  test("dsg_8_1_an_icon_has_a_stroke_of_1_5_px_whatever_its_size", async () => {
    const folder = await copiedIcons("stroke");
    for (const name of ICON_NAMES) {
      const svg = await textOf(folder, `${name}.svg`);
      expect(svg).toContain('stroke-width="1.5"');
      expect(svg).not.toMatch(/<svg[^>]* (?:width|height)=/);
      const elements = svg.split("\n").slice(1, -2);
      expect(elements.length).toBeGreaterThan(0);
      for (const element of elements) {
        expect(element).toContain('vector-effect="non-scaling-stroke"');
      }
    }
  });

  test("dsg_8_1_the_same_lucide_gives_the_same_bytes", async () => {
    const first = await copiedIcons("first");
    const second = await copiedIcons("second");
    for (const name of ICON_NAMES) {
      expect(await textOf(first, `${name}.svg`)).toBe(await textOf(second, `${name}.svg`));
    }
  });
});

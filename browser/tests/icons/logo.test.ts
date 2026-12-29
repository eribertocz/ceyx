// The files of the logo of Ceyx (IDY-1.2, identity test cases 1 and 2): those of the specification,
// byte for byte, none drawn again in code; and the web manifest of the installed application, whose
// icons the build gives a name with their hash (IDY-1.6, test case 10).
import { describe, expect, test } from "vitest";

import { fileSystem, runNode } from "../contracts/node";

/** The files the maintainer gave. */
const GIVEN = new URL("../../../spec/interface/reference/logo/", import.meta.url);

/** Those of the application. */
const LOGO = new URL("../../src/icons/logo/", import.meta.url);

/** The source of the application. */
const SOURCE = new URL("../../src/", import.meta.url);

/** The manifest, which Ceyx writes: it is no drawing. */
const MANIFEST = "ceyx.webmanifest";

/** What a drawing of the logo holds and nothing else of the application does: its amber, its paths. */
const DRAWN = /#(?:fdb606|ffc345)|M40 117V104|M0 6\.75V5\.5/iu;

/** The text of the file at `address`. */
async function textOf(address: URL): Promise<string> {
  const files = await fileSystem();
  return new TextDecoder().decode(files.readFileSync(address));
}

/** The files under `folder`, at any depth. */
async function filesUnder(folder: URL): Promise<URL[]> {
  const files = await fileSystem();
  const found = files.readdirSync(folder).map(async (name) => {
    const address = new URL(name, folder);
    return files.statSync(address).isDirectory()
      ? filesUnder(new URL(`${name}/`, folder))
      : [address];
  });
  return (await Promise.all(found)).flat();
}

describe("the files of the logo (IDY-1.2)", () => {
  test("idy_1_2_the_test_case_2_each_file_has_the_bytes_the_maintainer_gave", async () => {
    const files = await fileSystem();
    const names = files.readdirSync(LOGO).filter((name) => name !== MANIFEST);
    expect(names.length).toBeGreaterThan(0);
    for (const name of names) {
      const [ours, given] = [LOGO, GIVEN].map((folder) =>
        files.readFileSync(new URL(name, folder)),
      );
      expect(ours, name).toEqual(given);
    }
  });

  test("idy_1_2_idy_1_3_no_drawing_of_the_logo_and_no_color_of_it_is_written_in_code", async () => {
    const holding: string[] = [];
    for (const address of await filesUnder(SOURCE)) {
      if (/\.(?:ts|svelte|css)$/u.test(address.pathname) && DRAWN.test(await textOf(address))) {
        holding.push(address.pathname);
      }
    }
    expect(holding).toEqual([]);
  });

  test("idy_3_2_the_moving_logo_is_in_the_two_waits_alone", async () => {
    const naming: string[] = [];
    for (const address of await filesUnder(SOURCE)) {
      if (address.pathname.endsWith(".svelte") && /"moving"/u.test(await textOf(address))) {
        naming.push(address.pathname.slice(SOURCE.pathname.length));
      }
    }
    expect(naming.toSorted()).toEqual(["shell/frame/Mark.svelte", "shell/notices/Waiting.svelte"]);
    // The mark moves where it is told to, which the hero of Sign-in alone does.
    const telling: string[] = [];
    for (const address of await filesUnder(SOURCE)) {
      if (
        address.pathname.endsWith(".svelte") &&
        /<Mark[^>]*isMoving/u.test(await textOf(address))
      ) {
        telling.push(address.pathname.slice(SOURCE.pathname.length));
      }
    }
    expect(telling).toEqual(["shell/signin/SignIn.svelte"]);
  });
});

describe("the installed application (IDY-1.6)", () => {
  test("idy_1_6_the_test_case_10_the_members_of_the_manifest", async () => {
    expect(JSON.parse(await textOf(new URL(MANIFEST, LOGO)))).toEqual({
      name: "Ceyx",
      short_name: "Ceyx",
      start_url: "/",
      scope: "/",
      display: "standalone",
      icons: [
        { src: "ceyx-icon-192.png", sizes: "192x192", type: "image/png" },
        { src: "ceyx-icon-512.png", sizes: "512x512", type: "image/png" },
        {
          src: "ceyx-icon-maskable-512.png",
          sizes: "512x512",
          type: "image/png",
          purpose: "maskable",
        },
      ],
    });
  });

  test("idy_1_6_the_page_links_the_manifest_and_the_icons_of_the_tab_and_of_a_phone", async () => {
    const page = await textOf(new URL("../../index.html", import.meta.url));
    for (const [relation, file] of [
      ["icon", "ceyx-favicon.svg"],
      ["apple-touch-icon", "ceyx-apple-touch-icon.png"],
      ["manifest", MANIFEST],
    ] as const) {
      expect(page).toMatch(new RegExp(`<link rel="${relation}"[^>]*/icons/logo/${file}"`, "u"));
    }
  });

  test("idy_1_6_the_test_case_10_each_icon_is_beside_the_manifest_with_its_hash_and_its_bytes", async () => {
    const folder = "tests/icons/built";
    const files = await fileSystem();
    const copied = "../target/installed";
    const copy = `require("node:fs").cpSync("${folder}", "${copied}", { recursive: true })`;
    const remove = `require("node:fs").rmSync("${copied}", { recursive: true, force: true })`;
    // The copy stands for a built application, which the last step of the build finishes.
    for (const step of [
      ["-e", `${remove};${copy}`],
      ["scripts/compress.mjs", copied],
    ]) {
      const run = await runNode(step);
      expect(run.stderr).toBe("");
      expect(run.status).toBe(0);
    }
    const built = new URL(`../../${copied}/`, import.meta.url);
    const assets = new URL("assets/", built);
    const names = files.readdirSync(assets);
    const manifests = names.filter((name) => name.endsWith(".webmanifest"));
    expect(manifests).toHaveLength(1);
    const [manifest = ""] = manifests;
    expect(manifest).toMatch(/^ceyx-[\w-]{8}\.webmanifest$/u);
    expect(await textOf(new URL("index.html", built))).toContain(`href="/assets/${manifest}"`);
    const { icons } = JSON.parse(await textOf(new URL(manifest, assets))) as {
      icons: { src: string }[];
    };
    expect(icons).toHaveLength(3);
    for (const { src } of icons) {
      expect(src).toMatch(/^ceyx-icon-[\w-]+-[\w-]{8}\.png$/u);
      const given = src.replace(/-[\w-]{8}\.png$/u, ".png");
      expect(files.readFileSync(new URL(src, assets))).toEqual(
        files.readFileSync(new URL(given, GIVEN)),
      );
    }
  });
});

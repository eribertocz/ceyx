// The chunk of Administration (NAV-15.10, PRF-3.24): nothing outside `browser/src/administration/`
// imports it, so that the composition alone loads it, and only when one of its addresses opens.
// Two parts are in the entry chunk: the view of folders, whose menu of an item Home draws, and the
// names of the areas, by which the Shell answers "Not found". A type is no part of a chunk.
import { describe, expect, test } from "vitest";

import { fileSystem, inRepository, type FileSystem } from "../contracts/node";

/** The source files under `folder`, a folder of the repository, by their path from it. */
function sourcesUnder(files: FileSystem, folder: string): string[] {
  const found: string[] = [];
  for (const name of files.readdirSync(inRepository(folder))) {
    const path = `${folder}/${name}`;
    if (files.statSync(inRepository(path)).isDirectory()) {
      found.push(...sourcesUnder(files, path));
    } else if (/\.(ts|svelte)$/u.test(name)) {
      found.push(path);
    }
  }
  return found;
}

/** The path `specifier` names from the file `path`, both from the root of the repository. */
function resolved(path: string, specifier: string): string {
  return new URL(specifier, `https://repository.invalid/${path}`).pathname.slice(1);
}

/** The parts of Administration the entry chunk holds (PRF-3.24). */
const IN_THE_ENTRY = ["folders/", "areas/areas"] as const;

/** The screens the root loads when they first open, each a chunk of its own (UXQ-6.3). */
const SCREENS = "browser/src/shell/screens/";

/** Whether `path` is a screen that is a chunk of its own. */
function isScreen(path: string): boolean {
  return path.startsWith(SCREENS) && path.endsWith("Screen.svelte");
}

/** The files `text` imports at once, as it names them: neither a type nor a chunk of its own. */
function importedAtOnce(text: string): string[] {
  return [...text.matchAll(/(?:import|export)\s+(?!type\b)[^;]*?from\s+["'](\.[^"']*)["']/gu)].map(
    (match) => match[1] ?? "",
  );
}

describe("the chunk of Administration (NAV-15.10)", () => {
  test("nav_15_10_nothing_outside_administration_imports_it", async () => {
    const files = await fileSystem();
    const administration = "browser/src/administration";
    const importers = sourcesUnder(files, "browser/src")
      .filter((path) => !path.startsWith(`${administration}/`) && !isScreen(path))
      .filter((path) => {
        const text = new TextDecoder().decode(files.readFileSync(inRepository(path)));
        return importedAtOnce(text).some((specifier) => {
          const target = resolved(path, specifier);
          const isPart = IN_THE_ENTRY.some((part) =>
            target.startsWith(`${administration}/${part}`),
          );
          return !isPart && (target === administration || target.startsWith(`${administration}/`));
        });
      });
    expect(importers).toEqual([]);
  });

  test("uxq_6_3_no_file_imports_a_screen_at_once", async () => {
    const files = await fileSystem();
    const sources = sourcesUnder(files, "browser/src");
    expect(sources.filter(isScreen)).toHaveLength(7);
    const importers = sources.filter((path) => {
      const text = new TextDecoder().decode(files.readFileSync(inRepository(path)));
      return importedAtOnce(text).some((specifier) => isScreen(resolved(path, specifier)));
    });
    expect(importers).toEqual([]);
  });

  test("nav_15_10_the_check_finds_an_import_of_administration", () => {
    expect(importedAtOnce('import A from "./a";\nexport * from "../b";')).toEqual(["./a", "../b"]);
    expect(importedAtOnce('import type { A } from "./a";\nimport("./b");')).toEqual([]);
    expect(resolved("browser/src/shell/Root.svelte", "../administration")).toBe(
      "browser/src/administration",
    );
    expect(resolved("browser/src/shell/home/a.ts", "../../administration/folders")).toBe(
      "browser/src/administration/folders",
    );
    expect(resolved("browser/src/server_client/calls/index.ts", "./administration")).toBe(
      "browser/src/server_client/calls/administration",
    );
  });
});

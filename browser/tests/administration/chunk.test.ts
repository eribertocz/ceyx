// The chunk of Administration (NAV-15.10): nothing outside `browser/src/administration/` imports
// it, so that the composition alone loads it, and only when one of its addresses opens.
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

describe("the chunk of Administration (NAV-15.10)", () => {
  test("nav_15_10_nothing_outside_administration_imports_it", async () => {
    const files = await fileSystem();
    const administration = "browser/src/administration";
    const importers = sourcesUnder(files, "browser/src")
      .filter((path) => !path.startsWith(`${administration}/`))
      .filter((path) => {
        const text = new TextDecoder().decode(files.readFileSync(inRepository(path)));
        return [...text.matchAll(/from\s+["'](\.[^"']*)["']/gu)].some((match) => {
          const target = resolved(path, match[1] ?? "");
          return target === administration || target.startsWith(`${administration}/`);
        });
      });
    expect(importers).toEqual([]);
  });

  test("nav_15_10_the_check_finds_an_import_of_administration", () => {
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

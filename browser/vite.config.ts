// The build of the browser application (technology 9.4): Vite with the Svelte plugin, Svelte in
// runes mode only. `npm run build` writes the application to `target/browser/`, the folder the
// server embeds (8.6), with a manifest that names each hashed file of the entry `index.html`, the
// entry document that links them.
// The same sources give the same bytes (ENG-4.1). Under Vitest (mode `test`), Svelte resolves to
// its browser build, so that the unit tests of components mount them in a document (CIN-1.4); the
// test files of components ask for that document (`@vitest-environment jsdom`). The version of the
// application, the `version` of `package.json`, is built in as `__CEYX_VERSION__` (ADM-11.2).
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";

const applicationFolder = fileURLToPath(new URL("../target/browser", import.meta.url));
const entry = fileURLToPath(new URL("index.html", import.meta.url));

/** The version of the application, from `package.json` (ADM-11.2). */
export const applicationVersion: string = (
  JSON.parse(readFileSync(new URL("package.json", import.meta.url), "utf8")) as { version: string }
).version;

export default defineConfig(({ mode }) => ({
  plugins: [svelte({ compilerOptions: { runes: true } })],
  define: { __CEYX_VERSION__: JSON.stringify(applicationVersion) },
  ...(mode === "test" ? { resolve: { conditions: ["browser"] } } : {}),
  build: {
    outDir: applicationFolder,
    emptyOutDir: true,
    manifest: "manifest.json",
    // Every picture is a file Ceyx serves: its policy refuses one written as `data:` (UXQ-5.6).
    assetsInlineLimit: 0,
    rollupOptions: { input: entry },
  },
}));

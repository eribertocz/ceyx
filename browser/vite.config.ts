// The build of the browser application (technology 9.4): Vite with the Svelte plugin, Svelte in
// runes mode only. `npm run build` writes the application to `target/browser/`, the folder the
// server embeds (8.6), with a manifest that names each hashed file of the entry `index.html`, the
// entry document that links them.
// The same sources give the same bytes (ENG-4.1). Under Vitest (mode `test`), Svelte resolves to
// its browser build, so that the unit tests of components mount them in a document (CIN-1.4); the
// test files of components ask for that document (`@vitest-environment jsdom`).
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";

const applicationFolder = fileURLToPath(new URL("../target/browser", import.meta.url));
const entry = fileURLToPath(new URL("index.html", import.meta.url));

export default defineConfig(({ mode }) => ({
  plugins: [svelte({ compilerOptions: { runes: true } })],
  ...(mode === "test" ? { resolve: { conditions: ["browser"] } } : {}),
  build: {
    outDir: applicationFolder,
    emptyOutDir: true,
    manifest: "manifest.json",
    rollupOptions: { input: entry },
  },
}));

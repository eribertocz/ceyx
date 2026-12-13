// The build of the browser application (technology 9.4): Vite with the Svelte plugin, Svelte in
// runes mode only. `npm run build` writes the application to `target/browser/`, the folder the
// server embeds (8.6), with a manifest that names each hashed file of the entry `src/main.ts`.
// The same sources give the same bytes (ENG-4.1).
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";

const applicationFolder = fileURLToPath(new URL("../target/browser", import.meta.url));
const entry = fileURLToPath(new URL("src/main.ts", import.meta.url));

export default defineConfig({
  plugins: [svelte({ compilerOptions: { runes: true } })],
  build: {
    outDir: applicationFolder,
    emptyOutDir: true,
    manifest: "manifest.json",
    rollupOptions: { input: entry },
  },
});

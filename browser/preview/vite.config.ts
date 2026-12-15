// The build of the preview of a pull request (CIN-3.6): the document and the entry of this folder,
// with Svelte in runes mode as the application builds it, written as static files to
// `target/preview/` with addresses relative to the document, so that they work under any origin.
// Built with `npx vite build --config preview/vite.config.ts` from `browser/`; the pull request
// uploads that folder as the artifact `preview`, which a workflow of `main` publishes.
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";

const previewFolder = fileURLToPath(new URL("../../target/preview", import.meta.url));

export default defineConfig({
  root: fileURLToPath(new URL(".", import.meta.url)),
  base: "./",
  plugins: [svelte({ compilerOptions: { runes: true } })],
  build: { outDir: previewFolder, emptyOutDir: true },
});

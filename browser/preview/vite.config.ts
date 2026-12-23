// The build of the preview of a pull request (CIN-3.6): the document and the entry of this folder,
// with Svelte in runes mode as the application builds it, written as static files to
// `target/preview/`. Their addresses start at the root of the origin, whatever it is, so that a
// screen opened at its own address loads them too; the host answers any other path with the
// document.
// Built with `npx vite build --config preview/vite.config.ts` from `browser/`; the pull request
// uploads that folder as the artifact `preview`, which a workflow of `main` publishes.
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";

const previewFolder = fileURLToPath(new URL("../../target/preview", import.meta.url));

export default defineConfig({
  root: fileURLToPath(new URL(".", import.meta.url)),
  plugins: [svelte({ compilerOptions: { runes: true } })],
  build: { outDir: previewFolder, emptyOutDir: true },
});

// The build of the preview of a pull request (CIN-3.6): the document and the entry of this folder, and
// the gallery of the types of panel (UXQ-3.1),
// with Svelte in runes mode as the application builds it, written as static files to
// `target/preview/`. Their addresses start at the root of the origin, whatever it is, so that a
// screen opened at its own address loads them too; the host answers any other path with the
// document.
// Built with `npx vite build --config preview/vite.config.ts` from `browser/`; the pull request
// uploads that folder as the artifact `preview`, which a workflow of `main` publishes.
// The icons are copied first, as the build of the application does (technology 9.4), and the
// version of the application is built in (ADM-11.2).
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { defineConfig, type Plugin } from "vite";

import { documentPolicy } from "../tests/policy";
import { applicationVersion } from "../vite.config";

const previewFolder = fileURLToPath(new URL("../../target/preview", import.meta.url));

/** The document at `path` of this folder: the application, and the gallery of its panels at `/gallery/`. */
function documentAt(path: string): string {
  return fileURLToPath(new URL(path, import.meta.url));
}
const copyIcons = fileURLToPath(new URL("../scripts/copy-icons.mjs", import.meta.url));

/** Copies the icons before anything is read. */
const icons: Plugin = {
  name: "copy-icons",
  config: () => {
    execFileSync(process.execPath, [copyIcons]);
  },
};

/** The document holds the policy the server sends with it (UXQ-5.6): the host sends none of ours. */
const policy: Plugin = {
  name: "policy",
  transformIndexHtml: () => [
    {
      tag: "meta",
      attrs: { "http-equiv": "Content-Security-Policy", content: documentPolicy() },
      injectTo: "head-prepend",
    },
  ],
};

export default defineConfig({
  root: fileURLToPath(new URL(".", import.meta.url)),
  plugins: [icons, policy, svelte({ compilerOptions: { runes: true } })],
  define: { __CEYX_VERSION__: JSON.stringify(applicationVersion) },
  build: {
    outDir: previewFolder,
    emptyOutDir: true,
    assetsInlineLimit: 0,
    rollupOptions: { input: [documentAt("index.html"), documentAt("gallery/index.html")] },
  },
});

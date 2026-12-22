// Serves the page made only for the tests in a real browser (TST-2.5 kinds 9 to 11): the folder
// `page/`, with Svelte in runes mode as the application builds it. The browser application mounts
// nothing yet, so the checks `image`, `interaction` and `accessibility` run against this page.
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";

import { applicationVersion } from "../../vite.config";
import { testPageHost, testPagePort } from "./server";

export default defineConfig({
  root: fileURLToPath(new URL("page", import.meta.url)),
  plugins: [svelte({ compilerOptions: { runes: true } })],
  define: { __CEYX_VERSION__: JSON.stringify(applicationVersion) },
  server: { host: testPageHost, port: testPagePort, strictPort: true },
});

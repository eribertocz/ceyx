// Serves the page made only for the tests in a real browser (TST-2.5 kinds 9 to 11): the folder
// `page/`, with Svelte in runes mode as the application builds it. The browser application mounts
// nothing yet, so the checks `image`, `interaction` and `accessibility` run against this page.
// It copies the icons first (DSG-8.1, technology 9.4), as they are not in the repository, and nothing
// writes them while it serves: a file read as it is written gives an icon that is not drawn.
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { defineConfig, type Plugin } from "vite";

import { applicationVersion } from "../../vite.config";
import { testPageHost, testPagePort } from "./server";

const copyIcons = fileURLToPath(new URL("../../scripts/copy-icons.mjs", import.meta.url));

/** Copies the icons before anything is read. */
const icons: Plugin = {
  name: "copy-icons",
  config: () => {
    execFileSync(process.execPath, [copyIcons]);
  },
};

export default defineConfig({
  root: fileURLToPath(new URL("page", import.meta.url)),
  plugins: [icons, svelte({ compilerOptions: { runes: true } })],
  define: { __CEYX_VERSION__: JSON.stringify(applicationVersion) },
  server: { host: testPageHost, port: testPagePort, strictPort: true },
});

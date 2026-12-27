// Builds and serves the page made only for the tests in a real browser (TST-2.5 kinds 9 to 11): the
// folder `page/`, with Svelte in runes mode as the application builds it, the modules the tests have it
// load, and the other documents they open, such as the application of the walks (UXQ-1). `vite build` writes them and `vite preview` serves them, each
// document under the policy of the server (UXQ-5.6): a development server writes the styles into the
// document, which the policy refuses.
// It copies the icons first (DSG-8.1, technology 9.4), as they are not in the repository, and nothing
// writes them while it builds: a file read as it is written gives an icon that is not drawn.
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { execFileSync } from "node:child_process";
import { get } from "node:http";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig, type Plugin } from "vite";

import { applicationVersion } from "../../vite.config";
import { applicationPolicy } from "../policy";
import { DOCUMENTS, MODULES, STREAMS, testPageHost, testPagePort, testsFolder } from "./server";

const copyIcons = fileURLToPath(new URL("../../scripts/copy-icons.mjs", import.meta.url));

/** Where the page is built. */
const BUILT = fileURLToPath(new URL("../../../target/test-page", import.meta.url));

/** The document of the test page, which answers every address of a screen. */
const TEST_PAGE = "/page/index.html";

/** Copies the icons before anything is read. */
const icons: Plugin = {
  name: "copy-icons",
  config: (_, { command, isPreview }) => {
    if (command === "build" && isPreview !== true) {
      execFileSync(process.execPath, [copyIcons]);
    }
  },
};

/** Answers the address of a screen with the test page, and leaves the address as it is. */
const screens: Plugin = {
  name: "screens",
  configurePreviewServer: (server) => {
    server.middlewares.use((request, _, next) => {
      const [path = "/", query] = (request.url ?? "/").split("?");
      if (!/\.\w+$/u.test(path)) {
        request.url = query === undefined ? TEST_PAGE : `${TEST_PAGE}?${query}`;
      }
      next();
    });
  },
};

/** Gives the event stream of another server of this machine, whose port the address names. */
const streams: Plugin = {
  name: "streams",
  configurePreviewServer: (server) => {
    server.middlewares.use(STREAMS, (request, answer) => {
      const port = Number(request.url?.slice(1));
      const { headers } = request;
      const asked = get({ host: testPageHost, port, path: "/api/v1/events", headers }, (stream) => {
        answer.writeHead(stream.statusCode ?? 502, stream.headers);
        stream.pipe(answer);
      });
      asked.on("error", () => answer.destroy());
      answer.on("close", () => asked.destroy());
    });
  },
};

export default defineConfig({
  root: testsFolder,
  plugins: [icons, streams, screens, svelte({ compilerOptions: { runes: true } })],
  define: { __CEYX_VERSION__: JSON.stringify(applicationVersion) },
  build: {
    outDir: BUILT,
    emptyOutDir: true,
    assetsInlineLimit: 0,
    // One style sheet, which every document links: a module a test has the page load brings none.
    cssCodeSplit: false,
    rollupOptions: {
      input: Object.fromEntries(
        [...DOCUMENTS, ...MODULES].map((file) => [
          file.replace(/\.\w+$/u, ""),
          join(testsFolder, file),
        ]),
      ),
      // The modules keep what they export: a test calls it.
      preserveEntrySignatures: "strict",
      output: {
        entryFileNames: ({ name }) =>
          name.endsWith("harness") ? "[name].js" : "assets/[name]-[hash].js",
      },
    },
  },
  preview: {
    host: testPageHost,
    port: testPagePort,
    strictPort: true,
    headers: { "Content-Security-Policy": applicationPolicy() },
  },
});

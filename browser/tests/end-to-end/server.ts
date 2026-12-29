// Where the page made only for the tests in a real browser is served (TST-2.5 kinds 9 to 11): on
// the loopback interface, at one fixed port, so that the configuration of Playwright and the one
// of Vite name the same address. The page is built, and served as the server serves the application,
// under its policy (UXQ-5.6), so that what the policy refuses is not drawn in a test either.
import { relative } from "node:path";
import { fileURLToPath } from "node:url";

/** The host of the test page: the loopback interface only. */
export const testPageHost = "127.0.0.1";

/** The fixed port of the test page; Vite fails rather than take another one. */
export const testPagePort = 4317;

/** The address of the test page. */
export const testPageAddress = `http://${testPageHost}:${testPagePort}`;

/** The folder of the tests in a real browser, the root of what is built. */
export const testsFolder: string = fileURLToPath(new URL(".", import.meta.url));

/** The documents the tests open, each built at its place in this folder. */
export const DOCUMENTS = [
  "gallery/index.html",
  "page/index.html",
  "shell/preferences/application.html",
  "shell/read_only/application.html",
  "walks/application.html",
] as const;

/** The modules a test has the test page load, each built at the address of {@link builtAddress}. */
export const MODULES = [
  "administration/harness.ts",
  "shell/announce/harness.ts",
  "shell/reload/harness.ts",
  "shell/session/harness.ts",
] as const;

/** The address of the module or the document `file`, beside the test whose address is `test`. */
export function builtAddress(file: string, test: string): string {
  const path = relative(testsFolder, fileURLToPath(new URL(file, test)));
  return `/${path.replaceAll("\\", "/").replace(/\.ts$/u, ".js")}`;
}

/** Where the server of the test page gives the event streams of the servers of a test. */
export const STREAMS = "/streams";

/** The address, on the server of the test page, of the event stream of the server at `port`. */
export function streamAddress(port: number): string {
  return `${STREAMS}/${String(port)}`;
}

/** The folder of the application, built as it is released for the test of its policy. */
export const applicationFolder: string = fileURLToPath(
  new URL("../../../target/test-application", import.meta.url),
);

// Starts the Shell itself on the test page, in the place of what the element `page` holds, with
// the environment of the browser, so that the session warning is drawn over the frame as the
// application draws it. The test page loads this module itself, so that the page stays as it is.
import { browserEnvironment, startShell } from "../../../../src/shell";

/** Starts the Shell on the element `page`. */
export async function startHarness(): Promise<void> {
  const target = document.getElementById("page");
  if (target === null) {
    return;
  }
  target.replaceChildren();
  await startShell(document, target, browserEnvironment());
}

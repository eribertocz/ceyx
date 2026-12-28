/**
 * The entry of the preview of a pull request (CIN-3.6, FLU-6.4, UXQ-5.4): the application as its
 * own entry starts it, with an invented company in the memory of the page in the place of a Ceyx
 * server, so that the maintainer uses every screen and sees every movement, on a phone too. What a
 * person does is kept until the page is loaded again. "Sign out" shows the Sign-in screen, and
 * "Sign in" comes back. `/?signed-out&issuers` and `/?issuers` are an installation with several
 * identity providers (REL-6.1, REL-6.2), `/?read-only` a server that is read-only (REL-6.3),
 * `/?slow` and `/?signed-out&slow` one that takes a while to open Ceyx and to leave it (IDY-3),
 * `/?nameless` an installation without a name, which has the mark of Ceyx (IDY-1.5), and
 * `/folders/f_north?others` shows what another person changes meanwhile (NAV-21.17).
 */
import { browserEnvironment, startShell } from "../src/shell";
import { SIGNED_OUT, SLOW, SLOW_TIME, previewPorts } from "./ports";

/** What the address of the preview asks for. */
const asked = new URLSearchParams(location.search);

/** The address the application leaves to, in the preview: out, or in again. */
function leave(address: string): void {
  const goes = (): void => location.replace(address === SIGNED_OUT ? address : "/");
  if (asked.has(SLOW)) {
    setTimeout(goes, SLOW_TIME);
  } else {
    goes();
  }
}

void startShell(document, document.body, {
  ...browserEnvironment(),
  // Whatever serves the preview, the application is served over HTTP/2 (ADM-8.11).
  timeline: [{ entryType: "navigation", nextHopProtocol: "h2" }],
  ports: previewPorts(asked),
  leave,
});

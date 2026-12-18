// The application at `/preferences` for the tests of the Preferences screen in a real browser: the
// Shell started as the entry of the application starts it, over the browser's own ports, so that
// each test answers the requests of the server itself (`preferences.ts`). The test page's server
// speaks HTTP/1.1, so the navigation is given as HTTP/2, as the frame's own fixture gives it, to
// draw the screen rather than the notice of ADM-8.11.
import { browserEnvironment, startShell } from "../../../../src/shell";

void startShell(document, document.body, {
  ...browserEnvironment(),
  timeline: [{ entryType: "navigation", nextHopProtocol: "h2" }],
  path: "/preferences",
});

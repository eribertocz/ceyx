// The application whose event stream comes over the network of the browser, for the tests of two
// servers (REL-6.4): every other request is answered in the page by the invented company, at the
// address `at` of its query. `events` is the address of the stream of its server.
import { browserEnvironment, startShell } from "../../../../src/shell";
import { ADMINISTRATOR, applicationPorts } from "../../../shell/screens/application";
import { libraryOf } from "../../administration/scenes";

const EVENTS = "/api/v1/events";

const asked = new URLSearchParams(location.search);
const at = new URL(asked.get("at") ?? "/", location.origin);
const stream = asked.get("events") ?? EVENTS;
const { ports: network, ...environment } = browserEnvironment();
const company = applicationPorts(libraryOf("home"), ADMINISTRATOR);

void startShell(document, document.body, {
  ...environment,
  ports: {
    ...network,
    fetch: (url, init) => (url === EVENTS ? network.fetch(stream, init) : company.fetch(url, init)),
  },
  timeline: [{ entryType: "navigation", nextHopProtocol: "h2" }],
  path: at.pathname,
  query: at.search,
});

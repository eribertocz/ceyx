// The application whose event stream comes over the network of the browser, for the tests of two
// servers (REL-6.4): every other request is answered in the page by the invented company, at the
// address `at` of its query.
import { browserEnvironment, startShell } from "../../../../src/shell";
import { ADMINISTRATOR, applicationPorts } from "../../../shell/screens/application";
import { libraryOf } from "../../administration/scenes";

const EVENTS = "/api/v1/events";

const at = new URL(new URLSearchParams(location.search).get("at") ?? "/", location.origin);
const { ports: network, ...environment } = browserEnvironment();
const company = applicationPorts(libraryOf("home"), ADMINISTRATOR);

void startShell(document, document.body, {
  ...environment,
  ports: {
    ...network,
    fetch: (url, init) => (url === EVENTS ? network : company).fetch(url, init),
  },
  timeline: [{ entryType: "navigation", nextHopProtocol: "h2" }],
  path: at.pathname,
  query: at.search,
});

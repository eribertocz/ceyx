// Where the page made only for the tests in a real browser is served (TST-2.5 kinds 9 to 11): on
// the loopback interface, at one fixed port, so that the configuration of Playwright and the one
// of Vite name the same address.

/** The host of the test page: the loopback interface only. */
export const testPageHost = "127.0.0.1";

/** The fixed port of the test page; Vite fails rather than take another one. */
export const testPagePort = 4317;

/** The address of the test page. */
export const testPageAddress = `http://${testPageHost}:${testPagePort}`;

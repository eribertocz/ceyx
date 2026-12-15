/**
 * The entry of the preview of a pull request (CIN-3.6, FLU-6.4): the application, composed with
 * the test implementation of the server client and its invented data instead of a Ceyx server.
 * It has no page of its own: it shows what the entry of the application mounts, so until the
 * Shell mounts a screen the preview is an empty document.
 */
import "../src/main";
import { ServerCalls } from "../src/server_client/calls/index";
import { testServerPorts } from "../src/server_client/test_server/index";

/** The calls of the preview to its test server, for the application to take once it asks. */
export const previewCalls = new ServerCalls(testServerPorts());

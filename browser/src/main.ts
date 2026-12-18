/**
 * The entry of the browser application (8.6): it mounts the Shell, which composes the screens,
 * into the body of the document.
 */
import { browserEnvironment, startShell } from "./shell";

void startShell(document, document.body, browserEnvironment());

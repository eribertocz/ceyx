/// <reference types="node" />
/**
 * The policy the server sends with the document of the application (ADM-8.9), read from the source of
 * the server, so that the application is tested, measured and shown in the preview under the same one
 * (UXQ-5.6).
 */
import { readFileSync } from "node:fs";

/** The source of the server that holds the policy. */
const SOURCE = new URL("../../crates/http_server/src/security.rs", import.meta.url);

/** The constant of the policy: its text, on as many lines as it takes. */
const CONSTANT = /const APPLICATION_POLICY: &str = "(?<policy>[^"]+)";/u;

/** What only a header may say: a browser ignores it in the document. */
const HEADER_ALONE = "frame-ancestors";

/** The value of the header `Content-Security-Policy` of the document of the application. */
export function applicationPolicy(): string {
  const policy = CONSTANT.exec(readFileSync(SOURCE, "utf8"))?.groups?.["policy"];
  if (policy === undefined) {
    throw new Error("the server has no APPLICATION_POLICY");
  }
  // A line of a Rust string that ends with a backslash goes on at the first word of the next one.
  return policy.replaceAll(/\\\n\s*/gu, "");
}

/** The same policy as a document says it, for a host that sends no header of ours. */
export function documentPolicy(): string {
  const directives = applicationPolicy().split("; ");
  return directives.filter((directive) => !directive.startsWith(HEADER_ALONE)).join("; ");
}

// The policy the tests, the measurements and the preview use is the one of the server (UXQ-5.6).
import { expect, test } from "vitest";

import { applicationPolicy, documentPolicy } from "./policy";

test("uxq_5_6_the_policy_is_read_whole_from_the_server", () => {
  const directives = applicationPolicy().split("; ");
  expect(directives[0]).toBe("default-src 'none'");
  expect(directives).toContain("img-src 'self'");
  expect(directives.at(-1)).toBe("require-trusted-types-for 'script'");
  expect(applicationPolicy()).not.toMatch(/\\|\s{2}|data:/u);
});

test("uxq_5_6_a_document_says_all_but_what_only_a_header_may_say", () => {
  expect(applicationPolicy()).toContain("; frame-ancestors 'none'");
  expect(applicationPolicy().replace("; frame-ancestors 'none'", "")).toBe(documentPolicy());
});

/**
 * Whose person someone is, where people sign in with several identity providers (REL-6.2): the host
 * of theirs, which tells apart two people of the same name (REL-5.2).
 */
import type { PersonIdentity } from "../../server_client/calls/index";

/** The host of the identity provider of `id`, with its port when it has one. */
export function hostOf(id: PersonIdentity): string {
  return URL.parse(id.issuer)?.host ?? id.issuer;
}

/**
 * Where a button of the Sign-in screen goes (NAV-13.2, REL-6.1): `GET /signin`, with the place to
 * come back to after signing in, the current path (CON-45.1, SGN-3.3), and with several identity
 * providers the `id` of the one chosen (REL-5.4).
 */
import type { InstallationDocument } from "../../server_client/calls/index";

/** An identity provider people sign in with, when there are several (REL-5.8). */
export type Issuer = NonNullable<InstallationDocument["issuers"]>[number];

/** The address that starts a sign-in with `issuer`, if there are several, that comes back to `path`. */
export function signInAddress(path: string, issuer?: Issuer): string {
  const parameters = new URLSearchParams({ place: path });
  if (issuer !== undefined) {
    parameters.set("issuer", issuer.id.text);
  }
  return `/signin?${parameters.toString()}`;
}

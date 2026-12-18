/**
 * Where the button of the Sign-in screen goes (NAV-13.2): `GET /signin`, with the place to come
 * back to after signing in, the current path (CON-45.1, SGN-3.3).
 */

/** The address that starts a sign-in that comes back to `path`. */
export function signInAddress(path: string): string {
  return `/signin?${new URLSearchParams({ place: path }).toString()}`;
}

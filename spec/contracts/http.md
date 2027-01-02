# 11.8 The HTTP binding of the web door and the program door

How the contracts of this chapter travel over HTTP: routes, headers, status codes, cursors,
the framing of a panel call, the event stream and downloads. The two doors (8.5) carry the
same documents (CON-1.10); nothing here adds a field to a contract.

## CON-26 General

- **CON-26.1.** Sections CON-26 to CON-35 are the binding. A rule elsewhere that cites
  "CON-26" for one matter means the section this table names:

| Matter | Section | Matter | Section |
|---|---|---|---|
| Routes of the web door | CON-27 | Cursors and paging | CON-31 |
| Routes of the program door | CON-28 | Framing of a panel call | CON-32 |
| Headers: anti-forgery, exempt routes, contract version, cache, compression | CON-29 | Event stream | CON-33 |
| Status codes and the `type` of an error | CON-30 | Downloads, files and one-use addresses | CON-34 |
| | | The model through Ceyx | CON-35 |

- **CON-26.2.** Ceyx serves HTTP/1.1 and HTTP/2 over TLS (ADM-8.3). The browser application
  needs HTTP/2 between the browser and Ceyx or its proxy: with HTTP/1.1 it shows the notice of
  ADM-8.11 and opens no dashboard.
- **CON-26.3.** Bodies are JSON in UTF-8 (`application/json`), one document of the contract
  the route names, except where a route names another type (CON-32, CON-33, CON-34, EXP-7.8). A body
  of a contract carries `contract` and `contract_version` (CON-1.1). A request body is at
  most 4 MiB, or the limit of its contract when smaller; over it the answer is
  `CYX_HTTP_BODY_TOO_LARGE`, before the body is read further (CON-1.13). A body that is not
  JSON in UTF-8 and NFC, or not of the type the route takes, answers `CYX_HTTP_BODY_INVALID`.
- **CON-26.4.** Paths hold only identifiers Ceyx created and names of this binding. A value a
  person chose (a filter value, a search text, a member, a password, a link secret) travels
  in a body or a header, never in a path or a query string (PRI-15, CON-8.5).
- **CON-26.5.** The routes of CON-27 and CON-28 are a closed list. Any other path, or a method
  a path does not have, answers `CYX_HTTP_ROUTE_NOT_FOUND`, the same in both cases. A test
  enumerates the routes the server registers and fails when one is missing from the tables or
  lacks its check of CON-29.2.
- **CON-26.6.** An act on a state (`on`, CON-16.9) is sent in the body, never as a
  precondition header; `try` (CON-17.4) is a boolean of the body.
- **CON-26.7.** A route that depends on a later version answers `CYX_NOT_YET_AVAILABLE` (RDM-4.1)
  and is still listed. The column "From" of CON-27.1 and CON-27.3 gives the version of each route; a
  public route (CON-27.2) is from 0.16.0, a route of the program door (CON-28) from 0.15.0, or from
  its own version when later. The error carries that version in `available_in` (CON-13.9).
- **CON-26.8.** A request is checked in this order, and the first check that fails answers:
  1. the limits of CON-29.11;
  2. under `/api`: the header of CON-29.1, then, with a cookie, the origin of CON-29.3;
  3. the route (CON-26.5): the path, then the method;
  4. under `/api` and `/program`: the contract version (CON-29.4);
  5. the version of the route (CON-26.7);
  6. the check of the route: the session (SGN-4), the link (CON-27.2), the token (CON-28) or
     the check of CON-29.2; then the limit of requests of the person (ADM-5.6); then the role,
     then the body (CON-26.3).

## CON-27 Routes of the web door

- **CON-27.1.** The API of the browser application, under `/api/v1`. Every route needs the
  session cookie (SGN-4) and the header of CON-29.1. "Who" is the action of ROL-2.5 the route
  needs; "—" means any signed-in person, on what is their own. Each identifier in braces is
  an `id` or an identity of the contracts:

| Method and path | Body | Answer | Who | From |
|---|---|---|---|---|
| `GET /capabilities` | — | `ceyx.capabilities` | — | 0.2.0 |
| `GET /me` | — | `ceyx.person` | — | 0.2.0 |
| `PATCH /me` | `on` and the preferences, favorites or pinned items changed | `ceyx.person` | — | 0.2.0 |
| `GET /me/sessions`; `DELETE /me/sessions/{session}` | — | `ceyx.sessions` (CON-44); 204 | `own_activity` | 0.2.0 |
| `GET /folders` (`parent`, `trash`, `after`, `limit`); `GET /folders/{folder}` | — | `ceyx.page` of `ceyx.folder` (CON-64); `ceyx.folder` | `view` | 0.3.0 |
| `POST /folders` | `ceyx.library_request` `create_folder` (CON-62) | `ceyx.folder`, 201 | `folders` | 0.3.0 |
| `POST /folders/{folder}/acts` | `ceyx.library_request`: an act of CON-17.10 (CON-62) | `ceyx.folder`, or `ceyx.access_preview` (CON-63) | Per act | 0.3.0 |
| `GET /entries` (`folder`, `kind`, `order`, `trash`, `broken`, `after`, `limit`) | — | `ceyx.page` of `ceyx.entry` (CON-64) | `view` | 0.3.0 |
| `POST /search` | `ceyx.library_request` `search` (CON-65) | `ceyx.page` of `ceyx.entry`, and of `ceyx.search_entry` from 0.17.0 (CON-24) | `view` | 0.3.0 |
| `POST /entries` | A way of CON-16.11: `ceyx.library_request` (CON-62), or the file of `import` (EXP-7.2) | `ceyx.entry`, 201 | Per way | 0.3.0 |
| `GET /entries/{entry}` | — | `ceyx.entry` | `view` | 0.3.0 |
| `POST /entries/{entry}/acts` | `ceyx.library_request`: an act of CON-16.12 (CON-62) | `ceyx.entry`, `ceyx.access_preview` (CON-63), or the file of `download_definition` (EXP-7.11) | Per act | 0.3.0 |
| `GET /entries/{entry}/versions` (`after`, `limit`) | — | `ceyx.page` of `ceyx.entry_version` (CON-68) | `view`; summaries need `edit` | 0.5.0 |
| `GET /entries/{entry}/versions/{version}` | — | `ceyx.dashboard` or `ceyx.panel`, after Delivery | `view` | 0.5.0 |
| `GET /entries/{entry}/draft` | — | The current draft (STO-6.2), after Delivery; the published version when there is no other | `edit` | 0.5.0 |
| `POST /entries/{entry}/edits` | `ceyx.edit` | The answer of CON-5 | `edit` | 0.10.0 |
| `POST /entries/{entry}/images` | The bytes of one image (PNG, JPEG or WebP), within the limits of CON-3.13 | `{ "id": … }`, the `id` that `add_image` names (CON-5); checked by the door `images/` | `edit` | 0.10.0 |
| `POST /entries/{entry}/check` | `ceyx.library_request` `check` (CON-62) | `ceyx.check_report` | `edit` | 0.5.0 |
| `POST /intents` | `ceyx.intent` | `ceyx.panel` | `edit` | 0.15.0 |
| `GET /entries/{entry}/versions/{version}/images/{image}` | — | The image (CON-34.5) | `view` | 0.8.0 |
| `GET /entries/{entry}/views`; `POST /entries/{entry}/views` | —; `name` and a `ceyx.view_state` | The person's views; `ceyx.entry`, 201 | `personal_views` | 0.9.0 |
| `POST /views/{view}/acts` | `rename`, `delete`, `set_start`, `save`; `on` | `ceyx.entry` | `personal_views` | 0.9.0 |
| `POST /states`; `GET /states/{state}` | A `complete` `ceyx.view_state`; — | Its identifier; the state (CON-8.6) | `view` on its dashboard | 0.7.0 |
| `POST /opens` | `dashboard`, `version`, `view`, `screen`, `as_of` | `ceyx.opening`, 201 | `view` | 0.5.0 |
| `DELETE /opens/{open}` | — | 204 | Its owner | 0.5.0 |
| `POST /opens/{open}/panels` | `ceyx.panel_request` | The framed answers (CON-32) | `view`; parts and view fields as `interact`, `explore`, `what_changed` allow | 0.5.0 |
| `DELETE /opens/{open}/calls/{call}/asks/{ask}` | — | 204 always (CON-9.5) | Its owner | 0.5.0 |
| `POST /opens/{open}/exports` | `ceyx.export_request` | A download address, or `export` and `state` (CON-11.8), 202 | `export` | 0.8.0 |
| `GET /exports/{export}`; `DELETE /exports/{export}` | — | `state` and, when ready, a download address; 204 | Its owner | 0.8.0 |
| `GET /opens/{open}/receipt`; `POST /receipts/verify`; `POST /receipts/compare` | As RCT-4 | As RCT-4 | `receipt` | 0.8.0 |
| `GET /events` | — | The event stream (CON-33) | — | 0.2.0 |
| `GET /model/…` and `POST /model/…` | CON-35 | CON-35 | `model_explorer`; with `edit` also from the editor | 0.10.0 |
| `GET /activity` (`person`, `object`, `act`, `outcome`, `from`, `to`, `after`) | — | List of `ceyx.activity_record` | `activity`; one's own with `own_activity` | 0.3.0 |
| `GET /links`; `POST /links`; `GET /links/{link}`; `POST /links/{link}/acts` | —; `create_link`; —; an act of CON-18.13 | `ceyx.public_link` (without hashes); on creation and renewal also the address, once | `public_links` | 0.16.0 |
| `POST /downloads` | The route and body of a file route | A one-use address (CON-34.2) | As the file route | 0.8.0 |
| `GET /maps/{resource}/…` | — | Map resources (MAP-3, CON-34.6) | `view` | 0.14.0 |
| `POST /host/{module}/relay`; `POST /host/{module}/mount` | CON-22.8; the piece | The module's answer; a mount address (CON-20.11) | The module's permission (ROL-2.4) | 0.17.0 |
| `GET /admin/…`, `POST /admin/…`, `DELETE /admin/…` | The areas of ADM-3: the routes of CON-67.1 in 0.3.0; resources and modules from their versions | As CON-67.1 | `people`, `resources`, `operate`, `library_admin`, `activity` | 0.3.0 |

- **CON-27.2.** A public link uses the routes of this table marked here, under
  `/api/v1/public` instead of `/api/v1`: `GET /capabilities`; `POST /opens` (without
  `dashboard` and `version`: the link pins them); `DELETE /opens/{open}`;
  `POST /opens/{open}/panels`; the cancel route; the image route as `GET /images/{image}`;
  `GET /maps/{resource}/…`; `GET /opens/{open}/receipt`; and, with `allow_export`, the export
  and download routes. Two more exist only there: `POST /api/v1/public/enter` (body:
  `password`, optional; answers the pinned dashboard after Delivery and sets the cookie of
  CON-18.9) and `GET /api/v1/public/dashboard`. Every request carries the link secret in the header `Ceyx-Link`
  (CON-29.10) and needs no session.
- **CON-27.3.** Routes outside `/api`, each with its own check (CON-29.2):

| Method and path | Serves | From |
|---|---|---|
| `GET /`, and every other `GET` path outside `/api`, `/program` and the paths of this table | The entry document of the browser application, the same for every path; the application says when a path names no screen (NAV-8) | 0.2.0 |
| `GET /assets/{file}` | The hashed static files of every live version (ADM-8.7) | 0.2.0 |
| `GET /public` | The entry document of a public page; the secret is in the fragment (CON-29.10) | 0.16.0 |
| `GET /signin`, `GET /signin/return`, `POST /signout`, `POST /backchannel-logout` | Sign-in and sign-out (SGN-3, SGN-7) | 0.2.0 |
| `GET /signin/return/{issuer}` | The return of every issuer but the first (REL-5.5) | 0.4.0 |
| `GET /healthz`, `GET /readyz` | "Alive" and "ready" (ADM-6.1): the status code only | 0.2.0 |
| `GET /installation` | `ceyx.installation` (CON-43) | 0.2.0 |
| `GET /brand/{identity}` | A logo or typeface file of the brand (CON-43.3) | 0.2.0 |
| `GET /.well-known/oauth-protected-resource` | The resource metadata of RFC 9728 for the program door (SGN-8) | 0.15.0 |
| `GET /.well-known/ceyx-keys` | The key set of SGN-11, as a JWK Set: each key of `keys.signing` as the JWK of its public key only, with `kid`, `alg` (`EdDSA` or `ES256`) and `use` `sig`, in the order of the configuration | 0.3.0 |
| `GET /contracts/{version}/…`, `GET /tokens/{version}/…` | The schemas, examples and test kit (CON-1.20); the design tokens (CON-23) | 0.3.0 |
| `GET /pieces/{mount}/…` | Piece files under a mount address (CON-20.11) | 0.17.0 |
| `GET /downloads/{download}` | A one-use download (CON-34.2) | 0.8.0 |

- **CON-27.4.** **The published contracts and tokens** (CON-1.20). `{version}` is the version
  of the release of the server that answers, as `MAJOR.MINOR.PATCH`; a server answers no
  other version. Under `/contracts/{version}/` the paths are those of the folder `contracts/`
  of the repository at that release: `schemas/<contract>.schema.json`,
  `examples/<contract>/<file>.json` and `test-kit/<contract>/<file>.json`. Under
  `/tokens/{version}/` there is one file, `ceyx.design_tokens.json` (CON-23). Each is served
  as `application/json`, with the policy of an answer in JSON (ADM-8.9) and the cache of
  CON-29.7, and needs no session. Another version, and a path that names no file, answer
  `CYX_HTTP_ROUTE_NOT_FOUND`.

## CON-28 Routes of the program door

- **CON-28.1.** The program door serves, under `/program/v1`, the routes of CON-27.1 with the
  same paths, bodies and answers, except those of CON-28.3. Every request carries
  `Authorization: Bearer` with the person's token (SGN-8.1); the door reads no cookie and sets
  none, and needs no header of CON-29.1.
- **CON-28.2.** A route answers what the person's role and the token's scope allow (SGN-8.3):
  `ceyx:read` opens the routes whose "Who" is `view`, `interact`, `receipt`, `explore`,
  `what_changed`, `export`, `model_explorer`, `personal_views`, `favorites` or
  `own_activity`; `ceyx:edit` adds `create`, `edit`, `library` and `download_definition`. A
  scope missing answers `CYX_SIGN_SCOPE`.
- **CON-28.3.** Not on the program door: the acts of CON-16.20, `set_grants`, every route of
  links, `/admin`, `/host`, `/public`, `/me/sessions`, `PATCH /me`, sign-in and sign-out.
  They answer `CYX_LIB_PROGRAM_NOT_ALLOWED` where the path exists on the web door.
- **CON-28.4.** A refused token answers 401 with `WWW-Authenticate: Bearer` and the address of
  the resource metadata (RFC 9728), and the error of SGN-8 in the body.
- **CON-28.5.** The program door has the same limits of use as the browser (ADM-5), counted
  on the same person, and the same queue (CON-9.13). Its event stream and its panel calls use
  the same framing; a program that cannot read frames asks one panel per call with
  `Accept: application/json` and receives the one `ceyx.panel_result` as a JSON body when it
  is below the thresholds of PRF-3.15, else `CYX_HTTP_NOT_ACCEPTABLE`.
- **CON-28.6.** The documentation of the program door is generated from the schemas and from
  the tables of this chapter (CON-1.11), as an OpenAPI 3.1 document published with the test
  kit (CON-1.20).

## CON-29 Headers

- **CON-29.1.** The anti-forgery header is `Ceyx-Request`. The browser application sends it
  on every request to `/api`, with the value `act` when an act of the person caused the
  request and `auto` when a timer, a reconnection, a retry or screen mode did (SGN-4.8). A
  request to `/api` without it, or with another value, is refused with
  `CYX_HTTP_HEADER_MISSING` before anything else is read. A page of another site cannot set
  it without a preflight, and Ceyx allows no other origin (8.2).
- **CON-29.2.** The routes exempt from CON-29.1 are this closed list, each with its own check:

| Route | Its check |
|---|---|
| `GET /signin`, `GET /signin/return`, `GET /signin/return/{issuer}` | The attempt cookie and `state` (SGN-3.2, SGN-3.5) |
| `POST /backchannel-logout` | The logout token only; never any cookie (SGN-7.2) |
| `POST /signout` | The session cookie and a same-origin `Origin` header |
| `GET /healthz`, `GET /readyz`, the two `/.well-known` routes, `/contracts`, `/tokens`, `GET /installation`, `GET /brand/{identity}` | Public and read-only; no cookie is read |
| `GET /`, the screen paths, `GET /public`, `GET /assets/{file}` | Static; no session is read and nothing depends on who asks |
| `GET /pieces/{mount}/…` | The mount address (CON-20.11); no cookie is read |
| `GET /downloads/{download}` | The one-use address (CON-34.2) |
| Every route of `/program/v1` | The bearer token; no cookie is read |

- **CON-29.3.** Besides the header, every request to `/api` with a cookie is refused with
  `CYX_HTTP_ORIGIN` when its `Origin` is present and is not Ceyx's own, or when
  `Sec-Fetch-Site` is present and is neither `same-origin` nor `none`.
- **CON-29.4.** The contract major version travels in `Ceyx-Contract-Version` (CON-1.17), an
  integer, on every request to `/api` and `/program`; the answer repeats it. Absent: the
  newest the server supports is used; an answer given before this check, or refusing it,
  carries the newest. Any value but the decimal digits of a supported major is not supported. A major the server does not support answers
  `CYX_HTTP_VERSION_UNSUPPORTED`, with the supported ones in `accepted`.
- **CON-29.5.** Every answer carries `Ceyx-Request-Id` (ERR-6.1), also when it fails. A
  caller may send `traceparent` (W3C Trace Context); Ceyx joins its trace and never trusts
  any other identifier a caller sends.
- **CON-29.6.** Identity. An answer that is one stored or computed document with an identity
  (capabilities, a version, an entry, a folder, the catalog) carries it as a strong `ETag`;
  the same route with an equal `If-None-Match` answers 304 with no body. This is the only
  conditional request; acts never use `If-Match` (CON-26.6).
- **CON-29.7.** Cache. Every answer of `/api`, `/program`, `/downloads` and `/pieces` carries
  `Cache-Control: no-store`. `GET /assets/{file}` and map resources named by their checksum
  carry `Cache-Control: public, max-age=31536000, immutable`. The entry documents carry
  `Cache-Control: no-cache`, and so do the files of `/contracts` and `/tokens` (CON-27.4). An
  error answer, on any path, carries `no-store`. No other value is used.
- **CON-29.8.** Compression. Static files are compressed at build time (Brotli and gzip) and
  served by `Accept-Encoding`. A JSON answer of 1 KiB or more is compressed with gzip when
  the caller accepts it. Event streams are never compressed by Ceyx; Arrow frames and exports
  follow CON-29.12.
- **CON-29.9.** Language. `Accept-Language` chooses nothing in an answer of a contract: errors
  carry the fixed English message and the interface writes the words (CON-13.6). The server
  passes the person's interface language to Accipiter for the labels of the model (Accipiter
  DIS-10.2).
- **CON-29.10.** The address of a public link is `/public#k=` and the secret in base64url (43
  characters). The fragment never reaches a server; the public page sends the secret in the
  header `Ceyx-Link` on each request, so it is in no path, query string, log or `Referer`
  (PRI-15). The header is never logged (ADM-6.3).
- **CON-29.11.** Limits (constants): a header line at most 8 KiB; all headers of a request
  at most 32 KiB; a path at most 2 048 characters. Over them: 431 or 414 with no body. The
  path is checked first, then each line, then the total; a header line is its name, `: ` and
  its value.
- **CON-29.12.** Arrow frames and exports are never compressed by Ceyx: Arrow streams pass as
  Accipiter sent them.
- **CON-29.13.** Connections (constants). A connection that has not finished its TLS handshake
  10 seconds after it was accepted is closed. At most 4 096 connections are open at once; while
  that many are open, the server accepts no new one and leaves it in the queue of the system.
  When accepting a connection fails, the server waits 100 milliseconds before it accepts again
  and keeps serving the connections already open. None of these writes an answer.

## CON-30 Status codes

- **CON-30.1.** An error answers the status ERR-2 gives its class, with the body of ERR-2.1
  (`application/problem+json`): the `ceyx.error` fields, plus `type`
  (`urn:ceyx:error:` and the code in lower case), `title` (the `message`) and `status`.
  `retry_after_seconds` is also sent as the header `Retry-After`.
- **CON-30.2.** Success uses only these:

| Status | When |
|---|---|
| 200 | A document, a list, the framed answers of a panel call, an event stream, a file |
| 201 | An item was created; the body is its document |
| 202 | A long export was accepted (CON-11.8) |
| 204 | Done, with no document to return |
| 304 | CON-29.6 |

- **CON-30.3.** No redirect status is used, except 302 by `GET /signin` toward the identity
  provider and 303 by `POST /signout` toward its sign-out (SGN-7.1). `GET /signin/return` answers a page of Ceyx's own that navigates to the kept
  path, so that the first request with the session cookie is same-site (SGN-3).
- **CON-30.4.** A panel call that was accepted answers 200 even when every ask fails: each
  failure is the `error` of its own answer (CON-13.10). The status is an error only when the
  call itself is refused (session, header, body, opening).
- **CON-30.5.** `not_found` for an item, a route and a method have the same status and the
  same body form; nothing tells them apart but the code (CON-13.4).

## CON-31 Cursors and paging

- **CON-31.1.** A list answers `items` and, when more remain, `after`: an opaque text of at
  most 2 048 characters. The next page is asked with `after` in the same route, with the same
  other parameters; changed parameters with an old cursor answer `CYX_HTTP_CURSOR_INVALID`.
- **CON-31.2.** A cursor holds the order key and the `id` of the last item delivered and a
  check value: the HMAC-SHA-256 (RFC 2104) of the cursor under the key that is the HMAC-SHA-256
  of the ASCII bytes `ceyx cursor` under the first key of `keys.sessions` (CFG-3.24), checked
  with the key made the same way from each key of the list. It holds no value of the business and nothing of another person. The check
  value also covers the route and the person (issuer, `sub`): in another, or with another, it fails. A cursor of the order `name` also holds the language of the interface it was made in (CNV-4.3):
  used in another, it is `CYX_HTTP_CURSOR_INVALID`. A cursor that fails its check, or is older than 24 hours, is
  `CYX_HTTP_CURSOR_INVALID`. Any server reads a cursor any server wrote.
- **CON-31.3.** A page has `limit` items: 50 by default, 200 at most. Paging is by key, never
  by position: an item created or removed between two pages is neither repeated nor does it
  hide another. No list answers a total count unless its rule says so (CON-16.4).
- **CON-31.4.** The cursors of pivot headers and blocks (CON-9.9) have the same form and also
  name the opening; they end with it.
- **CON-31.5.** A parameter of the address of a list or of a search that the route does not
  name, that is given twice, or whose value is outside its form (an `order` or a `kind` not
  listed, a `limit` outside 1 to 200, a `trash` that is not `true` or `false`, a `folder` that is
  not an `id`) is refused with `CYX_HTTP_PARAMETER_INVALID`, which names the parameter in
  `location.pointer` as `/<name>` (CON-13.3). A well-formed `folder` that does not exist, or may not be seen, is
  `CYX_LIB_NOT_FOUND` (CON-13.4).

## CON-32 A panel call

- **CON-32.1.** One `ceyx.panel_request` is one request, and its answers come in one response
  of type `application/vnd.ceyx.frames`, as frames in the order in which the answers
  complete, not the order asked. The browser gives the call a name in the header `Ceyx-Call`
  (1 to 64 characters), used only to cancel (CON-9.5).
- **CON-32.2.** A frame is 9 bytes of header and a payload: 1 byte `kind`, 4 bytes `ask` (the
  position of the ask in `asks`, from 0, unsigned, big-endian) and 4 bytes `length` of the
  payload (unsigned, big-endian, at most 1 MiB). The kinds:

| Kind | Name | Payload |
|---|---|---|
| 1 | `result` | A whole `ceyx.panel_result` as JSON (CON-10.2). One per ask, and no other frame for that ask |
| 2 | `head` | JSON: the members of CON-10.16 |
| 3 | `rows` | The next bytes of the Arrow IPC stream of that ask, exactly as Accipiter sent them |
| 4 | `tail` | JSON: the members of CON-10.17 |
| 5 | `beat` | Empty; `ask` is 0. Sent when no frame left for 15 seconds |
| 6 | `end` | JSON: `{"answered":10}`, how many asks were answered (integer 0 to 120), and no other member. An ask that was cancelled (CON-9.5) and got no whole answer is not counted. The last frame of every call |

- **CON-32.3.** Frames of different asks may alternate; the frames of one ask keep their
  order (`head`, `rows`…, `tail`). At most 4 asks have an open `rows` sequence at once per
  opening (PRF-3.15); the others wait whole in the queue.
- **CON-32.4.** A response that ends without `end`, an `end` that gives another number than the asks
  answered, a `rows` sequence without its `tail` or a fifth one open (those of asks it cancelled do
  not count), a frame out of order, an unknown kind or a wrong length make every answer not yet
  completed invalid: the browser draws none of them and asks again under PRF-5.2, as for an ask it
  did not cancel and a good `end` leaves without an answer. An answer already completed stays valid.
- **CON-32.5.** The browser hands rows to drawing only after the `tail` says `verified`
  (CON-10.2), and holds a stream whole only within PRF-3.12.
- **CON-32.6.** The server ends a call at the time of PRF-4.11: each ask still pending gets
  its `result` with the timeout error, then `end`.

## CON-33 The event stream

- **CON-33.1.** `GET /events` answers `text/event-stream` in the format of Server-Sent Events
  (PRI-23): each `ceyx.event` is one message with `id` (the cursor, CON-14.2), `event` and
  `data` (the JSON of CON-14.5). The browser reads it with `fetch` streaming, never with
  `EventSource`, so that the header of CON-29.1 (value `auto`) is sent.
- **CON-33.2.** The receiver sends the last `id` it saw in `Last-Event-ID`. The server replays
  as CON-14.2 says, or sends `resync` first.
- **CON-33.3.** The server writes a comment line (`:`) every 20 seconds, so that no proxy
  closes an idle stream; a receiver that sees nothing for 45 seconds reconnects.
- **CON-33.4.** A receiver reconnects after a random delay of 0 to 10 seconds, doubled after
  each failure up to 60 seconds, with the header value `auto`. A server that is stopping
  (ADM-8.6) ends its streams with the comment `: closing`; receivers apply the same delay, so
  they do not return at one instant.
- **CON-33.5.** A stream never moves "last used" of the session (SGN-4.8) and does not keep a
  session alive. It is closed as CON-14.6 says. Open streams count against PRF-6.3.
- **CON-33.6.** **The answer of a stream** has `Content-Type: text/event-stream`, `Cache-Control:
  no-store`, no `Content-Encoding` (it is never compressed, CON-29.8), and the headers of
  ADM-8.9 that every answer of the API has. Its bytes are written as they come, and the answer
  ends when the stream closes (SGN-4.3, CON-14.12).

## CON-34 Downloads and files

- **CON-34.1.** A file is fetched in one of two ways: by `fetch` with the header of CON-29.1,
  when the browser application must check it before handing it over (an export within the
  bound of PRF-3.12: the file reaches the person only after its verdict, EXP-6.4); or through
  a one-use download address, when the browser's own download must receive it.
- **CON-34.2.** A one-use download address is `/downloads/` and 256 random bits in base64url.
  `POST /downloads` creates it for one file route and body, bound to the session (or link)
  that asked; the server keeps only its SHA-256. It is valid for 60 seconds and for one
  request; a second use, an expired or unknown one, or one of an ended session answers
  `CYX_HTTP_DOWNLOAD_NOT_FOUND`, the same in every case. It takes no cookie.
- **CON-34.3.** A download answers `Content-Disposition: attachment` with the name of EXP-6.5
  in `filename*` (RFC 6266), its fixed `Content-Type`, `X-Content-Type-Options: nosniff` and
  `Cache-Control: no-store`.
- **CON-34.4.** A file is sent with chunked transfer (HTTP/1.1) or a data stream (HTTP/2). An
  export that fails while it is sent is ended by resetting the stream, never by a clean end:
  no client takes a cut file for a whole one. The receipt is the last member of an archive
  (CON-11.4), so a cut archive has none.
- **CON-34.5.** An image of a dashboard is served only by the route of a version that names
  it, to someone who may view that version, with its fixed type, `nosniff` and
  `Content-Security-Policy: default-src 'none'` (CON-3.3).
- **CON-34.6.** Map resources (tiles, glyphs, icons, boundaries) are named by the checksum of
  their file and cached as CON-29.7 says; they are not business data.

## CON-35 The model through Ceyx

- **CON-35.1.** The browser and a program reach the model only through Ceyx, with the
  person's own token toward Accipiter (SGN-5, SGN-8.4). Ceyx adds no meaning (PRI-5): each
  answer is Accipiter's document for that person, unchanged, inside the envelope the route
  names. The routes, all under `/model`:

| Method and path | Body | Answer | From Accipiter |
|---|---|---|---|
| `GET /model/catalog` | — | `accipiter.catalog`, with its `catalog_version` as `ETag` (CON-29.6) | The catalog (Accipiter API-7.1) |
| `POST /model/combinable` | `metrics`: 1 to 20 references | The reachable datasets and their visible fields | "What can be combined" (Accipiter DIS-3.2) |
| `POST /model/values` | `field`, `search` (optional) | A `ceyx.panel_result` with `part` `members` and its receipt (CON-9.14); at most 1 000 values | "Values of a field" (Accipiter DIS-5) |
| `GET /model/freshness` | — | Per dataset the person sees: `data_as_of`, its target, whether it meets it, health | Freshness (Accipiter DIS-6.1) |
| `GET /model/news` | — | Items added, removed and changed since the previous active model | News of the model (Accipiter DIS-8.2) |
| `POST /model/estimate` | A `ceyx.panel` of a draft | The cost class of its queries, as the author's (CON-6) | "Check and estimate" (Accipiter JOB-7) |

- **CON-35.2.** The catalog is kept by the server as PRF-3.7 says and asked of Accipiter with
  `If-None-Match`; opening a dashboard makes at most one catalog request, and none when held.
- **CON-35.3.** What the catalog does not give is not invented: a metric has no label (its
  name is its reference, or the label a receipt's column carries), no item has a format or
  decimals, and `unit`, synonyms, owner and certification are present only when the model
  gives `business` (Menura 1.5.0). News compares only the previous active model with the
  current one, and shows a rename as such only where items have a stable `id`.
- **CON-35.4.** Values and estimates are queries: they pass the queue of CON-9.13, count in
  the person's limits, and values are shown only after their receipt is verified (PRI-4).
  `/model/values` outside a dashboard opens or joins an opening of its own kind, on the
  current publication, which ends as CON-9.10 says.

## CON-45 The routes of sign-in and sign-out

- **CON-45.1.** **The place asked for.** `GET /signin` reads the place of SGN-3.3 from the
  query parameter `place`, percent-decoded once (RFC 3986). Absent, present more than once, or
  not decodable: the place is `/`. Any other is ignored but `issuer` (REL-5.4).
- **CON-45.2.** **An arrival from another site** (SGN-3.18) is a `GET /signin` with
  `Sec-Fetch-Mode: navigate`, `Sec-Fetch-Site` `cross-site` or `same-site`, and no session
  cookie. It answers the page of CON-45.3 navigating to the same path and query, and starts and
  stores nothing; the navigation from that page is `same-origin`, so the page is answered once.
  Without `Sec-Fetch-Site`, or with `same-origin` or `none`, the sign-in starts. No other route
  answers this page.
- **CON-45.3.** **The page.** Every page of SGN-3.18 and CON-43.4 answers 200,
  `text/html; charset=utf-8`, the policy of the application (ADM-8.9) and
  `Cache-Control: no-store`, with the body
  `<!doctype html><meta http-equiv="refresh" content="0;url=…">`, the address written as an
  HTML attribute value: no script and no text a person reads.
- **CON-45.4.** **The attempt is used once.** Every answer of `GET /signin/return`, success or
  failure, clears `__Host-ceyx-signin` (`Max-Age=0`).
- **CON-45.5.** **The log of a refusal** (SGN-3.5) is one line of ADM-6.9 at level
  `information` (or `warning`: SGN-12.3), with `event` `sign_in_refused.` followed by the name of the refusal (of the
  attempt, or of the failed check of the ID token, in the form of `event`), `code` and
  `request_id`; never a value of the provider's answer, a token or a cookie (SGN-1.3).
- **CON-45.6.** **`POST /signout`** ends the session of its cookie when that session is valid
  (SGN-7.1), and clears the cookie in every case. It answers 200 with `ceyx.sign_out`
  (CON-45.9). When the provider's discovery document has `end_session_endpoint` (read with the
  members of SGN-2.2 and checked as they are, `https`), its `address` is that endpoint with
  `client_id`, `post_logout_redirect_uri` (the public address of Ceyx followed by `/`) and, with a
  valid session and a provider that accepts it, `logout_hint`. Without that member, or when
  discovery fails, there is no `address`: the session has ended all the same. The browser goes
  there itself (NAV-1.9), since a page cannot follow a redirection to another origin.
- **CON-45.7.** **`POST /backchannel-logout`** reads one form parameter, `logout_token`
  (`application/x-www-form-urlencoded`, at most the 16 KiB of SGN-3.9 with its name). The
  token's `typ` is not read; its `events` holds the member
  `http://schemas.openid.net/event/backchannel-logout`, a JSON object. It answers 200 with no
  body when the token is accepted, when its `jti` was already seen, and when no session
  matches. A refused token or body answers 400 with `CYX_SIGN_TOKEN_INVALID` and
  `Cache-Control: no-store`: the one answer of that code that is not 401, as OpenID Connect
  Back-Channel Logout 1.0 (2.8) requires.
- **CON-45.8.** **A `jti` already seen** (SGN-7.2) is kept in the memory of the server that
  received it, under the pair (`iss`, `jti`), for 10 minutes. A replay received by another
  server ends sessions that have already ended, so it changes nothing.

- **CON-45.9.** **`ceyx.sign_out`** has `contract`, `contract_version` and, optionally,
  `address`: the provider's sign-out address of CON-45.6, `https`, at most 2 048 characters. It
  never holds a token (SGN-7.1).
## Errors

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_HTTP_ROUTE_NOT_FOUND` | A path or a method that is not in CON-27 or CON-28, a file of `/assets`, `/brand`, `/contracts` or `/tokens` that does not exist, or a `{session}` of CON-44.3 that is not one of the person's own live sessions | `not_found` | Not found. | CON-26.5 |
| `CYX_HTTP_HEADER_MISSING` | A request to `/api` without a valid `Ceyx-Request`, or a panel call without a valid `Ceyx-Call` (CON-32.1) | `not_allowed` | This request lacks a required header. | CON-29.1 |
| `CYX_HTTP_ORIGIN` | A request with a cookie that comes from another origin | `not_allowed` | This request came from another site. | CON-29.3 |
| `CYX_HTTP_PARAMETER_INVALID` | A parameter of a list or a search address that is unknown, repeated or outside its form | `invalid_document` | A parameter of this request is not valid. | CON-31.5 |
| `CYX_HTTP_VERSION_UNSUPPORTED` | `Ceyx-Contract-Version` names a major the server does not support | `invalid_document` | This contract version is not supported. | CON-29.4 |
| `CYX_HTTP_BODY_TOO_LARGE` | A request body over the limit | `limit` | The request is too large. | CON-26.3 |
| `CYX_HTTP_BODY_INVALID` | A body that is not JSON in UTF-8 and NFC, or not the type the route takes | `invalid_document` | The request body cannot be read. | CON-26.3 |
| `CYX_HTTP_CURSOR_INVALID` | A cursor that fails its check, is too old, or is used with other parameters | `invalid_document` | This list position is no longer valid. Start the list again. | CON-31.1, CON-31.2 |
| `CYX_HTTP_NOT_ACCEPTABLE` | A JSON answer was asked for a result that must travel as frames | `invalid_document` | This result is too large for a single JSON answer. | CON-28.5 |
| `CYX_HTTP_DOWNLOAD_NOT_FOUND` | A one-use address that is unknown, used, expired or of an ended session | `not_found` | This download is not available. | CON-34.2 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | The routes the server registers | Equal to the tables of CON-27 and CON-28; each exempt route has its check | CON-26.5, CON-29.2 |
| 2 | A `POST` to `/api/v1/entries` from another site with the person's cookie | Refused: no cookie is sent (`SameSite=Strict`), and with one forced, `CYX_HTTP_HEADER_MISSING` | CON-29.1 |
| 3 | Any `/api` route without `Ceyx-Request`; with the value `other` | `CYX_HTTP_HEADER_MISSING` | CON-29.1 |
| 4 | A reconnecting event stream and a retry | Sent with `auto`; "last used" does not move | CON-29.1, CON-33.5 |
| 5 | An unknown path, and a known path with a wrong method | Same status and body form, `CYX_HTTP_ROUTE_NOT_FOUND` | CON-26.5, CON-30.5 |
| 6 | Server logs after a session with filters, a search and a public link | No filter value, search text or link secret in any path or query string | CON-26.4, CON-29.10 |
| 7 | `Ceyx-Contract-Version: 99` | `CYX_HTTP_VERSION_UNSUPPORTED` with the supported majors | CON-29.4 |
| 8 | Capabilities asked again with its `ETag` | 304, no body | CON-29.6 |
| 9 | Headers of a panel call, an asset, the entry document | `no-store`; `immutable` for a year; `no-cache` | CON-29.7 |
| 10 | Each error class through each door | The status of ERR-2; body `application/problem+json` with `type`, and `Retry-After` where due | CON-30.1 |
| 11 | A panel call where 3 of 10 asks fail | 200; 10 answers, 3 with `error`; `end` says 10 | CON-30.4, CON-32.2 |
| 12 | A list paged while an item is created and another deleted | No item repeated, none hidden | CON-31.3 |
| 13 | A cursor altered by one character; one used with another `order`, in another list, or by another person | `CYX_HTTP_CURSOR_INVALID` | CON-31.2, CON-31.1 |
| 14 | A cursor made by server 1, used on server 2 | Accepted | CON-31.2 |
| 15 | A call with a fast JSON ask and a slow Arrow ask | The `result` frame arrives first, though asked second | CON-32.1 |
| 16 | The connection drops after `head` and two `rows` frames of one ask, with another ask complete | The complete one is shown; the cut one is not drawn and is asked again once | CON-32.4 |
| 17 | A call with no answer for 16 seconds | A `beat` frame | CON-32.2 |
| 18 | Six Arrow asks in one opening | At most 4 `rows` sequences open at once | CON-32.3 |
| 19 | An event stream idle for 60 seconds | Comment lines every 20 seconds; the stream stays open | CON-33.3 |
| 20 | A server stops with 1 000 streams | They reconnect spread over 10 seconds, each with `Last-Event-ID` | CON-33.4 |
| 21 | A one-use address used twice; used after 61 seconds | First use delivers; the others `CYX_HTTP_DOWNLOAD_NOT_FOUND` | CON-34.2 |
| 22 | An export fails while it is sent | The stream is reset; the browser reports a failed download; no receipt in the part received | CON-34.4 |
| 23 | A program with `ceyx:read` calls `POST /program/v1/entries` | `CYX_SIGN_SCOPE` | CON-28.2 |
| 24 | A program calls a link route and `publish` | `CYX_LIB_PROGRAM_NOT_ALLOWED` | CON-28.3 |
| 25 | A program asks one small panel with `Accept: application/json`; a large one | A JSON `ceyx.panel_result`; `CYX_HTTP_NOT_ACCEPTABLE` | CON-28.5 |
| 26 | The catalog through `/model/catalog` for two people with different permissions | Each receives their own, unchanged from Accipiter; the second request with `ETag` answers 304 | CON-35.1, CON-35.2 |
| 27 | Sample values of a field in the model explorer | Shown only after the receipt verifies; at most 1 000; counted in the queue | CON-35.4 |
| 28 | A public page | Its requests carry `Ceyx-Link`; the secret is in no log | CON-29.10 |
| 29 | `GET /contracts/{version}/schemas/ceyx.error.schema.json` with the version of the server; with another version; a path that names no file; `/assets/` and `/brand/` with a name that is no file | The schema as `application/json` with `no-cache`; `CYX_HTTP_ROUTE_NOT_FOUND` for each of the others, with `no-store` | CON-27.4, CON-29.7, CON-43.3 |
| 30 | A client that opens a TCP connection and sends nothing for 11 seconds; 4 097 connections held open; a failure of `accept` (descriptors exhausted) | Closed with no answer; the last one waits in the queue until one closes; the server pauses 100 ms, keeps serving, and does not spin | CON-29.13 |
| 31 | `GET /signin?place=%2Fd%2Fsales`; with `place` twice; with `place=%ZZ` | The place kept is `/d/sales`; `/`; `/` | CON-45.1 |
| 32 | `GET /signin` with `Sec-Fetch-Mode: navigate` and `Sec-Fetch-Site: cross-site`, no session cookie; the same with `same-origin` | The page navigating to the same address, no attempt stored; the sign-in starts | CON-45.2 |
| 33 | Any page of SGN-3.18 | 200, `text/html; charset=utf-8`, the application's policy, `no-store`, one `meta` refresh and nothing else | CON-45.3 |
| 34 | `GET /signin/return`, once successful and once with an unknown `state` | Both clear `__Host-ceyx-signin` with `Max-Age=0` | CON-45.4 |
| 35 | A return refused for an unknown `state` | One `information` line, `event` `sign_in_refused.` and the name of the refusal, `code` `CYX_SIGN_FAILED` and `request_id`; no value of the answer, a token or a cookie | CON-45.5 |
| 36 | `POST /signout` with a valid session; with an ended one; with a provider without `end_session_endpoint` | 200 with an `address` that has `logout_hint`; 200 with an `address` without it, the cookie cleared; 200 with no `address`, the session ended | CON-45.6, CON-45.9 |
| 37 | `POST /backchannel-logout` with a valid token; the same `jti` again; a token with a wrong `aud`; a body without `logout_token` | 200; 200 and nothing ended; 400 `CYX_SIGN_TOKEN_INVALID`; 400 `CYX_SIGN_TOKEN_INVALID` | CON-45.7 |
| 38 | A logout token replayed to the same server within 10 minutes | 200 and nothing done; after 10 minutes it is read again | CON-45.8 |
| 39 | `GET /entries?order=size`; `?limit=0`; `?trash=yes`; `?folder=a&folder=b`; `?colour=red`; a well-formed `folder` of someone else | `CYX_HTTP_PARAMETER_INVALID` at `/order`, `/limit`, `/trash`, `/folder`, `/colour`; `CYX_LIB_NOT_FOUND` | CON-31.5 |
| 40 | A cursor of the order `name` made in Spanish, used in English; a cursor checked after the first key of `keys.sessions` moved to second place; a page that ends on a name of 200 characters of 4 bytes | `CYX_HTTP_CURSOR_INVALID`; accepted; 200, and its `after` gives the next page | CON-31.1, CON-31.2 |
| 41 | Three asks, one cancelled before its answer; then an `end` that says 3 with two answered; four open streams, one cancelled, and a fifth opened | `end` says 2 and the call ends well; the second is a call that broke, and its two answers stay; the third goes on | CON-32.2, CON-32.4 |

## Verification

- Accipiter's specification, read 2026-12-09: `GET /v1/catalog` returns an `ETag` with the
  `catalog_version` and answers 304 to an equal `If-None-Match` (Accipiter API-7.1); "values
  of a field" returns at most 1 000 values with no cursor (DIS-5.3); "what can be combined"
  returns reachable datasets and visible fields (DIS-3.2); news of the model compares the
  previous active model with the current one (DIS-8.2); freshness is per dataset (DIS-6.1).

## To verify

- That `fetch` streaming of a response body reads `text/event-stream` and the frames of
  CON-32 without buffering in the three browsers of CIN-5, through the proxies named in the
  installation guide (ADM-9). To close before 0.2.0.

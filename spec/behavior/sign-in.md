# 12. Sign-in

How a person gets in, how Ceyx keeps their session and their tokens, where roles come from, how
a program identifies itself, and the identity of the public. It builds on section 2, 6.5, 8.2
(the server stands between the browser and Accipiter) and Accipiter's identity rules
(Accipiter IDN).

## SGN-1 Principles

- **SGN-1.1.** Ceyx has no accounts and no passwords of people. People sign in at the
  company's identity provider with OpenID Connect; Ceyx is a confidential client of it.
- **SGN-1.2.** Closed by default. On any doubt or failure while signing in, validating or
  renewing, the person is not in. No internal failure ends in an open session.
- **SGN-1.3.** No token ever reaches the browser, an address, a log, a trace, an error or
  the activity log (8.2, PRI-15). The browser holds only the cookies ADM-8.5 lists, and each
  carries random bits and nothing else. The ID token is not kept after it is validated.
- **SGN-1.4.** Ceyx trusts only the issuers of its configuration, compared by exact text.
- **SGN-1.5.** There is no development shortcut that skips sign-in. In development Ceyx runs
  against the same reference providers, in containers.
- **SGN-1.6.** "Now" for every rule here comes from the clock port; random values from the
  randomness port.

## SGN-2 What the administrator configures

- **SGN-2.1.** Ceyx does not start (`CYX_ADM_CONFIG_INVALID`, ADM-2) with a configuration
  that names an issuer without HTTPS, a symmetric or absent signature algorithm, a secret
  written in the file, or a role given to no group.
- **SGN-2.2.** The provider's addresses and keys come from its discovery document. Requests
  to it take at most the time PRF-4 gives and 1 MiB and follow no redirect (an answer 3xx is a
  failure), and its keys are kept and refreshed as Accipiter does (Accipiter IDN-4): at least
  every 24 hours, at most once every 30 seconds for an unknown key. The discovery document is
  read at start and again with each refresh of the keys. It must hold `issuer`, equal to the
  configured issuer by exact text (SGN-1.4), and `authorization_endpoint`, `token_endpoint` and
  `jwks_uri`, each an HTTPS address; `pushed_authorization_request_endpoint`, when present, is
  an HTTPS address; `code_challenge_methods_supported`, when present, holds `S256`. A document
  that fails any of these is a failure of the provider.

| Rule | Item | Detail |
|---|---|---|
| SGN-2.3 | Issuer of people | Address (HTTPS), client identifier, how Ceyx proves itself (`private_key_jwt`, or a client secret read from a file or the environment, never written in the configuration, sent as `client_secret_basic` at the token and pushed authorization request endpoints), accepted signature algorithms [Default: `RS256`, `PS256`, `ES256`, `EdDSA`], whether the provider accepts `logout_hint` [Default: no] |
| SGN-2.4 | Groups | The claim that carries the person's groups (a name or a path) [Default: `groups`] and whether it is read from the ID token or from the user information endpoint [Default: ID token] |
| SGN-2.5 | Roles | Which group gives which role (2.1), which groups dashboards can be shared with, and which groups are wall displays (SGN-4.9) [Default: none] |
| SGN-2.6 | Accipiter | Its resource identifier, so that Ceyx asks for an access token whose audience contains it, and the scopes: always `accipiter:discover` and `accipiter:query`; `accipiter:background` when long exports and background work are used (Accipiter JOB-4.1). Ceyx never asks for `accipiter:export`: its server builds every file (EXP-6.3). The `max_scopes` of the issuer in Accipiter must hold them (Accipiter IDN-6.3) |
| SGN-2.7 | Public identity | Only when public links are used: its own issuer and machine client (6.5) |
| SGN-2.8 | Programs | Only when the program door is on: the resource identifier of this Ceyx |
| SGN-2.9 | Hosted modules | Which group has which permission of each installed module (ROL-2.4, CON-20) |
| SGN-2.10 | Session | Idle time 2 hours [Default]; longest life 12 hours [Default]; warning before an idle end 2 minutes [Default; never under 20 seconds] and before the longest life 5 minutes [Default]. For wall displays: SGN-4.9 |
| SGN-2.11 | Keys | The key that protects stored sessions and the key that signs (SGN-11), each read from a file or the environment, each replaceable without stopping |

- **SGN-2.12.** **The client assertion** (`private_key_jwt`, with `identity.client_key`,
  CFG-3.25). Each request to the token endpoint carries a new one, never reused: a JWT whose
  header has `alg` by the key (RSA `RS256`, P-256 `ES256`, Ed25519 `EdDSA`), `typ` `JWT` and
  `kid`, the JWK thumbprint of the public key (RFC 7638); and whose claims are `iss` and `sub`
  the client identifier, `aud` the token endpoint of the discovery document, `jti` 128 random
  bits as 32 lowercase hexadecimal digits, `iat` now and `exp` 60 seconds later, both from the
  clock port. When the discovery document lists `token_endpoint_auth_methods_supported`
  without `private_key_jwt`, or `token_endpoint_auth_signing_alg_values_supported` without the
  algorithm of the key, the step `identity.discovery` of `ceyx check` fails and Ceyx does not
  start: `CYX_ADM_CONFIG_INVALID` at `/identity/client_key`, accepting the algorithms the
  provider lists that a key of CFG-3.25 gives.

## SGN-3 Signing in

- **SGN-3.1.** Authorization code with PKCE (`S256`), always (8.2). No other grant is used
  for people.
- **SGN-3.2.** Each attempt carries its own `state`, `nonce` and PKCE verifier, random, kept
  by the server for 10 minutes [Default] and usable once. The attempt is bound to the browser
  that started it by a cookie with the prefix `__Host-`, `Secure`, `HttpOnly`,
  `SameSite=Lax`, path `/`, a life of 10 minutes and 256 random bits; the server keeps its
  SHA-256 with the attempt. A stored attempt is named and sealed as a session is (SGN-4.2):
  its sequence is named by the SHA-256 of its `state` (STO-2.3, STO-7.6).
- **SGN-3.3.** The return address is one fixed address of the configuration. The place the
  person was going to is kept by the server with the attempt, as a path inside Ceyx; it is
  never read from the provider's answer, so sign-in cannot be used to send someone elsewhere.
  The place is kept when it is a path of 1 to 2 048 bytes of printable ASCII that starts with
  `/` and whose second byte is neither `/` nor `\`; any other place is kept as `/`.
- **SGN-3.4.** When the provider offers pushed authorization requests (RFC 9126), Ceyx uses
  them. When the answer carries `iss` (RFC 9207), it must equal the configured issuer. When
  the discovery document declares `authorization_response_iss_parameter_supported: true`, an
  answer without `iss` is refused (`CYX_SIGN_FAILED`, RFC 9207 section 2.4).
- **SGN-3.5.** The answer is refused (`CYX_SIGN_FAILED`) when `state` is unknown, used or
  expired, when the attempt's cookie is absent or different, when the answer carries an
  error, or when the code cannot be exchanged. The person sees the screen "Could not sign
  in" of SGN-10.1; the reason goes to the log. At the return, every failure of the exchange of
  the code, the provider unreachable included, is `CYX_SIGN_FAILED`. At the start, any failure
  of discovery or of the pushed authorization request (no answer, an error answer, an answer
  that is not one) is `CYX_SIGN_PROVIDER_UNAVAILABLE` with `retry_after_seconds` 30, and no
  attempt is stored.
- **SGN-3.6.** The ID token is validated before anything else is done with it, by the nine
  checks SGN-3.9 to SGN-3.17, in that order. The first that fails ends the attempt
  (`CYX_SIGN_FAILED`); the log names the check, never the token. The payload is one JSON
  object with no name repeated; a member that no check and no rule reads may hold any JSON
  value (`null`, a fraction, an object), and is ignored.
- **SGN-3.7.** The person is the pair (issuer, `sub`) (CON-19). Name and e-mail are copied
  for display only: the claims `name` and `email` of the ID token, each only when it is a
  text within the limits of CON-19.5 and in NFC; otherwise it is left out, never a reason to
  refuse the sign-in. The record holds what the last sign-in brought: a claim left out
  removes the member. `last_sign_in` is the UTC day of the clock at the sign-in.
- **SGN-3.8.** Roles (SGN-6) are worked out before the session exists. Someone in no
  configured group gets no session (`CYX_SIGN_NO_ROLE`) and sees the "No role" screen of
  SGN-10.1, with nothing about what exists.

| Rule | Check of the ID token |
|---|---|
| SGN-3.9 | It is at most 16 KiB and a signed JWT in compact form |
| SGN-3.10 | Its algorithm is one the configuration accepts (SGN-2.3); never `none`, never symmetric |
| SGN-3.11 | Its signature is valid with the key of the issuer found by `kid`; a key the token carries (`jwk`, `jku`, `x5u`, `x5c`) is never used. No key is found when the header has no `kid`, when two signing keys of the set share it, when the key's `use` is not `sig` or its `alg` names another algorithm, or when its type does not fit `alg`; a header with `crit` is refused. A key of the set Ceyx cannot use (another type or curve, a key for encryption) is left out, and the others stay usable |
| SGN-3.12 | `iss` equals the configured issuer, by exact text |
| SGN-3.13 | `aud` contains the client identifier of Ceyx |
| SGN-3.14 | `azp`, when present, equals the client identifier |
| SGN-3.15 | `exp` is present and not passed; `iat` and `nbf`, when present, are not in the future; each with 60 seconds of tolerance: refused when now is at or after `exp` plus 60 seconds, and when `iat` or `nbf` is more than 60 seconds after now. Each is a JSON number, with or without a fraction, compared exactly |
| SGN-3.16 | `nonce` equals the attempt's |
| SGN-3.17 | `sub` is present, of 1 to 200 characters |

- **SGN-3.18.** The return address answers with a page of Ceyx itself, never a redirect
  status: the page navigates to the kept path, so the first request that carries the session
  cookie comes from Ceyx's own site. A top-level navigation that arrives from another site
  without the session cookie gets the same page once, before any sign-in is started. The
  session cookie is never `SameSite=Lax`.
- **SGN-3.19.** Starting a sign-in is limited to 20 per minute per client address (the
  address as ADM-8.3 gives it) [Default] and to 10 000 pending attempts per installation
  [Default]. Over either the answer is `CYX_SIGN_TOO_MANY_ATTEMPTS` with
  `retry_after_seconds`, and no attempt is stored. The minute is a sliding window of 60
  seconds; its wait is the whole seconds, rounded up, until the oldest start in the window is
  60 seconds old. The wait of the pending limit is the whole seconds, rounded up, until the
  first pending attempt expires. Both waits are at least 1. Each server counts the starts it
  serves and the attempts it stored that are neither used nor expired, against its share of
  each limit (ADM-5.3), as SGN-5.7 does. Both are asked before the provider is read; a start that fails there counts.
- **SGN-3.20.** **The record is written after the roles** (SGN-3.8): someone who gets no
  role leaves no record. Its sequence is the one STO-2.3 names. No step is written when the
  record would be equal to the one kept. When the record changed meanwhile
  (`CYX_PERSON_STATE_CHANGED`) it is read again and the change made on it, at most 3 times;
  after that, and on any failure of storage, there is no session and that failure is
  answered unchanged (SGN-1.2).
- **SGN-3.21.** **Groups from the user information endpoint at sign-in** (SGN-2.4,
  `identity.groups_from` `userinfo`). The discovery document must then hold
  `userinfo_endpoint`, an HTTPS address, under the rules of SGN-2.2. After the ID token is
  validated Ceyx asks it once: `GET` with `Authorization: Bearer` and the access token, no
  redirect followed, within the limits of SGN-2.2. A failure of the call, an answer that is
  not one JSON object, and a `sub` that differs from the ID token's are each
  `CYX_SIGN_FAILED`, with no session (SGN-1.2).

## SGN-4 The session

- **SGN-4.1.** A session has an identifier of 256 random bits, new at every sign-in, carried
  by the cookie of 8.2 and by nothing else. It is never accepted from an address, a header
  or a body.
- **SGN-4.2.** The server keeps, per session: the person, the role, the groups used, the
  kind (`person` or `screen`, SGN-4.9), the device kind, the tokens, when it started, when
  it was last used, and the provider's own session identifier (`sid`) when given. Its
  sequence is named by the SHA-256 of the session identifier (STO-2.3), never by the
  identifier. Each step is sealed with AES-256-GCM (`aws-lc-rs`) under a key of SGN-4.12, with
  a random 96-bit nonce and, as associated data, the sequence name, the step number and the key
  identifier, in the bytes of STO-7.6. Reading or copying storage is not enough to use a
  session; a step that does not open ends it.
- **SGN-4.3.** A session ends when it is idle longer than the idle time, when it reaches its
  longest life, when the person signs out, when the provider says so (SGN-7), when renewal
  fails (SGN-5.5), when the person's groups give no role any more, when its stored step does
  not open, or when an administrator ends it (ADM-3.7). An ended session is refused by every server
  within 5 seconds (the constant of STO-5.3; a server that cannot follow the feed refuses
  everything, STO-5.10). Within the same 5 seconds every event stream of it is closed; its
  result streams and a running export end as CON-14.6 and EXP-6.4 say.
- **SGN-4.4.** Before a session ends by time the person is warned as SGN-4.7 says and may
  continue. The page and unsaved work stay (10.8).
- **SGN-4.5.** Every request that changes something or reads data passes the checks of 8.2
  against requests from other sites; the routes exempt from them are the closed list of CON-29.2.
  A request without a valid session receives `not_signed_in` and nothing else: the code is
  `CYX_SIGN_SESSION_ENDED` for a session that ended (SGN-4.3), else `CYX_SIGN_REQUIRED`.
- **SGN-4.6.** A person may have several sessions (several devices). They see them (device
  kind, started, last used) and may end any of them.
- **SGN-4.7.** The warning. `session_ending` (CON-14) is sent the time of SGN-2.10 before an
  idle end and before the longest life. It is shown as an alert dialog that takes focus,
  with the time left as text (NAV-1.6) and one action, "Continue". Before an idle end, it sends
  `GET /api/v1/capabilities` as an act (SGN-4.8) and closes. Before the longest life, it goes in
  the same tab to `/signin?place=` with the path and query (SGN-3), after saving the unsaved edits as
  SGN-4.13 says: no popup window and no frame; with a live session at the provider the person
  types nothing. A warning not answered changes nothing: the session ends at its time
  (SGN-10.1).
- **SGN-4.8.** "Use", for the idle time. Only a request caused by an act of the person moves
  "last used". The browser application marks such requests in the header `Ceyx-Request` (CON-29.1);
  timers, reconnection, retries and automatic updates never set the mark, nor does screen mode
  (SGN-4.14).
- **SGN-4.9.** Session kind `screen`, for a wall display. A person whose groups include one
  the configuration names as wall display (SGN-2.5) gets sessions of kind `screen`: the role
  is Reader whatever their other groups, export is not offered, there is no idle end, and the
  longest life is 30 days [Default] (CFG-3.14). Every other rule of this chapter
  applies: renewal, groups, sign-out and ending by an administrator.
- **SGN-4.10.** A request on a session the server already holds is validated from memory
  and makes no storage request; the first sight of a session costs at most 3. A held session
  is read again from storage at most every 5 minutes, and at once on a feed step about it.
  Session creation and end travel in the feed (STO-5), and the index holds, per session, the
  person, the `sid`, the kind and when it started, under the sequence name of SGN-4.2: this is
  how SGN-4.6, SGN-7.2 and the administrator find the sessions of a person or of a `sid`.
- **SGN-4.11.** When a session ends, the browser application drops every result it holds in
  memory at once; only unsaved edits are kept, as 10.8 says. When the next sign-in in that
  tab is by another person (another issuer or `sub`), the page is discarded and loaded again
  before anything is shown or sent, and the kept edits are discarded.
- **SGN-4.12.** The key that protects stored sessions (SGN-2.11, CFG-3.24) is replaced without
  stopping: each key has an identifier, the first key of the configuration seals every new
  step, and every key still configured opens the steps sealed with it while their sessions
  live. A step sealed with a key no longer configured does not open, and its session ends.
  - **The form of a key.** Each item of `keys.sessions` is a secret (CFG-1.4) whose value is
    exactly 64 lowercase hexadecimal digits (`0`–`9`, `a`–`f`): the 32 bytes of the key, the
    first byte first. Any other value is a finding `CYX_ADM_CONFIG_INVALID` at the item
    (`/keys/sessions/0` for the first), with `accepted` empty and never the value (CFG-1.2).
  - **The identifier of a key.** It is never configured: it is the first 8 bytes of the
    SHA-256 of the 18 ASCII bytes `ceyx.keys.sessions` followed by the 32 bytes of the key.
    Two items with the same identifier (the same key written twice) are a finding
    `CYX_ADM_CONFIG_INVALID` at the later item, with `accepted` empty.
- **SGN-4.13.** Before the longest life, "Continue" (SGN-4.7) first saves the unsaved edits
  (10.8); after signing in again they are still there.
- **SGN-4.14.** Screen mode (NAV-3.22) never sets the mark of SGN-4.8.
- **SGN-4.15.** **Device kind.** At sign-in the server reads the device kind of the new
  session once, from the request header `User-Agent`, and keeps only the kind, never the
  header. The first test that holds, in this order, gives it: `tablet` when the header
  contains `iPad`, or contains `Android` without `Mobile`; `phone` when it contains `Mobile`
  or `iPhone`; `computer` when it contains `Windows NT`, `Macintosh`, `X11` or `CrOS`;
  otherwise `unknown`, also the kind without the header, with more than one or with one longer
  than 1 024 bytes. The tests compare bytes, with case. The kind is only shown to the person
  (SGN-4.6); nothing is allowed or refused by it.
## SGN-5 Tokens for Accipiter

- **SGN-5.1.** Ceyx asks for an access token whose audience contains Accipiter's resource
  identifier, with the scopes of SGN-2.6 and no more: the `scope` of the authorization request is
  `openid accipiter:discover accipiter:query`, in that order, with `accipiter:background` added by
  the version that uses it; never `profile` or `email` (SGN-3.7 copies the name and e-mail when the
  provider gives them). The same request sends `resource` (RFC 8707), the value of
  `accipiter.resource`, when that is an absolute URI without a fragment; a token request never
  does. A provider that does not know it ignores it (RFC 6749, 3.1). What a missing
  `accipiter:background` takes away is CON-12.6.
- **SGN-5.2.** At sign-in and after every renewal Ceyx checks, without trusting it for
  anything else, that the access token is one Accipiter will take, in two steps. First by
  itself: `aud` contains Accipiter's resource identifier (a final `/` in one of them only is no difference), `exp` is not passed, and `exp`
  minus `iat` is at most one hour (Accipiter IDN-3.9). A token that fails is never sent.
  Then once, by asking Accipiter for its capabilities with it: any answer that is not
  `invalid_token` means accepted, the 501 `ACC_NOT_YET_AVAILABLE` of an Accipiter before
  0.8.0 included (Accipiter API-2.11). When either step fails the person has a session but
  no data (`CYX_SIGN_ACCIPITER_AUDIENCE`, the text of SGN-10.1); that token is never sent to
  Accipiter again, and the administrator finds the reason in the log.
- **SGN-5.3.** Ceyx renews the access token 60 seconds before it expires (never by time without
  `expires_in`) and never sends one it knows has expired (8.2), which keeps Accipiter's brake
  on invalid tokens (Accipiter IDN-11.7) away, with SGN-5.2 and SGN-5.7.
- **SGN-5.4.** One renewal at a time. With several servers, only one renews a session: it claims
  the renewal of that token generation with an object holding the instant of the claim
  (STO-7.2); the others wait for its result. A refresh token is never used twice (an answer
  without a new one keeps it, RFC 6749 section 6), so a provider that detects reuse never ends
  the session by Ceyx's doing, except when a claim has no result after 30 seconds: another
  server claims it again, and if the provider refuses the token the session ends (SGN-5.5).
- **SGN-5.5.** If the provider refuses the renewal (any answer but a token answer or a 5xx), the
  session ends (SGN-4.3). If it cannot be reached (no answer, or a 5xx), the session goes on
  while its access token is valid, and renewal is tried again after 1 second, then doubling up
  to 60 seconds, each pause with the jitter of PRF-5.
- **SGN-5.6.** Accipiter's session tickets are kept with the session of the person and
  follow the same rules as tokens.
- **SGN-5.7.** Staying under the brake. Each server counts the `invalid_token` answers
  Accipiter gives it. After 10 in 60 seconds [Default] for the whole installation (each server
  takes its share, ADM-5.3) no token that Accipiter has not yet accepted is sent: sign-in and
  renewal wait, and a new sign-in answers `CYX_SIGN_TOO_MANY_FAILURES` with
  `retry_after_seconds`. Sessions with an accepted token go on. When Accipiter answers
  `ACC_IDN_TOO_MANY_FAILURES`, Ceyx sends it nothing until the `Retry-After` it gives has
  passed: every data request answers `CYX_SIGN_ACCIPITER_BRAKED`, and no session ends.

## SGN-6 Roles from groups

- **SGN-6.1.** Groups are read at sign-in and again at every renewal. A group is matched by
  exact text against the configuration; nothing is trimmed or changed in case.
- **SGN-6.2.** The highest role among the person's groups applies (2.1). A change takes
  effect at the next renewal: at most the life of the access token.
- **SGN-6.3.** When the claim is missing or is not a list of texts, the person has no groups.
  It is never guessed from another claim.
- **SGN-6.4.** A Ceyx role gives no data (2.1): what a person sees is decided by Accipiter
  with the same token.
- **SGN-6.5.** The same person. An ID token received at renewal passes SGN-3.9 to SGN-3.15
  and SGN-3.17. When its `iss` or `sub`, or the `sub` of a user information answer, differs
  from the session's, the session ends.
- **SGN-6.6.** When groups are read from the ID token (SGN-2.4) and a renewal brings no ID token,
  Ceyx reads the configured claim from the user information endpoint. If that fails too, the
  session ends (SGN-1.2). The groups of an earlier renewal are never kept in their place.

## SGN-7 Signing out

- **SGN-7.1.** Signing out ends the Ceyx session on every server, clears the cookie, and
  sends the person to the provider's sign-out (OpenID Connect RP-Initiated Logout) with
  `client_id`, `post_logout_redirect_uri` and, when the provider accepts it (SGN-2.3),
  `logout_hint` with the `sid`. Never `id_token_hint`: no token goes in an address.
- **SGN-7.2.** Ceyx accepts the provider's back-channel sign-out (OpenID Connect
  Back-Channel Logout). The request needs no cookie and any it carries is ignored. The
  sign-out token passes SGN-3.9 to SGN-3.13 and SGN-3.15, carries the back-channel event in
  `events`, a `jti`, a `sub` or a `sid`, and no `nonce`. Ceyx ends the sessions of that
  `sid`, or of that person when there is no `sid` (SGN-4.10), and applies SGN-8.8. A `jti`
  already seen within 10 minutes is ignored.
- **SGN-7.3.** After sign-out the browser keeps nothing: results lived only in memory (8.1)
  and the page is replaced (`location.replace`), so "Back" does not bring it back.

## SGN-8 Programs

- **SGN-8.1.** A program acts for a person (PRI-24). It brings the person's access token,
  issued by the same provider to the program's own client, in `Authorization: Bearer`. Never
  in an address, a body or a cookie.
- **SGN-8.2.** Ceyx validates it by the checks SGN-8.9 to SGN-8.18, in that order, each as
  Accipiter makes its own (Accipiter IDN-3). The first that fails answers
  `CYX_SIGN_TOKEN_INVALID`, without saying which.
- **SGN-8.3.** Scopes: `ceyx:read` (what a reader may do) and `ceyx:edit` (what an author
  may do on drafts). The person's role still applies: a scope never gives more than the role
  (2.2); an act outside the scope answers `CYX_SIGN_SCOPE`. There is no scope for
  publishing, sharing or links (CON-5.11).
- **SGN-8.4.** For what needs Accipiter (the catalog, "check and estimate", export), the
  same token must also name Accipiter in its audience and carry Accipiter's scopes
  (SGN-2.6); Ceyx passes it only to Accipiter, under SGN-5.2 and SGN-5.7. Without them those
  functions answer `CYX_SIGN_ACCIPITER_AUDIENCE`; Ceyx never uses another identity in the
  person's place.
- **SGN-8.5.** Ceyx publishes the protected resource metadata document (RFC 9728) with its
  resource identifier, its issuers and its scopes, so a program finds how to get a token.
- **SGN-8.6.** A program has no session and no cookie: each request is validated on its own.
  After 20 invalid tokens in 60 seconds from one client address (ADM-8.3) [Default], every
  request with a token from that address is refused for 5 minutes [Default] with
  `CYX_SIGN_TOO_MANY_FAILURES` and `retry_after_seconds`, before any validation. An event
  stream a program opened is closed at the `exp` of the token that opened it.
- **SGN-8.7.** Roles for a program come from the groups claim of the access token when
  present, otherwise from the user information endpoint, asked at most once per token. A
  user information answer whose `sub` differs from the token's refuses the token.
- **SGN-8.8.** When an administrator ends a person's sessions, or a back-channel sign-out
  names the person (SGN-7.2), every program token of that (issuer, `sub`) whose `iat` is
  before that instant is refused (`CYX_SIGN_TOKEN_INVALID`) on every server within 5
  seconds. The mark travels in the feed (STO-5) and is kept for one hour, the longest life
  of a token (SGN-8.16).

| Rule | Check of a program's token | Accipiter's rule |
|---|---|---|
| SGN-8.9 | It is at most 16 KiB | IDN-3.1 |
| SGN-8.10 | It is a signed JWT in compact form, without `crit`; its `typ` is `at+jwt` or `application/at+jwt` (RFC 9068), whatever the case, and it has no `nonce` and no `events` claim | IDN-3.2, IDN-3.11 |
| SGN-8.11 | `iss` equals a configured issuer, by exact text | IDN-3.3 |
| SGN-8.12 | Its algorithm is accepted for that issuer; never `none`, never symmetric | IDN-3.4 |
| SGN-8.13 | Its signature is valid with the key of the issuer found by `kid`; a key the token carries is never used | IDN-3.5, IDN-3.6 |
| SGN-8.14 | `aud` contains the resource identifier of this Ceyx (SGN-2.8) | IDN-3.7 |
| SGN-8.15 | `exp` is present and not passed; `nbf`, when present, is not in the future; 60 seconds of tolerance | IDN-3.8 |
| SGN-8.16 | `iat` is present, not in the future, and `exp` minus `iat` is at most one hour | IDN-3.9 |
| SGN-8.17 | `sub` is present, of 1 to 200 characters | IDN-3.10 |
| SGN-8.18 | No mark of SGN-8.8 refuses it | (none) |

## SGN-9 The public identity

- **SGN-9.1.** The public is not a person (2.6). For a public link the server uses a token of
  a machine client on its own issuer (6.5), obtained with client credentials, kept only in
  the server's memory and renewed 60 seconds before it expires. It passes SGN-5.2 like any
  other token.
- **SGN-9.2.** That token is used only for requests of a valid public link (CON-18) and
  never for a signed-in person, a program or an administrator's act, except the
  administrator's preview "as the public" (2.6).
- **SGN-9.3.** When the public token cannot be obtained or Accipiter does not accept it, a
  link that passed its own checks (CON-18.3) answers `CYX_SIGN_PUBLIC_UNAVAILABLE` with the
  text of SGN-10.1; a link that did not pass them answers as CON-18.3 says, nothing more.
  People's sessions are not affected.
- **SGN-9.4.** For Accipiter the public identity is a single identity (one "user" of
  Accipiter LIM-4.1): every public link and every visitor share its limits of use (CON-18).

## SGN-10 What the person sees

- **SGN-10.1.** The texts of sign-in, in English; every rule and screen uses exactly these,
  through the text catalog (ENG-3.17):

| Moment | Text | What else |
|---|---|---|
| Not signed in | (none) | The Sign-in screen (NAV-13), whose one button goes to the provider; after signing in, back to where they were going (SGN-3.3) |
| Could not sign in | "Could not sign in." | One screen, without the reason (ERR-5.2): the title, "Try signing in again. If it happens again, ask your administrator.", the action "Retry" and the request identifier under "Details" |
| Too many attempts | "Too many attempts. Try again in a moment." | The seconds to wait |
| No role | "You do not have access to Ceyx. Ask your administrator." | Nothing about what exists |
| Signed in, Accipiter refuses the token | "You are signed in, but the data cannot be read with your account. Ask your administrator." | The frame and the library work; panels show no data |
| Accipiter's brake | "Data is not available for now. Try again later." | In every panel; no session ends |
| Session about to end | "Your session ends in <time>." | The dialog of SGN-4.7 with "Continue" |
| Session ended while working | "Your session has ended." | The page stays, without its figures (SGN-4.11), with "Sign in again"; after it, the same place and the unsaved edits (10.8) |
| Provider down | "Signing in is not available for now. Try again later." | Open sessions go on while their token is valid (6.6); nobody new can sign in |
| Public identity down | "This link is not available for now. Try again later." | Only for a link that passed its checks (SGN-9.3) |

## SGN-11 Keys of Ceyx

- **SGN-11.1.** Ceyx signs only two things, with an asymmetric key (`EdDSA` or `ES256`): the
  host statement of CON-22.3 and the daily digest of the activity log (CON-15). Its public
  keys are published at `/.well-known/ceyx-keys` (CON-27.3) as a key set, each with a `kid`.
- **SGN-11.2.** Replacing a key: the new one is published before it is used and the old one
  stays published until every statement signed with it has expired, and for as long as a
  digest signed with it is kept (CFG-6.1). The key that protects stored sessions is replaced as SGN-4.12
  says.
- **SGN-11.3.** Private keys and secrets are read from files or the environment, never from
  storage, and never leave the server.

## Errors

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_SIGN_REQUIRED` | No valid session or token | `not_signed_in` | Sign in to continue. | SGN-4.5 |
| `CYX_SIGN_FAILED` | The sign-in attempt could not be completed | `not_signed_in` | Could not sign in. | SGN-3.5, SGN-3.6 |
| `CYX_SIGN_TOO_MANY_ATTEMPTS` | Too many sign-in starts from one address, or too many pending | `too_many_requests` | Too many attempts. Try again in a moment. | SGN-3.19 |
| `CYX_SIGN_NO_ROLE` | No group of the person gives a role | `not_allowed` | You do not have access to Ceyx. Ask your administrator. | SGN-3.8 |
| `CYX_SIGN_SESSION_ENDED` | The session ended | `not_signed_in` | Your session has ended. | SGN-4.3 |
| `CYX_SIGN_TOKEN_INVALID` | A program's token failed a check, or was refused after a sign-out | `not_signed_in` | The token is not valid. | SGN-8.2, SGN-8.8 |
| `CYX_SIGN_SCOPE` | The token lacks the scope for the act | `not_allowed` | The token does not allow this. | SGN-8.3 |
| `CYX_SIGN_ACCIPITER_AUDIENCE` | The token cannot be used for Accipiter | `not_allowed` | You are signed in, but the data cannot be read with your account. Ask your administrator. | SGN-5.2, SGN-8.4 |
| `CYX_SIGN_ACCIPITER_BRAKED` | Accipiter braked this installation | `unavailable` | Data is not available for now. Try again later. | SGN-5.7 |
| `CYX_SIGN_PROVIDER_UNAVAILABLE` | The provider cannot be reached | `unavailable` | Signing in is not available for now. Try again later. | SGN-5.5, SGN-10.1 |
| `CYX_SIGN_PUBLIC_UNAVAILABLE` | The public identity has no accepted token | `unavailable` | This link is not available for now. Try again later. | SGN-9.3 |
| `CYX_SIGN_TOO_MANY_FAILURES` | Too many invalid tokens | `too_many_requests` | Too many failed attempts. Try again later. | SGN-5.7, SGN-8.6 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Sign-in with Keycloak and with Ory Hydra, groups in the ID token | Session with the right role | SGN-3, SGN-6 |
| 2 | Answer with a `state` already used | Refused; no session | SGN-3.5 |
| 3 | ID token signed with `none`, with a symmetric algorithm, or with a key carried in the token | Refused | SGN-3.10, SGN-3.11 |
| 4 | ID token with another `aud`, another `azp`, another `nonce`, expired, without `sub`, of 17 KiB | Refused, each | SGN-3.9, SGN-3.13 to SGN-3.17 |
| 5 | Return address changed in the provider's answer | Ignored; the person lands inside Ceyx | SGN-3.3 |
| 6 | Person in no configured group | No session; `CYX_SIGN_NO_ROLE` | SGN-3.8 |
| 7 | Groups claim missing or not a list | No groups | SGN-6.3 |
| 8 | Person removed from their group | Role lost at the next renewal; session ends | SGN-6.2, SGN-4.3 |
| 9 | Two servers renew the same session at once | One renewal; the refresh token used once | SGN-5.4 |
| 10 | Provider down during renewal | Session continues while the token is valid; tries after 1, 2, 4 seconds | SGN-5.5 |
| 11 | Back-channel sign-out for a `sid` | Its sessions and streams end on every server within 5 seconds | SGN-7.2, SGN-4.3 |
| 12 | Session cookie sent from another site | Refused | SGN-4.5 |
| 13 | Session identifier in the address or a header | Ignored | SGN-4.1 |
| 14 | Storage read by someone without the key; object names listed | No usable token or session; no name is a session identifier | SGN-4.2 |
| 15 | Program with a valid token and `ceyx:edit`, person is a Reader | Edits refused | SGN-8.3 |
| 16 | Program token without Accipiter in its audience asks for the catalog | `CYX_SIGN_ACCIPITER_AUDIENCE` | SGN-8.4 |
| 17 | Public link while the public issuer is down; an unknown link at the same time | The first: "not available for now"; the second: as CON-18.3; people unaffected | SGN-9.3 |
| 18 | Each failure of rows 2 to 14, 19 to 27, 29 and 35 to 38 | No token in any log, trace, error or address | SGN-1.3 |
| 19 | Key replaced while sessions are open | Sessions go on; new ones use the new key | SGN-4.12 |
| 20 | Configuration with an `http` issuer, with `HS256`, with a secret in the file, with a role without group | Ceyx does not start, each | SGN-2.1 |
| 21 | A valid answer of the provider opened in a browser that did not start the attempt | `CYX_SIGN_FAILED`; no session | SGN-3.2, SGN-3.5 |
| 22 | The return from the provider, and arriving from a link on another site | A page of Ceyx, status 200; then the kept path with the session; no loop | SGN-3.18 |
| 23 | 21 sign-in starts in a minute from one address | The 21st: `CYX_SIGN_TOO_MANY_ATTEMPTS`; nothing stored | SGN-3.19 |
| 24 | The session steps of one person copied under the object of another session | The copied step does not open; that session ends | SGN-4.2 |
| 25 | A page left open two hours with its event stream and retries | The session ends by idle time | SGN-4.8 |
| 26 | Idle for the idle time less 2 minutes | An alert dialog with the time left and "Continue"; no popup window | SGN-4.4, SGN-4.7 |
| 27 | "Continue" before the longest life, provider session alive | Same tab signs in again; same place | SGN-4.7 |
| 28 | A person of a wall-display group, 13 hours without acts | Session alive, kind `screen`, role Reader, no export | SGN-4.9 |
| 29 | 1 000 requests on a held session | No storage request | SGN-4.10 |
| 30 | Session ends; another person signs in on the same tab | No figure of the first is shown; page loaded again; edits discarded | SGN-4.11 |
| 31 | Access token whose `aud` lacks Accipiter | Never sent to Accipiter; session without data | SGN-5.2 |
| 32 | Accipiter answers 501 `ACC_NOT_YET_AVAILABLE` to the check | Token accepted | SGN-5.2 |
| 33 | Accipiter answers `invalid_token` to 10 sign-ins in a minute | The 11th waits: `CYX_SIGN_TOO_MANY_FAILURES`; open sessions keep their data | SGN-5.7 |
| 34 | Accipiter answers `ACC_IDN_TOO_MANY_FAILURES` with `Retry-After: 30` | Nothing sent for 30 seconds; `CYX_SIGN_ACCIPITER_BRAKED`; no session ends | SGN-5.7 |
| 35 | The renewing server stops after its claim | Another renews after 30 seconds; the session goes on | SGN-5.4 |
| 36 | Renewal answers an ID token or user information with another `sub` | The session ends | SGN-6.5 |
| 37 | Renewal without ID token, groups configured from the ID token | Groups read from user information; if that fails the session ends | SGN-6.6 |
| 38 | Sign-out | Session ended everywhere; cookie cleared; the address sent to the provider holds no token | SGN-7.1 |
| 39 | Program token: 17 KiB; `typ` absent; an ID token; `HS256`; unknown `kid`; other `aud`; expired; no `iat`; life of two hours; no `sub` | `CYX_SIGN_TOKEN_INVALID`, same body, each | SGN-8.2, SGN-8.9 to SGN-8.17 |
| 40 | 20 invalid tokens in a minute from one address, then a valid one | Refused for 5 minutes with `CYX_SIGN_TOO_MANY_FAILURES` | SGN-8.6 |
| 41 | A program's event stream at the `exp` of its token | Closed | SGN-8.6 |
| 42 | An administrator ends a person's sessions; a program token issued before | Refused on every server within 5 seconds; one issued after is accepted | SGN-8.8 |
| 43 | A signed-in person, a program and an administrator's act while the public token exists | None of their requests to Accipiter carries the public token | SGN-9.2 |
| 44 | "Continue" before the longest life, with unsaved edits | The edits are saved first and are there after signing in again | SGN-4.13 |
| 45 | A page in screen mode for two hours, no act of the person | No request moves "last used"; the session ends by idle time | SGN-4.14 |
| 46 | `keys.sessions` holds the key `202122…3f` (the bytes 0x20 to 0x3f) | Its identifier is `212112aa83f9d24b` | SGN-4.12 |
| 47 | `keys.sessions` holds the key of 46 written in upper case; of 63 digits; followed by a space; the key of 46 twice | One finding `CYX_ADM_CONFIG_INVALID` each, at `/keys/sessions/0` for the first three and at `/keys/sessions/1` for the last; no finding holds the value | SGN-4.12 |
| 48 | `keys.sessions` is the key of 46, then the keys `[K2, K]` with K2 the bytes 0x40 to 0x5f | Every new step carries the identifier `a63219ee96588a82`; the steps sealed before still open with K; with `[K2]` alone they do not open and their sessions end | SGN-4.12, STO-7.6 |
| 49 | An attempt whose stored step does not open | `CYX_SIGN_FAILED`; no session | SGN-3.2, SGN-3.5 |
| 50 | Sign-in with the `User-Agent` of an iPhone; of an Android tablet; of a desktop browser on Windows; without the header | The sessions are kept with the device kinds `phone`, `tablet`, `computer` and `unknown`; the header is in no step | SGN-4.15 |
| 51 | Sign-in with a `User-Agent` of 1 025 bytes that contains `iPhone`; with two `User-Agent` lines, each of an iPhone | `unknown`, both | SGN-4.15 |
| 52 | 20 starts from one address at 0 s, 0.5 s … 9.5 s, a 21st at 10 s | The 21st: `CYX_SIGN_TOO_MANY_ATTEMPTS` with `retry_after_seconds` 50 | SGN-3.19 |
| 53 | Discovery answers 302, or a document whose `issuer` differs by a final `/` | The start: `CYX_SIGN_PROVIDER_UNAVAILABLE` with `retry_after_seconds` 30; nothing stored | SGN-2.2, SGN-3.5 |
| 54 | The provider declares `authorization_response_iss_parameter_supported: true`; the answer has no `iss` | `CYX_SIGN_FAILED`; no session | SGN-3.4 |
| 55 | The place asked for is `//other.example/x`, `/\other`, or 2 049 bytes | The place kept is `/` | SGN-3.3 |
| 56 | A sign-in starts with `accipiter.resource` an address; with it `accipiter`; without the table | The `scope` sent is `openid accipiter:discover accipiter:query`; `resource` is that address; absent; absent | SGN-5.1 |
| 57 | An ID token with `"middle_name": null` and `"updated_at": 1700000000.5`; one with the name `sub` twice | Accepted, both ignored; `CYX_SIGN_FAILED` | SGN-3.6 |
| 58 | `email` of 321 characters, `name` not in NFC; then a sign-in whose token has no `name` | Signed in; neither member in the record; the record has no `name` | SGN-3.7 |
| 59 | A person in no configured group signs in; a person signs in twice on one UTC day | No record; one step only | SGN-3.20 |
| 60 | The record changes between the read and the write, once; four times | Written on the new record; no session, the failure of storage answered | SGN-3.20 |
| 61 | `groups_from` `userinfo`: no `userinfo_endpoint` in the discovery document; the call fails; its `sub` differs | A failure of the provider; `CYX_SIGN_FAILED`; `CYX_SIGN_FAILED` | SGN-3.21 |
| 62 | Now is exactly `exp` + 60 s; `iat` exactly 60 s ahead; `exp` with a fraction | Refused; accepted; compared exactly | SGN-3.15 |
| 63 | A request on a session whose stored step does not open; a request with an identifier no server ever gave | `not_signed_in` with `CYX_SIGN_SESSION_ENDED`; with `CYX_SIGN_REQUIRED` | SGN-4.5 |

## Verification

- Keycloak (documentation of its API, read 2026-12-09): the "Group Membership" mapper puts
  the person's groups in a claim with a chosen name, in the ID token, the access token and
  the user information answer. It is added by the administrator; it is not on by default.
- Ory Hydra (its documentation, read 2026-12-09): Hydra keeps no accounts; the claims of the ID
  token are set by the company's sign-in application when it accepts consent, and can be
  changed at renewal by a token hook. Custom claims of the access token appear under `ext`
  by default. Hydra implements RP-initiated, front-channel and back-channel sign-out.
- Resource indicators (RFC 8707): experimental in Keycloak 26.8; Pocket ID 3.3.0 needs them.
- Accipiter (its specification, read 2026-12-09): the brake counts every `invalid_token`
  answer per network origin and replica, 20 per minute (Accipiter IDN-11.7); a function of a
  later version validates the token before it answers 501 (Accipiter API-2.11); background
  work and export need their own scopes (Accipiter JOB-4.1, JOB-5.1, IDN-6.4).

## To verify

- Keycloak: whether the groups claim carries the full path (`/parent/child`) or the name;
  either works, since SGN-6.1 compares exact text, but the installation guide (ADM-9) must
  say which.
- Ory Hydra: how the audience of the access token is asked (its `audience` parameter);
  Keycloak: back-channel sign-out against Ceyx, in the CI of test case 11.
- Each provider's behavior when a refresh token is used twice, for test cases 9 and 35.
- Keycloak and Ory Hydra: whether their access tokens carry `typ: at+jwt` (SGN-8.10) and
  `iat` (SGN-8.16) without extra configuration, and whether each accepts `logout_hint`.

Sources: Keycloak API documentation (keycloak.org), Ory documentation (ory.com/docs/hydra),
RFC 8707, RFC 9068, RFC 9126, RFC 9207, RFC 9728, RFC 10017.

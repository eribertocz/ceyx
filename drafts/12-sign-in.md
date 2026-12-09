# 12. Sign-in (level 3, approved 2026-12-09 under D-26)

How a person gets in, how Ceyx keeps their session and their tokens, where roles come from, how
a program identifies itself, and the identity of the public. It builds on section 2, 6.5, 8.2
(the server stands between the browser and Accipiter) and Accipiter's identity rules (IDN).

## SGN-1 Principles

- **SGN-1.1.** Ceyx has no accounts and no passwords of people. People sign in at the
  company's identity provider with OpenID Connect; Ceyx is a confidential client of it.
- **SGN-1.2.** Closed by default. On any doubt or failure while signing in, validating or
  renewing, the person is not in. No internal failure ends in an open session.
- **SGN-1.3.** No token ever reaches the browser, a log, a trace, an error or the activity
  log (8.2, PRI-15). The browser holds only the session cookie of 8.2.
- **SGN-1.4.** Ceyx trusts only the issuers of its configuration, compared by exact text.
- **SGN-1.5.** There is no development shortcut that skips sign-in. In development Ceyx runs
  against the same reference providers, in containers.
- **SGN-1.6.** "Now" for every rule here comes from the clock port; random values from the
  randomness port.

## SGN-2 What the administrator configures

| Item | Detail |
|---|---|
| Issuer of people | Address (HTTPS), client identifier, how Ceyx proves itself (`private_key_jwt`, or a client secret read from a file or the environment, never written in the configuration), accepted signature algorithms |
| Groups | The claim that carries the person's groups (a name or a path, `groups` by default) and whether it is read from the ID token or from the user information endpoint |
| Roles | Which group gives which role (2.1) and which groups dashboards can be shared with |
| Accipiter | Its resource identifier, so that Ceyx asks for an access token whose audience contains it, and the scopes `accipiter:discover` and `accipiter:query` |
| Public identity | Only when public links are used: its own issuer and machine client (6.5) |
| Programs | Only when the program door is on: the resource identifier of this Ceyx |
| Session | Idle time, 2 hours; longest life, 12 hours [Default] |
| Keys | The key that protects stored sessions and the key that signs host statements (SGN-11), each read from a file or the environment, each replaceable without stopping |

- **SGN-2.1.** Ceyx does not start with a configuration that names an issuer without HTTPS,
  a symmetric or absent signature algorithm, a secret written in the file, or a role given
  to no group.
- **SGN-2.2.** The provider's addresses and keys come from its discovery document. Requests
  to it take at most 5 seconds and 1 MiB, follow no redirect to another server, and its keys
  are kept and refreshed as Accipiter does (IDN-4): at least every 24 hours, at most once
  every 30 seconds for an unknown key.

## SGN-3 Signing in

- **SGN-3.1.** Authorization code with PKCE (`S256`), always (8.2). No other grant is used
  for people.
- **SGN-3.2.** Each attempt carries its own `state`, `nonce` and PKCE verifier, random, kept
  by the server for 10 minutes [Default] and usable once.
- **SGN-3.3.** The return address is one fixed address of the configuration. The place the
  person was going to is kept by the server with the attempt, as a path inside Ceyx; it is
  never read from the provider's answer, so sign-in cannot be used to send someone elsewhere.
- **SGN-3.4.** When the provider offers pushed authorization requests (RFC 9126), Ceyx uses
  them. When the answer carries `iss` (RFC 9207), it must equal the configured issuer.
- **SGN-3.5.** The answer is refused when `state` is unknown, used or expired, when it
  carries an error, or when the code cannot be exchanged. The person sees one screen, "Could
  not sign in", with a way to try again; the reason goes to the log.
- **SGN-3.6.** The ID token is validated before anything else is done with it: signed with an
  accepted algorithm (never `none` or symmetric) by a key of the issuer found by `kid`, never
  by a key the token carries; `iss` exact; `aud` contains the client identifier, and `azp`
  equals it when present; `exp`, `iat` and `nbf` within 60 seconds of tolerance; `nonce`
  equal to the attempt's; `sub` present; at most 16 KiB.
- **SGN-3.7.** The person is the pair (issuer, `sub`) (CON-19). Name and e-mail are copied
  for display only.
- **SGN-3.8.** Roles (SGN-6) are worked out before the session exists. Someone in no
  configured group gets no session and sees "You do not have access to Ceyx", with nothing
  about what exists.

## SGN-4 The session

- **SGN-4.1.** A session has an identifier of 256 random bits, new at every sign-in, carried
  by the cookie of 8.2 and by nothing else. It is never accepted from an address, a header
  or a body.
- **SGN-4.2.** The server keeps, per session: the person, the role, the groups used, the
  tokens, when it started, when it was last used, and the provider's own session identifier
  (`sid`) when given. Stored encrypted and authenticated; reading storage is not enough to
  use a session.
- **SGN-4.3.** A session ends when it is idle longer than the idle time, when it reaches its
  longest life, when the person signs out, when the provider says so (SGN-7), when renewal
  fails, when the person's groups give no role any more, or when an administrator ends it.
  An ended session is refused by every server within 5 seconds [Default].
- **SGN-4.4.** Before a session ends by time the person is told (`session_ending`, CON-14)
  and may continue by signing in again in a small window; the page and unsaved work stay
  (10.8).
- **SGN-4.5.** Every request that changes something or reads data passes the checks of 8.2
  against requests from other sites. A request without a valid session receives
  `not_signed_in` and nothing else.
- **SGN-4.6.** A person may have several sessions (several devices). They see them (device
  kind, started, last used) and may end any of them.

## SGN-5 Tokens for Accipiter

- **SGN-5.1.** Ceyx asks for an access token whose audience contains Accipiter's resource
  identifier, with the scopes of SGN-2 and no more. Ceyx does not depend on resource
  indicators (RFC 8707): the audience is set at the provider.
- **SGN-5.2.** At sign-in Ceyx checks, without trusting it for anything else, that the access
  token is one Accipiter will take: it asks Accipiter for its capabilities with it. If
  Accipiter refuses it, the person is told that their sign-in works but the data service does
  not accept it, and the administrator finds the exact reason in the log.
- **SGN-5.3.** Ceyx renews the access token 60 seconds before it expires and never sends one
  it knows has expired (8.2), so that Accipiter's brake on invalid tokens (IDN-11.7) is never
  triggered by Ceyx.
- **SGN-5.4.** One renewal at a time. With several servers, only one renews a given session:
  the others wait for its result. A refresh token is never used twice, so a provider that
  detects reuse never ends the session by Ceyx's own doing.
- **SGN-5.5.** If renewal fails because the provider refuses, the session ends (SGN-4.3). If
  it fails because the provider cannot be reached, the session goes on while its access token
  is valid, and renewal is tried again with growing pauses.
- **SGN-5.6.** Accipiter's session tickets are kept with the session of the person and
  follow the same rules as tokens.

## SGN-6 Roles from groups

- **SGN-6.1.** Groups are read at sign-in and again at every renewal. A group is matched by
  exact text against the configuration; nothing is trimmed or changed in case.
- **SGN-6.2.** The highest role among the person's groups applies (2.1). A change takes
  effect at the next renewal: at most the life of the access token.
- **SGN-6.3.** When the claim is missing or is not a list of texts, the person has no groups.
  It is never guessed from another claim.
- **SGN-6.4.** A Ceyx role gives no data (2.1): what a person sees is decided by Accipiter
  with the same token.

## SGN-7 Signing out

- **SGN-7.1.** Signing out ends the Ceyx session on every server, clears the cookie, and
  sends the person to the provider's sign-out (OpenID Connect RP-Initiated Logout) with the
  ID token as hint, so the provider's session ends too.
- **SGN-7.2.** Ceyx accepts the provider's back-channel sign-out (OpenID Connect
  Back-Channel Logout): it validates the sign-out token like an ID token, with its own rules
  (the event claim present, no `nonce`), and ends the sessions of that `sid`, or of that
  person when there is no `sid`. A token already seen is ignored.
- **SGN-7.3.** After sign-out the browser keeps nothing: results lived only in memory (8.1)
  and the page is replaced.

## SGN-8 Programs

- **SGN-8.1.** A program acts for a person (D-9). It brings the person's access token,
  issued by the same provider to the program's own client, in `Authorization: Bearer`. Never
  in an address, a body or a cookie.
- **SGN-8.2.** Ceyx validates it as Accipiter validates its own (IDN-3): size, signed JWT,
  issuer, algorithm, key by `kid`, signature, audience containing this Ceyx's resource
  identifier, `exp` required, at most one hour of life, `sub` required.
- **SGN-8.3.** Scopes: `ceyx:read` (what a reader may do) and `ceyx:edit` (what an author
  may do on drafts). The person's role still applies: a scope never gives more than the role
  (2.2). There is no scope for publishing, sharing or links (CON-5.11).
- **SGN-8.4.** For what needs Accipiter (the catalog, "check and estimate"), the same token
  must also name Accipiter in its audience and carry Accipiter's scopes; Ceyx passes it only
  to Accipiter. Without them those functions answer an error that says what is missing; Ceyx
  never uses another identity in the person's place.
- **SGN-8.5.** Ceyx publishes the protected resource metadata document (RFC 9728) with its
  resource identifier, its issuers and its scopes, so a program finds how to get a token.
- **SGN-8.6.** A program has no session and no cookie: each request is validated on its own.
  Too many invalid tokens from one address are slowed and then refused for a time.
- **SGN-8.7.** Roles for a program come from the groups claim of the access token when
  present, otherwise from the user information endpoint, asked at most once per token.

## SGN-9 The public identity

- **SGN-9.1.** The public is not a person (2.6). For a public link the server uses a token of
  a machine client on its own issuer (6.5), obtained with client credentials, kept only in
  the server's memory and renewed before it expires.
- **SGN-9.2.** That token is used only for requests of a valid public link (CON-18) and
  never for a signed-in person, a program or an administrator's act, except the
  administrator's preview "as the public" (2.6).
- **SGN-9.3.** When the public token cannot be obtained, public links answer "This link is
  not available for now"; people's sessions are not affected.

## SGN-10 What the person sees

| Moment | What is shown |
|---|---|
| Not signed in | Straight to the provider; after signing in, back to where they were going |
| Could not sign in | One screen, no detail, "Try again" |
| No role | "You do not have access to Ceyx. Ask your administrator." |
| Session about to end | A notice with "Continue"; work is kept |
| Session ended while working | The page stays, dimmed, with "Sign in again"; after it, the same place and the unsaved draft (10.8) |
| Provider down | Open sessions go on while their token is valid (6.6); nobody new can sign in, and the screen says so |

## SGN-11 Keys of Ceyx

- **SGN-11.1.** Ceyx signs only one thing: the host statement of CON-22.3, with an
  asymmetric key (`EdDSA` or `ES256`). Its public keys are published at a fixed address as a
  key set, each with a `kid`.
- **SGN-11.2.** Replacing a key: the new one is published before it is used and the old one
  stays published until every statement signed with it has expired. The same for the key
  that protects stored sessions: both are accepted for reading while the old sessions live.
- **SGN-11.3.** Private keys and secrets are read from files or the environment, never from
  storage, and never leave the server.

## Errors

| Code | When | Class |
|---|---|---|
| `CYX_SIGN_REQUIRED` | No valid session or token | `not_signed_in` |
| `CYX_SIGN_FAILED` | The sign-in attempt could not be completed (SGN-3.5, SGN-3.6) | `not_signed_in` |
| `CYX_SIGN_NO_ROLE` | No group of the person gives a role | `not_allowed` |
| `CYX_SIGN_SESSION_ENDED` | The session ended (SGN-4.3) | `not_signed_in` |
| `CYX_SIGN_TOKEN_INVALID` | A program's token failed SGN-8.2 | `not_signed_in` |
| `CYX_SIGN_SCOPE` | The token lacks the scope for the act | `not_allowed` |
| `CYX_SIGN_ACCIPITER_AUDIENCE` | The token cannot be used for Accipiter (SGN-5.2, SGN-8.4) | `not_allowed` |
| `CYX_SIGN_PROVIDER_UNAVAILABLE` | The provider cannot be reached | `unavailable` |
| `CYX_SIGN_TOO_MANY_FAILURES` | SGN-8.6 | `too_many_requests` |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Sign-in with Keycloak and with Ory Hydra, groups in the ID token | Session with the right role | SGN-3, SGN-6 |
| 2 | Answer with a `state` already used | Refused; no session | SGN-3.5 |
| 3 | ID token signed with `none`, with a symmetric algorithm, or with a key carried in the token | Refused | SGN-3.6 |
| 4 | ID token with another `aud`, another `nonce`, or expired | Refused | SGN-3.6 |
| 5 | Return address changed in the provider's answer | Ignored; the person lands inside Ceyx | SGN-3.3 |
| 6 | Person in no configured group | No session; `CYX_SIGN_NO_ROLE` | SGN-3.8 |
| 7 | Groups claim missing or not a list | No groups | SGN-6.3 |
| 8 | Person removed from their group | Role lost at the next renewal; session ends | SGN-6.2, SGN-4.3 |
| 9 | Two servers renew the same session at once | One renewal; the refresh token used once | SGN-5.4 |
| 10 | Provider down during renewal | Session continues while the token is valid | SGN-5.5 |
| 11 | Back-channel sign-out for a `sid` | Its sessions end on every server within 5 seconds | SGN-7.2, SGN-4.3 |
| 12 | Session cookie sent from another site | Refused | SGN-4.5 |
| 13 | Session identifier in the address or a header | Ignored | SGN-4.1 |
| 14 | Storage read by someone without the key | No usable token or session | SGN-4.2 |
| 15 | Program with a valid token and `ceyx:edit`, person is a Reader | Edits refused | SGN-8.3 |
| 16 | Program token without Accipiter in its audience asks for the catalog | `CYX_SIGN_ACCIPITER_AUDIENCE` | SGN-8.4 |
| 17 | Public link while the public issuer is down | "Not available for now"; people unaffected | SGN-9.3 |
| 18 | Any failure above | No token in any log, trace or error | SGN-1.3 |
| 19 | Key replaced while sessions are open | Sessions go on; new ones use the new key | SGN-11.2 |

## Verification

- Keycloak (documentation of its API, read 2026-12-09): the "Group Membership" mapper puts
  the person's groups in a claim with a chosen name, in the ID token, the access token and
  the user information answer. It is added by the administrator; it is not on by default.
- Ory Hydra (its documentation, read 2026-12-09): Hydra keeps no users; the claims of the ID
  token are set by the company's sign-in application when it accepts consent, and can be
  changed at renewal by a token hook. Custom claims of the access token appear under `ext`
  by default. Hydra implements RP-initiated, front-channel and back-channel sign-out.
- Resource indicators (RFC 8707) in Keycloak are experimental as of 26.8; this is why
  SGN-5.1 does not depend on them.

## To verify

- Keycloak: whether the groups claim carries the full path (`/parent/child`) or the name;
  either works, since SGN-6.1 compares exact text, but the installation guide must say which.
- Ory Hydra: how the audience of the access token is asked (its `audience` parameter).
- Keycloak: back-channel sign-out against Ceyx, in the CI of test case 11.
- Each provider's behavior when a refresh token is used twice, for test case 9.
- How the session store stays fast and consistent across servers: chapter "Storage".

Sources: Keycloak API documentation (keycloak.org), Ory documentation (ory.com/docs/hydra),
RFC 8707, RFC 9126, RFC 9207, RFC 9728, RFC 10017.

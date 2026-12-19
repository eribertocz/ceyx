# Threat model

What an attacker of Ceyx wants, where they can reach it, and which rule and which attack case
defend each entry point. This chapter describes; what it requires is enforced by the rules it
names (CNV-1.4), and its completeness by ENG-5.9: every route of CON-26 of a version has a row
here before that version is released. It covers 0.2.0: sign-in, the frame and the published
files. Each later version adds the rows of its routes.

## Assets

| Asset | Why it matters | Where it lives |
|---|---|---|
| Sessions | A stolen session is the person (SGN-4) | The session cookie in the browser; the session record in storage |
| Tokens of the identity provider | They prove a person; Ceyx keeps none after sign-in (SGN-3) | Memory, for one sign-in |
| The client key and the session keys | They sign the client assertion and protect sessions (SGN-2.12, CFG-3.25) | Secrets of the configuration, memory |
| Person records and preferences | Personal data (SGN-3.7, CON-19) | Storage |
| Results | Figures that must be exact and seen only by those allowed (PRI-4, PRI-14) | Never stored; from 0.5.0 |
| The activity log | Proof of who did what (ROL-8) | Storage |

## Trust boundaries and attackers

| Boundary | Attacker | What they control |
|---|---|---|
| Browser to Ceyx | A person on the internet; a page of another site in the same browser | Every byte of a request, cookies they hold, the `Origin` a page can send |
| Ceyx to the identity provider | A provider that is down, slow or answers wrongly; a network attacker without the TLS keys | The discovery document, key sets and token answers |
| Ceyx to storage | An operator error; a store that loses or reorders writes | Objects and their order |
| The machine | Anyone who opens many connections or slow ones | Connections, time, descriptors |
| The configuration | The administrator, trusted, who can still make mistakes | The file and secrets, checked by `ceyx check` (ADM-2.3) |

## Routes of 0.2.0

Every route first passes the order of CON-26.8: limits, header, route, contract version,
version of the route, and then its own check. Attack cases are kind 3 of TST-2.5 (`security`).
Each case below fails first against a server without the defense.

| Route | Threats | Defended by | Attack case |
|---|---|---|---|
| Every connection | Slow handshakes; descriptors exhausted; a flood of connections | CON-29.13 | A connection that sends nothing for 11 s is closed; 4 097 connections, the last waits; a failed `accept` pauses |
| Every request | Oversized headers, paths or bodies; an unknown path or method used to tell routes apart | CON-29.11, CON-26.3, CON-26.5 | A header line of 8 KiB + 1, a path of 2 049 characters, a body 1 byte over its limit: refused before it is read whole; an unknown path and a known path with an unknown method answer the same |
| `GET /signin` | An open redirect through the kept place; a flood of attempts | SGN-3.3, SGN-3.19 | A kept place `//other.example`, `/\other.example` or `https://other.example` is kept as `/`; the 21st start in a minute from one address is refused |
| `GET /signin/return` | A `state` of another attempt; a replayed return; a return without the attempt cookie; a forged ID token (`none`, HS256 with the public key, a key of another issuer, another audience, expired, another nonce) | SGN-3.2, SGN-3.5, SGN-3.6 to SGN-3.16 | Each is refused; a replay makes no call to the provider |
| Session fixation | A session identifier planted before sign-in, or sent in an address, a header or a body | SGN-4.1 | A new identifier after sign-in; the planted one unknown; an identifier outside the cookie ignored |
| `POST /signout` | A page of another site signs the person out | CON-29.2 (session cookie and a same-origin `Origin`) | `Origin` of another site, or none: refused, the session lives |
| `POST /backchannel-logout` | A forged logout token; a cookie used as proof | SGN-7.2 | A logout token of another issuer or audience is refused; a cookie is never read |
| `/api/v1/*` (`GET /capabilities`, `GET` and `PATCH /me`, `GET /me/sessions`, `DELETE /me/sessions/{session}`, `GET /events`) | Requests forged by another site; reading or ending another person's session; telling "not allowed" from "does not exist" | CON-29.1, CON-29.3, SGN-4.5, CON-44.3, PRI-8 | Without `Ceyx-Request`, or with a cookie and `Origin` of another site: `CYX_HTTP_HEADER_MISSING` before anything is read; ending a session of another person answers as one that does not exist |
| `PATCH /me` | Lost updates between two tabs | CON-19.8, CON-19.9 | Two writes on the same `on`: the second merges and is sent again, nothing is lost |
| `GET /`, screen paths, `GET /assets/{file}` | Script injection; framing by another site; a stale or altered file | ADM-8.4, ADM-8.9, ADM-8.10, ADM-8.7 | An inline script, a style element and an `on…` attribute are blocked by the policy; a frame of another origin is not drawn; the headers equal those of ADM-8.4 byte for byte |
| `GET /installation`, `GET /brand/{identity}`, `GET /contracts/{version}/…`, `GET /tokens/{version}/…` | A cookie read on a public route; a path that escapes its folder | CON-29.2, CON-27.4, CON-43.3 | A cookie sent is not read; a path with `..`, a path that names no file of its folder, or another version answers `CYX_HTTP_ROUTE_NOT_FOUND` |
| `GET /healthz`, `GET /readyz` | Disclosure of the state of the installation | ADM-6.1 | The status code only; no body |
| Any answer | A token, a ticket or a secret in a log, a trace, an error or an address | PRI-15 | A sign-in traced end to end: none of them appears |
| A preflight from another origin | Another site allowed to call the API | 8.2 | Never allowed, for every route |

## Outside this model

- An administrator who is malicious: the configuration and the machine are theirs.
- The identity provider when it is compromised: Ceyx trusts the keys it publishes (SGN-2.2).
- The browser of the person when it is compromised.

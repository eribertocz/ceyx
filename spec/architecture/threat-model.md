# Threat model

What an attacker of Ceyx wants, where they can reach it, and which rule and which attack case
defend each entry point. This chapter describes; what it requires is enforced by the rules it
names (CNV-1.4), and its completeness by ENG-5.9: every route of CON-26 of a version has a row
here before that version is released. It covers 0.2.0 (sign-in, the frame and the published
files) and 0.3.0 (the library, the activity log and Administration). Each later version adds
the rows of its routes.

## Assets

| Asset | Why it matters | Where it lives |
|---|---|---|
| Sessions | A stolen session is the person (SGN-4) | The session cookie in the browser; the session record in storage |
| Tokens of the identity provider | They prove a person; Ceyx keeps none after sign-in (SGN-3) | Memory, for one sign-in |
| The client key and the session keys | They sign the client assertion and protect sessions (SGN-2.12, CFG-3.25) | Secrets of the configuration, memory |
| Person records and preferences | Personal data (SGN-3.7, CON-19) | Storage |
| Results | Figures that must be exact and seen only by those allowed (PRI-4, PRI-14) | Never stored; from 0.5.0 |
| The activity log | Proof of who did what (ROL-8) | Storage |
| Folders, their grants and the entries of the library | Who may see what; the work of authors (ROL-3, CON-16, CON-17) | Storage, and the index of each server (STO-5) |
| Personal folders | What one author keeps for themselves (CON-17.5) | Storage |

## Trust boundaries and attackers

| Boundary | Attacker | What they control |
|---|---|---|
| Browser to Ceyx | A person on the internet; a page of another site in the same browser | Every byte of a request, cookies they hold, the `Origin` a page can send |
| Ceyx to the identity provider | A provider that is down, slow or answers wrongly; a network attacker without the TLS keys | The discovery document, key sets and token answers |
| Ceyx to storage | An operator error; a store that loses or reorders writes | Objects and their order |
| A person to another person | A signed-in person with fewer rights: a reader, an author on another folder | Their own session, every `id` and cursor they have seen, the files they import |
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
| `GET /signin/return/{issuer}` | One issuer made to deliver the code or the token of another (mix-up); an `issuer` that no entry has | REL-5.5, SGN-3.4 | An attempt at one issuer whose answer arrives at the address of another, in both directions, and one whose `iss` is of the other: refused, with no call to any provider; an unknown `issuer`: as an unknown path |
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

## Routes of 0.3.0

Every route of 0.3.0 passes, after the order of CON-26.8, the session, the role and the level
the person holds on the item (ROL-9), read from storage and never from the index before an act
is written (CON-16.21). Its own limits of use (ADM-5.1) apply to every request with a session.

| Route | Threats | Defended by | Attack case |
|---|---|---|---|
| `GET /folders`, `GET /folders/{folder}`, `GET /entries`, `GET /entries/{entry}` and its versions and draft | Reading a folder or an entry without access; telling "not allowed" from "does not exist"; reading another person's personal folder; reading the grants without `grant` | ROL-9.1, PRI-8, CON-17.5, CON-17.6, ROL-9.6 | A reader asks for an `id` of a folder with no grant, one in the trash bin and one that does not exist: the same answer, byte for byte; an administrator asks for another person's personal folder: only its existence and its last use; an author with `edit` receives no `grants` and no `effective` |
| A cursor of a list | A cursor forged or altered to skip the check, or taken from another person or another list | CON-31.2 | A cursor with one byte changed, and one of another person's list: refused as invalid, nothing listed |
| `POST /search` | Finding by search what one may not see, by a name of a field, a metric or a text of a draft | CON-16.15, PRI-8 | A text that matches only an entry the person may not view, and only the draft of an entry they may view but not edit: no result, and the same answer as a text that matches nothing |
| `POST /folders`, `POST /folders/{folder}/acts`, `POST /entries/{entry}/acts` | Acting without the level; a change based on an old state; a cycle or a depth beyond the limit; a name taken twice from two servers; a move into a folder whose grants widen access unseen; a program acting where it may not | ROL-9.2 to ROL-9.5, CON-16.9, CON-17.9, CON-16.14, CON-17.4, CON-16.20 | An act with `edit` where `manage` is needed: refused, and nothing said of the item to a person who may not view it; an act on an `on` that is not the last: `CYX_LIB_STATE_CHANGED`; two moves that would make a cycle together: the second `CYX_LIB_FOLDER_CYCLE`; two renames to one name on two servers: one succeeds; `try` changes nothing and writes no record; a program's `delete`: `CYX_LIB_PROGRAM_NOT_ALLOWED` |
| `POST /entries` with `import` | A file built to exhaust memory or disk (a ZIP bomb, too many files, huge images); names outside the format; a document that names what the person may not see | EXP-7.4, EXP-7.8 | A file of 20 MB + 1 byte: refused before the body is read further; a ZIP that expands past 24 MB: reading stops at the limit; a member named `../x` is not read; nothing is created by a refused import (CON-16.13) |
| `GET /activity` | Reading another person's records without `activity`; inferring business data from a record | ROL-2.5, CON-15.2 | A reader asks with `person` of another person: only their own records are read; a record holds no value, filter or member |
| `GET /admin/…`, `POST /admin/…` | A person without the capability reaching an area; forgetting or ending the sessions of a person from another site; telling which areas exist | ROL-2.5, CON-29.1, CON-29.3 | Without `people`: refused before anything is read; a `POST` with a cookie and the `Origin` of another site: refused before it acts |
| Every refusal of 0.3.0 | Filling the activity log with refusals to hide an act | CON-15.9 | 11 refusals of one person in a minute: 10 records and one `refusals_summed` with the count |

## Outside this model

- An administrator who is malicious: the configuration and the machine are theirs.
- The identity provider when it is compromised: Ceyx trusts the keys it publishes (SGN-2.2).
- The browser of the person when it is compromised.

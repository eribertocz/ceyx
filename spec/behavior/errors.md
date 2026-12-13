# 20. Errors

How every failure of Ceyx is named, delivered and shown. The contract is `ceyx.error`
(CON-13). It builds on SC-12, 10.5 (panel states) and Accipiter's error rules (Accipiter
ERR).

## ERR-1 Principles

- **ERR-1.1.** Every failure is an error with a code of the registry. No error without a
  code, no free-text error (CON-13.1).
- **ERR-1.2.** One registry, `reference/error-codes.md`, generated from the Errors tables of
  the specification (ERR-4.1): each code once, with its class, its fixed English message and
  the rule it comes from. A check fails when the code emits a code outside it, when a code
  has no message, or when a code has no text in a language of the interface (CON-13.6).
- **ERR-1.3.** A published code never changes meaning and is never reused.
- **ERR-1.4.** A message never holds a data value, a filter value, a name the person may
  not see, a query, an address, a path or a secret (CON-13.2).
- **ERR-1.5.** What does not exist and what belongs to someone else answer the same
  (CON-13.4).
- **ERR-1.6.** One failure never spreads: the error of a panel stays in that panel (10.5),
  the error of a piece in that piece (CON-20.6), and the server never stops because one
  request failed (CON-13.7).
- **ERR-1.7.** An error always says what the person can do next: try again, wait, change
  something, ask the administrator; with the request identifier for support (SC-12).
- **ERR-1.8.** Every code has a message: one fixed English sentence without a placeholder,
  written in the `Message` column of the table that defines the code. What varies (a limit,
  a count, seconds to wait) travels in the fields of `ceyx.error`, never inside the message.

## ERR-2 Classes

- **ERR-2.1.** Over HTTP the body is the `ceyx.error` document in the form of RFC 9457
  (`application/problem+json`), with a stable `type` per code (CON-30.1).
- **ERR-2.2.** `retry_after_seconds` is given in `too_many_requests` and `unavailable`.
- **ERR-2.3.** The classes are this closed list. Each has one meaning, one HTTP status and
  one behavior of the interface:

  | Class | Means | HTTP | The interface |
  |---|---|---|---|
  | `invalid_document` | What was sent breaks a contract | 400 | Shows where; in the editor, at the field |
  | `not_signed_in` | No valid session or token | 401 | Sign-in again, keeping the place (SGN-10) |
  | `not_allowed` | The role, the folder or the scope does not allow it | 403 | "You cannot do this here" |
  | `not_found` | Does not exist, or is someone else's | 404 | "Not found" |
  | `conflict` | Someone changed it first | 409 | Shows the differences (CON-7.4) |
  | `model_changed` | A metric, a field or a resource the panel names is gone | 422 | "This panel uses something that no longer exists"; an author is offered a replacement when the model declares one (EDT-5.10) |
  | `limit` | Too large or too many for a limit | 422 | Says the limit and what would fit |
  | `too_many_requests` | A limit of use | 429 | Waits the seconds given and tries a read again as PRF-5 allows; never for the codes of ERR-3.5 that forbid it |
  | `timeout` | Took longer than the time allowed (PRF-4) | 504 | "Retry"; offers to make it lighter |
  | `cancelled` | Cancelled by the person or by leaving | 409 | Nothing shown |
  | `unavailable` | A neighbor or storage cannot be reached, or the server is overloaded | 503 | "Not available now", says which service; tries again as PRF-5 allows |
  | `receipt_invalid` | A result failed the checks of RCT-2 | 502 | "The result could not be verified"; never shows the data |
  | `not_yet_available` | A function of a later version | 501 | Says in which version |
  | `internal` | Unexpected | 500 | "Something failed", with the request identifier |

## ERR-3 Errors that come from Accipiter and Menura

- **ERR-3.1.** An error of Accipiter or Menura is passed on, never renamed or grouped
  (CON-13.5). `source` names the neighbor, `code` is the neighbor's code unchanged
  (CNV-2.2), and `upstream` keeps its code, class, request identifier, `location` and
  `diagnostics` (Accipiter ERR-2.2, ERR-2.3) as they arrived; the check of the editor uses
  the last two to point at a field of a panel. Ceyx adds its own class by ERR-3.4 and
  ERR-3.5 (the mapping by code is CON-10.13), so the interface has one way to show them.
- **ERR-3.2.** A query refused by Menura for a reason other than the model having changed is
  a defect of Ceyx: it is logged with both request identifiers and counted in a metric that
  must stay at zero in CI.
- **ERR-3.3.** "Not available with your permissions" (2.4) is not an error: Delivery removed
  the item before asking, and the panel says so without names. A panel whose query Accipiter
  refuses for the person's permissions shows the same sentence, also without names (PRI-8).
- **ERR-3.4.** The class Ceyx gives, by the neighbor's class, where ERR-3.5 does not name
  the code:

  | Accipiter's class | Ceyx's class |
  |---|---|
  | `unauthenticated` | `not_signed_in`, after one renewal was tried (SGN-5.2); never a token sent again, and braked by SGN-5.7 |
  | `forbidden` | `not_allowed` |
  | `not_found`, `gone` | `not_found` |
  | `invalid_query` | `model_changed` when the code says a name is unknown or not authorized; otherwise `internal`, because Ceyx's planner wrote a query Menura refused (ERR-3.2) |
  | `result_limit`, `too_large` | `limit` |
  | `rate_limited` | `too_many_requests` |
  | `cancelled`, `timeout`, `unavailable` | The same |
  | `conflict` | `internal`: Ceyx's `conflict` means only "someone saved first" and no failure of Accipiter is that |
  | `not_implemented` | `not_yet_available` |
  | `internal`, `invalid_request` | `internal` |

- **ERR-3.5.** Codes whose class is too coarse are mapped one by one. Each has its own text
  in the catalog:

  | Accipiter's code | Ceyx's class and what happens |
  |---|---|
  | `ACC_SES_EXPIRED` | Not shown as an error: the session is opened again and the dashboard follows DSH-7.4 |
  | `ACC_SES_PUBLICATION_WITHDRAWN`, `ACC_SES_MODEL_WITHDRAWN`, `ACC_SES_PINNED_STATE_GONE` | `not_found`; the panels become "not current" with the text "The data or the model of this view was withdrawn" and the dashboard follows DSH-7.4 |
  | `ACC_SES_PUBLICATION_NOT_AVAILABLE` | `not_found`; "See as of" and "What changed" say the data of then is no longer kept (CHG-1.7) |
  | `ACC_SES_MODEL_INCOMPATIBLE` | `model_changed` (CHG-1.15, DSH-7.4) |
  | `ACC_JOB_EXPIRED` | `not_found`; a set of pages is made again (PVT-2.6); an export ends (EXP-6.8) |
  | `ACC_JOB_PERMISSIONS_CHANGED` | `not_allowed`; the table is loaded again (PVT-2.11); an export ends (EXP-6.8) |
  | `ACC_JOB_NOT_READY` | Not an error: the server keeps waiting for the job (EXP-6.7) |
  | `ACC_LIM_RATE`, `ACC_LIM_CONCURRENCY` | Normal flow: the server's queue waits and sends again (CON-9.3). They reach the person only when PRF-5 is exhausted, as `too_many_requests` |
  | `ACC_LIM_QUOTA` | `too_many_requests`; text "You have used your query time for today", with the time of the reset from `retry_after_seconds`. Never tried again by Ceyx or by the browser |
  | `ACC_JOB_USER_QUOTA` | `too_many_requests`; text "Your space for stored results is full". Never tried again by Ceyx or by the browser |
  | `ACC_IDN_TOO_MANY_FAILURES` | `unavailable` for the whole installation until the time Accipiter states; no request is sent to Accipiter before it (SGN-5) |

- **ERR-3.6.** Where a rule of Ceyx gives a refusal of a neighbor a Ceyx code of its own
  (for example `CYX_CHG_THEN_NOT_KEPT`, `CYX_EXP_EXPIRED`), the error carries that code,
  `source` still names the neighbor, and `upstream` keeps the neighbor's error whole.
- **ERR-3.7.** Automatic retries of errors that come from a neighbor follow PRF-5 and
  nothing else: no rule of this chapter adds a retry.

## ERR-4 The registry by area

- **ERR-4.1.** Every code is defined in the `## Errors` table of the chapter that owns its
  area, with the columns Code, When, Class, Message and Rule. Nothing is left for an issue:
  the specification fixes a code before the issue that implements it is created (FLU-4.2),
  and an implementer who needs a code that does not exist opens a `spec-defect` issue
  (FLU-7). A code never exists in code alone.
- **ERR-4.2.** The areas. A chapter that is not in this table uses its rule prefix of CNV-1
  as its area (for example `CYX_DSH_`, `CYX_NAV_`). A check fails on a code whose area is
  neither:

  | Prefix | Area | Chapter |
  |---|---|---|
  | `CYX_CON_` | Reading a contract | 11.1 |
  | `CYX_EDIT_` | Edits | 11.3 |
  | `CYX_CHECK_` | Findings of the check | 11.9 |
  | `CYX_VIEW_` | View state and panel requests | 11.4 |
  | `CYX_ACT_` | Activity records | 11.5 |
  | `CYX_EVENT_` | Event streams | 11.5 |
  | `CYX_LIB_` | Entries and folders | 11.6 |
  | `CYX_LINK_` | Public links | 11.6 |
  | `CYX_PERSON_` | The person's own record | 11.6 |
  | `CYX_HOST_` | Pieces | 11.7 |
  | `CYX_HTTP_` | The HTTP binding | 11.8 |
  | `CYX_SIGN_` | Sign-in | 12 |
  | `CYX_STO_` | Storage | 13 |
  | `CYX_CHT_` | Charts | 14 |
  | `CYX_PVT_` | Pivot table and drill | 15 |
  | `CYX_MAP_` | Maps | 16 |
  | `CYX_RCT_` | Receipt | 17 |
  | `CYX_EXP_` | Export and import | 18 |
  | `CYX_ADM_` | Administration, configuration and limits of use | 19 |
  | `CYX_CHG_` | What changed | 25 |

- **ERR-4.3.** Two general codes have no area (CNV-2.2): `CYX_INTERNAL` and
  `CYX_NOT_YET_AVAILABLE`, defined in the Errors table of this chapter. No other code may
  lack an area.

## ERR-5 What the person sees

- **ERR-5.1.** In a panel: the state "error" of 10.5, with a title in plain words, one
  sentence of what to do, "Retry" when it can help, and the request identifier under
  "Details". The other panels keep working.
- **ERR-5.2.** For the whole screen (not signed in, maintenance, no access): one screen with
  the same four parts as ERR-5.1 and nothing else that needs what failed.
- **ERR-5.3.** While saving in the editor: the change stays on screen marked "not saved",
  with the reason; nothing typed is lost (10.8).
- **ERR-5.4.** Connection lost: one notice for the screen; requests are tried again when it
  returns, as PRF-5 allows. Figures already shown follow ERR-5.9.
- **ERR-5.5.** Texts never blame the person, never show a code as the main message, and
  never say "error" alone.
- **ERR-5.6.** Errors are announced to screen readers once, where they happen, through the
  live region of NAV-6.9, without moving focus unless the whole screen changed.
- **ERR-5.7.** One state, one text. Every text a person can read is a key of the text
  catalog (ENG-3.17), and one state has one key: the same words wherever that state is
  shown, on every screen and at every door. A text quoted in this specification is the
  English value of its key; two wordings for one state are a defect of the specification.
  The moment of the data is one key, written "Data as of" at the start of a line and "data
  as of" inside a sentence.
- **ERR-5.8.** The codes of ERR-3.5 that forbid a retry show no "Retry" and no countdown that
  ends in a retry: they show their text and, when given, the time at which asking again can
  work.
- **ERR-5.9.** While the connection is lost (ERR-5.4), figures already shown keep their "data as
  of" (SC-12).

## ERR-6 The technical side

- **ERR-6.1.** The request identifier comes from the randomness and clock ports, is in
  every answer, and joins Ceyx's log with Accipiter's (ADM-6.2).
- **ERR-6.2.** The internal detail (the place in the code, the neighbor's own code and status)
  goes only to the technical log with that identifier, in the members of ADM-6.9, under the
  rules of ADM-6.3. A neighbor's free text is never logged.
- **ERR-6.3.** In the code every failure is a typed error with a code of the registry;
  nothing stops the process on purpose outside tests (ENG-3.1, ENG-3.2).

## Errors

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_INTERNAL` | An unexpected failure | `internal` | Something failed. | CON-13.7, ERR-4.3 |
| `CYX_NOT_YET_AVAILABLE` | A function of a later version | `not_yet_available` | This function is not available in this version. | RDM-4.1, ERR-4.3 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Every code the server can emit | Is in the registry, with message, rule and a text per language | ERR-1.2, ERR-1.8 |
| 2 | A dashboard of someone else and one that does not exist | Same answer, same body | ERR-1.5 |
| 3 | One panel's query fails | That panel in error; the rest work | ERR-1.6 |
| 4 | An Accipiter error with code `EQRY-04` | `upstream` keeps it; Ceyx class `internal`; the zero metric rises | ERR-3.1, ERR-3.2 |
| 5 | A metric removed from the model | `model_changed`; the author is offered a replacement when the model declares one | ERR-3.4, EDT-5.10 |
| 6 | `too_many_requests` on a read | The interface waits the seconds given and tries again once | ERR-2.3, PRF-5 |
| 7 | An unexpected failure | `CYX_INTERNAL`, request identifier, no detail; the server keeps serving | CON-13.7 |
| 8 | Any error message | No value, name, address or secret in it; no placeholder | ERR-1.4, ERR-1.8 |
| 9 | Save fails in the editor | Change kept on screen as "not saved" | ERR-5.3 |
| 10 | An error with a screen reader | Announced once, in place | ERR-5.6 |
| 11 | A Menura refusal with `location` and two `diagnostics` | `upstream` carries both unchanged | ERR-3.1 |
| 12 | Accipiter answers `ACC_LIM_QUOTA` with 7 200 seconds | The quota text with the time; no request sent again in the next 7 200 seconds unless the person asks | ERR-3.5, ERR-5.8 |
| 13 | Accipiter answers `ACC_SES_MODEL_INCOMPATIBLE`; `ACC_JOB_PERMISSIONS_CHANGED`; `ACC_JOB_NOT_READY` | `model_changed`; `not_allowed`; no error at all | ERR-3.5 |
| 14 | Any other Accipiter error of class `conflict` | Ceyx class `internal`; never the screen of an edit conflict | ERR-3.4 |
| 15 | A publication withdrawn while a dashboard is open | Panels "not current" with the withdrawn text | ERR-3.5 |
| 16 | A code with the prefix `CYX_FOO_` in the code base | The check fails | ERR-4.2 |
| 17 | A code used by the code base that no Errors table defines | The check fails | ERR-4.1 |
| 18 | The same state shown on two screens | One key; identical text | ERR-5.7 |
| 19 | A query refused by Accipiter for the person's permissions | "Not available with your permissions"; no name | ERR-3.3 |
| 20 | `CYX_EXP_EXPIRED` after `ACC_JOB_EXPIRED` | Ceyx code, `source` accipiter, `upstream` whole | ERR-3.6 |
| 21 | The connection is lost with figures on screen | The notice; each figure keeps its "data as of" | ERR-5.9 |
| 22 | The connection is lost on a screen, then returns | One notice; requests tried again as PRF-5 allows | ERR-5.4 |

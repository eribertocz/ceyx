# 20. Errors

How every failure of Ceyx is named, delivered and shown. The contract is `ceyx.error`
(CON-13). It builds on SC-12, 10.5 (panel states) and Accipiter's error rules (ERR).

## ERR-1 Principles

- **ERR-1.1.** Every failure is an error with a code of the registry. No error without a
  code, no free-text error (CON-13.1).
- **ERR-1.2.** One registry, `reference/error-codes.md`, generated from the specification:
  each code once, with its class, its fixed English message and the rule it comes from. A
  check fails when the code emits a code outside it, when a code has no message, or when a
  code has no text in a language of the interface (CON-13.6).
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

## ERR-2 Classes

| Class | Means | HTTP | The interface |
|---|---|---|---|
| `invalid_document` | What was sent breaks a contract | 400 | Shows where; in the editor, at the field |
| `not_signed_in` | No valid session or token | 401 | Sign-in again, keeping the place (SGN-10) |
| `not_allowed` | The role, the folder or the scope does not allow it | 403 | "You cannot do this here" |
| `not_found` | Does not exist, or is someone else's | 404 | "Not found" |
| `conflict` | Someone changed it first | 409 | Shows the differences (CON-7.4) |
| `model_changed` | A metric, a field or a resource the panel names is gone | 422 | "This panel uses something that no longer exists"; authors get the replacement (10.8) |
| `limit` | Too large or too many for a limit | 422 | Says the limit and what would fit |
| `too_many_requests` | A limit of use | 429 | Waits and tries again by itself for reads |
| `timeout` | Took longer than allowed | 504 | Try again; offers to make it lighter |
| `cancelled` | Cancelled by the person or by leaving | 409 | Nothing shown |
| `unavailable` | A neighbor or storage cannot be reached | 503 | "Not available now", says which service, tries again |
| `receipt_invalid` | A result failed the checks of RCT-2 | 502 | "The result could not be verified"; never shows the data |
| `not_yet_available` | A function of a later version | 501 | Says in which version |
| `internal` | Unexpected | 500 | "Something failed", with the request identifier |

- **ERR-2.1.** Over HTTP the body is the `ceyx.error` document in the form of RFC 9457
  (`application/problem+json`), with a stable `type` per code.
- **ERR-2.2.** `retry_after_seconds` is given in `too_many_requests` and `unavailable`.

## ERR-3 Errors that come from Accipiter and Menura

- **ERR-3.1.** They keep their own code, class and request identifier in `upstream`
  (CON-13.5). Ceyx adds its class by this table, so the interface has one way to show them.

| Accipiter's class | Ceyx's class |
|---|---|
| `unauthenticated` | `not_signed_in` after one renewal was tried (SGN-5) |
| `forbidden` | `not_allowed` |
| `not_found`, `gone` | `not_found`; for a session that ended, the panel becomes "not current" |
| `invalid_query` | `model_changed` when the code says a name is unknown or not authorized; otherwise `internal`, because Ceyx's planner wrote a query Menura refused |
| `result_limit`, `too_large` | `limit` |
| `rate_limited` | `too_many_requests` |
| `cancelled`, `timeout`, `unavailable`, `conflict` | The same |
| `not_implemented` | `not_yet_available` |
| `internal`, `invalid_request` | `internal` |

- **ERR-3.2.** A query refused by Menura for a reason other than the model having changed is
  a defect of Ceyx: it is logged with both request identifiers and counted in a metric that
  must stay at zero in CI.
- **ERR-3.3.** "Not available with your permissions" (2.4) is not an error: Delivery removed
  the item before asking, and the panel says so without names.

## ERR-4 The registry by area

| Prefix | Area | Defined in |
|---|---|---|
| `CYX_CON_` | Reading a contract: unknown contract, version, field; over a limit; broken reference | 11.1 |
| `CYX_EDIT_` | Edits: unknown operation, operation failed, base changed, overlapping panels, proposal out of date | 11.3 |
| `CYX_CHECK_` | Findings of the check (each quality rule has one) | 11.3, 10.2 to 10.8 |
| `CYX_VIEW_` | View state and panel requests: not allowed by the version, panel hidden, part unknown | 11.4 |
| `CYX_LIB_` | Entries and folders: name taken, state changed, not publishable, in trash, depth | 11.6 |
| `CYX_LINK_` | Public links: not available, password wrong, too many attempts | 11.6 |
| `CYX_HOST_` | Pieces: manifest refused, file hash differs, piece not ready, message refused | 11.7 |
| `CYX_SIGN_` | Sign-in | 12 |
| `CYX_STO_` | Storage | 13 |
| `CYX_CHT_`, `CYX_PVT_`, `CYX_MAP_` | Charts, pivot and drill, maps | 14, 15, 16 |
| `CYX_RCT_` | Receipt | 17 |
| `CYX_EXP_` | Export and import | 18 |
| `CYX_ADM_` | Administration and configuration | 19 |
| `CYX_INTERNAL`, `CYX_NOT_YET_AVAILABLE` | General | 11.5 |

| Code | When | Class |
|---|---|---|
| `CYX_INTERNAL` | An unexpected failure (ERR-1.6) | `internal` |
| `CYX_NOT_YET_AVAILABLE` | A function of a later version (RDM-4.1) | `not_yet_available` |

- **ERR-4.1.** The exact codes of each area are fixed in its chapter's table; codes of the
  areas whose chapter lists none yet are fixed in the issue that implements the rule, in the
  same change that adds them to the registry (ERR-1.2). A code never exists in code alone.

## ERR-5 What the person sees

- **ERR-5.1.** In a panel: the state "error" of 10.5, with a title in plain words, one
  sentence of what to do, "Retry" when it can help, and the request identifier under
  "Details". The other panels keep working.
- **ERR-5.2.** For the whole screen (not signed in, maintenance, no access): one calm
  screen, same parts.
- **ERR-5.3.** While saving in the editor: the change stays on screen marked "not saved",
  with the reason; nothing typed is lost (10.8).
- **ERR-5.4.** Connection lost: one notice for the screen; figures already shown keep their
  "data as of" (SC-12); requests are tried again when it returns.
- **ERR-5.5.** Texts never blame the person, never show a code as the main message, and
  never say "error" alone.
- **ERR-5.6.** Errors are announced to screen readers once, where they happen, without
  stealing focus unless the whole screen changed.

## ERR-6 The technical side

- **ERR-6.1.** The request identifier comes from the randomness and clock ports, is in
  every answer, and joins Ceyx's log with Accipiter's (ADM-6.2).
- **ERR-6.2.** The internal detail (the neighbor's own message, the place in the code) goes
  only to the technical log with that identifier, under the rules of ADM-6.3.
- **ERR-6.3.** In the code every failure is a typed error with a code of the registry;
  nothing stops the process on purpose outside tests (engineering standards).

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Every code the server can emit | Is in the registry, with message and a text per language | ERR-1.2 |
| 2 | A dashboard of someone else and one that does not exist | Same answer, same body | ERR-1.5 |
| 3 | One panel's query fails | That panel in error; the rest work | ERR-1.6 |
| 4 | An Accipiter error with code `EQRY-04` | `upstream` keeps it; Ceyx class `internal`; the zero metric rises | ERR-3.1, ERR-3.2 |
| 5 | A metric removed from the model | `model_changed`; the author is offered a replacement | ERR-2, ERR-3.1 |
| 6 | `too_many_requests` on a read | The interface waits the seconds given and tries again | ERR-2 |
| 7 | An unexpected failure | `CYX_INTERNAL`, request identifier, no detail; the server keeps serving | ERR-1.6 |
| 8 | Any error message | No value, name, address or secret in it | ERR-1.4 |
| 9 | Save fails in the editor | Change kept on screen as "not saved" | ERR-5.3 |
| 10 | An error with a screen reader | Announced once, in place | ERR-5.6 |

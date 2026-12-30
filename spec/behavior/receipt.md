# 17. Receipt

How Ceyx checks, shows and hands over the receipt that Accipiter signs for every result. What
the person sees is in 10.5; the contract is `accipiter.receipt`, which Ceyx never changes.
It builds on PRI-4 (no receipt, no number), 8.4, CON-10 and Accipiter's receipt rules
(Accipiter RCP).

## RCT-1 Principles

- **RCT-1.1.** No figure without a receipt. Every value on a screen, in a text, in a detail
  window, in a print and in a file came with a receipt whose signature Ceyx verified. A
  result without a valid receipt is not shown: the panel is in error (SC-6, PRI-4).
- **RCT-1.2.** Ceyx never writes, changes or signs a receipt. It passes on the one Accipiter
  signed, byte for byte.
- **RCT-1.3.** A receipt is reachable from every figure in at most two steps (10.5), also
  on a public link and on a phone.
- **RCT-1.4.** What Ceyx computed (PRI-2) is never passed off as Accipiter's: it shows its
  formula and the receipts of the values it used.

## RCT-2 Checking

- **RCT-2.1.** Signature. The server verifies the JWS of each receipt with Accipiter's
  published keys: the algorithm Accipiter states (`EdDSA`), the key found by `kid`, the type
  `accipiter-receipt+jws` (Accipiter RCP-4.1). A key carried inside the receipt is never
  used. The key must have been in force when the receipt was delivered (Accipiter RCP-4.3,
  RCP-4.6): the receipt's `delivered_at` is not before the key's `accipiter_signs_from`,
  and is before its `accipiter_revoked_from` when the key has one. Otherwise the check fails.
  `accipiter_signs_until` does not count: while the servers of Accipiter restart with a new key
  both keys sign, and only a revocation ends one (Accipiter RCP-4.5a, RCP-6.2a).
- **RCT-2.2.** Keys are fetched from Accipiter's public address
  (`/.well-known/accipiter-receipt-keys`, no token), kept in memory and refreshed as in
  SGN-2.2, within the time limit of PRF-4; an unknown `kid` causes one refresh, at most every
  30 seconds. When the keys cannot be fetched and no kept key verifies the receipt, the
  answer is `CYX_RCT_KEYS_UNAVAILABLE`, never the data.
- **RCT-2.3.** The result is the one the receipt signs. The server recomputes the
  fingerprint of every result as it passes, in constant memory, with Accipiter's public
  algorithm (Accipiter RCP-3), and compares it with the receipt's. For a page of a set of
  pages, the page's own fingerprint (Accipiter RCP-3.7). A result whose fingerprint differs
  is not delivered; for a stream, the last part says `verified` or `failed` (CON-10.2) and
  the browser discards a failed one before drawing anything from it.
- **RCT-2.4.** The receipt must belong to the request. Its identifier equals the
  `Accipiter-Request-Id` of the response that delivered the result (Accipiter RCP-1.6,
  API-1.3): for a job or a page, the response that collected it (Accipiter JOB-3.3,
  JOB-6.5), never the identifier of the job or of the set of pages. Its session is the open
  session.
- **RCT-2.5.** A failed check of RCT-2.1 to RCT-2.4 or RCT-2.7 gives `CYX_RCT_INVALID` for
  that panel, writes an activity record and a line in the technical log with the request
  identifier. It never falls back to showing the data "without receipt".
- **RCT-2.6.** Cost of RCT-2.3. The fingerprint is computed on a bounded pool of blocking
  workers, never on the threads that serve requests; rows are hashed in parallel (the
  fingerprint does not depend on their order); interactive work uses at most half the
  cores, and export work has its own pool (EXP-6.9). The budgets are rows of PRF-1: at most
  50 ms added per query at the 95th percentile for results of at most 500 rows; above that,
  at most 60 µs per row and core and at most 6 s per million rows on the reference machine
  (PRF-2). Both are measured in CI (PRF-7). A measured cost over the budget is a need sent
  to Accipiter (RDM-5.23), never a reason to skip the check.
- **RCT-2.7.** A result in the `arrow` format does not bring its receipt. After the end
  marker of the stream the server fetches the receipt with a second call
  (`GET /v1/receipts/{request_id}`, Accipiter API-4.2). A stream without its end marker, or
  whose receipt call answers 404, is invalid (Accipiter API-4.4) and follows RCT-2.5. The
  second call is one more request of the person in Accipiter's limits; the queue of CON-9.13
  counts it.

## RCT-3 The receipt in plain words

- **RCT-3.1.** Instants are shown in the time zone of the receipt, named.
- **RCT-3.2.** A panel fed by several queries (values, totals, comparison) shows one summary
  and, under it, each receipt with its part. The summary's "data as of" is the oldest and its
  trust the weakest (CON-10).
- **RCT-3.3.** A calculated value shows: "Calculated in Ceyx", the formula in words with the
  values used, and the receipts of those values.
- **RCT-3.4.** The freshness mark of a panel (10.5) is this same information in one line;
  the two can never disagree, because they are drawn from the same fields.
- **RCT-3.5.** What the person reads, and the field of the receipt each line comes from.
  The sentences are examples of form; their texts are keys of the text catalog (ERR-5.7):

  | The person reads | From the receipt |
  |---|---|
  | "Data as of 28 Nov, 05:40" | `freshness.data_as_of`; when absent, "live data, no fixed moment" |
  | "Published 28 Nov, 06:00" | `freshness.published_at` |
  | "Calculated at 12:00; taken from memory at 12:07" | `computed_at`, `delivered_at`, `cache` |
  | "Today, for this dashboard, is 28 Nov (La Paz time)" | `reference_time`, `time_zone` |
  | Trust: "Can be repeated exactly until 5 Dec" / "with warnings" / "Cannot be repeated: live data" | `confidence`, `repeatable_until` |
  | Each warning, in a sentence | `notices` (Accipiter's closed list, Accipiter RCP-2.5; a text per code and language, CON-13.6) |
  | What each column means, with its unit when the receipt gives one | `columns` |
  | "This result reflects your access permissions." | `permissions_notice`, always shown |
  | Model and data version, identifier of the receipt | `model`, `manifest_id`, `receipt_id`, shown under "Details" |

## RCT-4 What a person can do with a receipt

- **RCT-4.1.** Download it: the signed receipt as Accipiter gave it, plus a page that says
  how anyone verifies it without Ceyx (Accipiter RCP-6.3).
- **RCT-4.2.** "Still valid?" asks Accipiter to verify it online (Accipiter RCP-6.2) and
  shows whether what backs it is still in force: data or model withdrawn, repeat no longer
  possible.
- **RCT-4.3.** Compare two receipts (10.5): Ceyx asks Accipiter's comparison (Accipiter
  RCP-6.7) and shows what differs: question, model, data, "today", time zone, engine,
  permissions (said only as "your permissions differ"). Only two receipts of the person's
  own requests can be compared. A receipt of someone else (for example one opened from a
  file) answers `CYX_RCT_NOT_FOUND`, the same as one that does not exist; Ceyx never asks
  for the scope `accipiter:audit`.
- **RCT-4.4.** The dashboard receipt is one download per Accipiter session the dashboard
  used. It holds Accipiter's signed session summary (Accipiter RCP-6.8), which lists the
  identifiers and fingerprints of all of the person's own receipts of that session and what
  the session pinned, and, beside it, the signed receipts Ceyx still holds in the open
  window. The summary covers the whole session, also the lists of filter values, blocks
  asked ahead and exports made in it; the page of RCT-4.1 says so. A session opened after a
  renewal, and the session of "then" of "What changed", each have their own summary.
  Accipiter gives the summary only while the session lives: after its end the action
  answers `CYX_RCT_SUMMARY_UNAVAILABLE`, and each receipt stays reachable on its own
  (RCT-5.1). This is the only definition of the dashboard receipt; DSH-8.2 and the glossary
  cite it.
- **RCT-4.5.** Copy a figure with its source: the value, its unit, "data as of" and the
  receipt identifier, as text, in the two clipboard forms of DSG-4.6.
- **RCT-4.6.** A print (LAY-2) shows, at the foot of each panel, "data as of" and the
  receipt identifier.

## RCT-5 Where receipts live

- **RCT-5.1.** Ceyx does not store receipts or results (PRI-14): they live in the memory of
  the open window, with the result. Accipiter keeps every receipt (Accipiter RCP-5.1), and a
  person retrieves their own by identifier (Accipiter RCP-6.1).
- **RCT-5.2.** The activity log keeps receipt identifiers only for exports (CON-15.2) and
  for a failed check (RCT-2.5).
- **RCT-5.3.** An exported file carries its receipts (CON-11.4). Where each format puts
  them, and under which metadata key, is fixed once, in EXP-3.5, EXP-4.4 and EXP-5.2.

## Errors

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_RCT_INVALID` | Signature, key window, fingerprint, request or session of a receipt does not hold, or an Arrow result has no receipt | `receipt_invalid` | The result could not be verified against its receipt. | RCT-2.5 |
| `CYX_RCT_KEYS_UNAVAILABLE` | Accipiter's keys cannot be fetched and no kept key verifies the receipt | `unavailable` | The keys that verify receipts are not available. | RCT-2.2 |
| `CYX_RCT_NOT_FOUND` | A receipt asked by identifier does not exist or is someone else's | `not_found` | Receipt not found. | RCT-4.3, RCT-5.1 |
| `CYX_RCT_SUMMARY_UNAVAILABLE` | The dashboard receipt is asked after its Accipiter session ended | `not_found` | The receipt of the dashboard is no longer available. | RCT-4.4 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A result whose receipt has a wrong signature | Panel in error; nothing drawn; activity record | RCT-2.1, RCT-2.5 |
| 2 | A result with one value changed on the way | Fingerprint differs; not delivered | RCT-2.3 |
| 3 | A stream altered after its first part was sent | Last part `failed`; the browser draws nothing | RCT-2.3 |
| 4 | A valid receipt of another request | Refused | RCT-2.4 |
| 5 | A receipt signed with a new key | One refresh of keys; accepted | RCT-2.2 |
| 6 | A panel with values, totals and comparison | Summary with the oldest "data as of"; three receipts listed | RCT-3.2 |
| 7 | A percentage difference | "Calculated in Ceyx", formula, two receipts | RCT-3.3 |
| 8 | A result from live tables | "Cannot be repeated: live data" | RCT-3.5 |
| 9 | Downloaded receipt verified with a standard tool | Valid | RCT-4.1 |
| 10 | "Still valid?" after the data was withdrawn | Says the data was withdrawn | RCT-4.2 |
| 11 | Same result in JSON and in Arrow | Same fingerprint computed by Ceyx | RCT-2.3 |
| 12 | Storage of Ceyx after a day of use | No receipt and no result in it | RCT-5.1 |
| 13 | A receipt whose `delivered_at` is after the key's `accipiter_revoked_from`; another before the key's `accipiter_signs_from` | Both `CYX_RCT_INVALID` | RCT-2.1 |
| 14 | An Arrow stream ends well; the receipt call answers 404 | `CYX_RCT_INVALID`; nothing drawn | RCT-2.7 |
| 15 | An Arrow stream ends well | Exactly one receipt call; its identifier is the stream's `Accipiter-Request-Id` | RCT-2.7, RCT-2.4 |
| 16 | A page of a set of pages whose receipt names the identifier of the set | Refused | RCT-2.4 |
| 17 | Keys cannot be fetched at start and none is kept | `CYX_RCT_KEYS_UNAVAILABLE`; no figure shown | RCT-2.2 |
| 18 | Keys cannot be fetched; a kept key verifies the receipt | Accepted | RCT-2.2 |
| 19 | Results of 500 and of 1 000 000 rows on the reference machine | Within the budgets | RCT-2.6 |
| 20 | Two of the person's own receipts, a filter apart | The comparison says the question differs | RCT-4.3 |
| 21 | Comparison with a receipt of another person | `CYX_RCT_NOT_FOUND`, same body as an unknown one | RCT-4.3 |
| 22 | Dashboard receipt after a renewal of the session | Two summaries, one per session; each signed by Accipiter | RCT-4.4 |
| 23 | Dashboard receipt after the session ended | `CYX_RCT_SUMMARY_UNAVAILABLE`; single receipts still download | RCT-4.4 |
| 24 | Copy a negative figure with its source | Value, unit, "data as of" and identifier; both clipboard forms | RCT-4.5 |
| 25 | Print of a tab with three panels | Each panel foot has "data as of" and its receipt identifier | RCT-4.6 |
| 26 | A failed check | The activity record names the receipt identifier and no value | RCT-5.2 |
| 27 | A receipt whose `delivered_at` is after the `accipiter_signs_until` of its key, which is not revoked | Accepted | RCT-2.1 |

## To verify

- The fingerprint algorithm written in Ceyx must give Accipiter's result on Accipiter's own
  published test cases (RDM-5.10); if Accipiter publishes it as a library, Ceyx uses that
  instead.
- By measurement before 0.5.0 ends: the cost per row of RCT-2.6 on the reference machine
  (RDM-5.23).

# 17. Receipt (level 3, approved 2026-12-09 under D-26)

How Ceyx checks, shows and hands over the receipt that Accipiter signs for every result. What
the person sees is in 10.5; the contract is `accipiter.receipt`, which Ceyx never changes.
It builds on PRI (no number without a receipt), 8.4, CON-10 and Accipiter's receipt rules
(RCP).

## RCT-1 Principles

- **RCT-1.1.** No figure without a receipt. Every value on a screen, in a text, in a detail
  window, in a print and in a file came with a receipt whose signature Ceyx verified. A
  result without a valid receipt is not shown: the panel is in error (SC, 8.4).
- **RCT-1.2.** Ceyx never writes, changes or signs a receipt. It passes on the one Accipiter
  signed, byte for byte.
- **RCT-1.3.** A receipt is reachable from every figure in at most two steps (10.5), also
  on a public link and on a phone.
- **RCT-1.4.** What Ceyx computed (PRI-2) is never passed off as Accipiter's: it shows its
  formula and the receipts of the values it used.

## RCT-2 Checking

- **RCT-2.1.** Signature. The server verifies the JWS of each receipt with Accipiter's
  published keys: the algorithm Accipiter states (`EdDSA`), the key found by `kid`, the type
  `accipiter-receipt+jws`. A key carried inside the receipt is never used.
- **RCT-2.2.** Keys are fetched from Accipiter's public address, kept and refreshed as in
  SGN-2.2; an unknown `kid` causes one refresh, at most every 30 seconds.
- **RCT-2.3.** The result is the one the receipt signs. This closes the point left open in
  8.4: the server recomputes the fingerprint of every result as it passes, in constant
  memory, with Accipiter's public algorithm (RCP-3), and compares it with the receipt's. For
  a page, the page's fingerprint. A result whose fingerprint differs is not delivered; for a
  stream, the last part says "verified" or "failed" and the browser discards a failed one
  before drawing anything from it.
- **RCT-2.4.** The receipt must belong to the request: its identifier is the request's
  (RCP-1.6) and its session is the open session.
- **RCT-2.5.** A failed check of RCT-2.1 to RCT-2.4 gives `CYX_RCT_INVALID` for that panel,
  writes an activity record and a line in the technical log with the request identifier. It
  never falls back to showing the data "without receipt".
- **RCT-2.6.** The cost of RCT-2.3 is inside the speed target of the scope (under 50 ms
  added per query at the 95th percentile) and is measured in CI; for very large streams it
  is measured per million rows.

## RCT-3 The receipt in plain words

| The person reads | From the receipt |
|---|---|
| "Data as of 28 Nov, 05:40" | `freshness.data_as_of`; when absent, "live data, no fixed moment" |
| "Published 28 Nov, 06:00" | `freshness.published_at` |
| "Calculated at 12:00; taken from memory at 12:07" | `computed_at`, `delivered_at`, `cache` |
| "Today, for this dashboard, is 28 Nov (La Paz time)" | `reference_time`, `time_zone` |
| Trust: "Can be repeated exactly until 5 Dec" / "with warnings" / "Cannot be repeated: live data" | `confidence`, `repeatable_until` |
| Each warning, in a sentence | `notices` (Accipiter's closed list; a text per code and language, CON-13.6) |
| What each column means, with its unit | `columns` |
| "This result reflects your access permissions." | `permissions_notice`, always shown |
| Model and data version, identifier of the receipt | `model`, `manifest_id`, `receipt_id`, shown under "Details" |

- **RCT-3.1.** Instants are shown in the time zone of the receipt, named.
- **RCT-3.2.** A panel fed by several queries (values, totals, comparison) shows one summary
  and, under it, each receipt with its part. The summary's "data as of" is the oldest and its
  trust the weakest (CON-10.1).
- **RCT-3.3.** A calculated value shows: "Calculated in Ceyx", the formula in words with the
  values used, and the receipts of those values.
- **RCT-3.4.** The freshness mark of a panel (10.5) is this same information in one line;
  the two can never disagree, because they are drawn from the same fields.

## RCT-4 What a person can do with a receipt

- **RCT-4.1.** Download it: the signed receipt as Accipiter gave it, plus a page that says
  how anyone verifies it without Ceyx (RCP-6.3).
- **RCT-4.2.** "Still valid?" asks Accipiter to verify it online (RCP-6.2) and shows whether
  what backs it is still in force: data or model withdrawn, repeat no longer possible.
- **RCT-4.3.** Compare two receipts (10.5): Ceyx asks Accipiter's comparison (RCP-6.7) and
  shows what differs: question, model, data, "today", time zone, engine, permissions (said
  only as "your permissions differ").
- **RCT-4.4.** Receipt of the dashboard: Accipiter's signed summary of the session (RCP-6.8)
  with every receipt of what the person saw, as one file; also what a print carries.
- **RCT-4.5.** Copy a figure with its source: the value, its unit, "data as of" and the
  receipt identifier, as text.
- **RCT-4.6.** A print shows, at the foot of each panel, "data as of" and the receipt
  identifier.

## RCT-5 Where receipts live

- **RCT-5.1.** Ceyx does not store receipts or results (PRI-14): they live in the memory of
  the open tab, with the result. Accipiter keeps every receipt (RCP-5.1), and a person
  retrieves their own by identifier (RCP-6.1).
- **RCT-5.2.** The activity log keeps receipt identifiers only for exports (CON-15.2).
- **RCT-5.3.** An exported file carries its receipts (CON-11.4): in Parquet, in the file's
  metadata under the key `accipiter.receipt` (RCP-7.1).

## Errors

| Code | When | Class |
|---|---|---|
| `CYX_RCT_INVALID` | Signature, fingerprint, request or session of a receipt does not hold (RCT-2) | `receipt_invalid` |
| `CYX_RCT_KEYS_UNAVAILABLE` | Accipiter's keys cannot be fetched and none kept is valid | `unavailable` |
| `CYX_RCT_NOT_FOUND` | A receipt asked by identifier does not exist or is someone else's | `not_found` |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A result whose receipt has a wrong signature | Panel in error; nothing drawn; activity record | RCT-2.1, RCT-2.5 |
| 2 | A result with one value changed on the way | Fingerprint differs; not delivered | RCT-2.3 |
| 3 | A stream altered after its first part was sent | Last part "failed"; the browser draws nothing | RCT-2.3 |
| 4 | A valid receipt of another request | Refused | RCT-2.4 |
| 5 | A receipt signed with a new key | One refresh of keys; accepted | RCT-2.2 |
| 6 | A panel with values, totals and comparison | Summary with the oldest "data as of"; three receipts listed | RCT-3.2 |
| 7 | A percentage difference | "Calculated in Ceyx", formula, two receipts | RCT-3.3 |
| 8 | A result from live tables | "Cannot be repeated: live data" | RCT-3 |
| 9 | Downloaded receipt verified with a standard tool | Valid | RCT-4.1 |
| 10 | "Still valid?" after the data was withdrawn | Says the data was withdrawn | RCT-4.2 |
| 11 | Same result in JSON and in Arrow | Same fingerprint computed by Ceyx | RCT-2.3 |
| 12 | Storage of Ceyx after a day of use | No receipt and no result in it | RCT-5.1 |

## To verify

- The metadata field for the receipt in Parquet and Arrow files is still open in Accipiter
  (RCP-7.3); Ceyx follows what Accipiter fixes.
- The fingerprint algorithm written in Ceyx must give Accipiter's result on Accipiter's own
  published test cases; if Accipiter publishes it as a library, Ceyx uses that instead.

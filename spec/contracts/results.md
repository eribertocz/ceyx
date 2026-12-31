# 11.4 Viewing (continued): panel result, export request

The answer to a panel request and the request for an export. This file continues
[`viewing.md`](viewing.md); the split keeps both under the size limit of a file.

## CON-10 `ceyx.panel_result`

- **CON-10.1.** One answer per ask. It is shown only after the server verified every receipt
  in it and that each result is the one its receipt signs (RCT-2); a result that fails becomes
  an error (`CYX_RCT_INVALID`).
- **CON-10.2.** Two carriers (CON-32). An answer whose queries the planner bounded by construction
  (a limit in the query, a single total, a count) below the thresholds of PRF-3.15 is asked of
  Accipiter in `json` and travels as one JSON document. Every other answer is asked in `arrow`
  and travels as an Arrow stream passed on from Accipiter without being rebuilt: first the
  fields of CON-10.7 known before the rows (`head`); then the rows; the last part (`tail`)
  carries `receipts`, the freshness fields, `calculated`, `timing` and the verdict of RCT-2.3,
  `verified` or `failed`. For an Arrow result the server reads the receipt with a second call
  after the end marker (RCT-2.7; Accipiter API-4.2), which counts in the queue of CON-9.13.
  The browser draws nothing from a stream before `verified`, and drops a failed one. The
  server's memory does not grow with the size of a result (PRF-3). The planner never asks
  `json` for a result that could exceed Accipiter's `json` cap (10 000 rows, Accipiter
  REC-2.8); `ACC_REC_RESULT_FORMAT_TOO_LARGE` is therefore a defect of Ceyx, counted like
  ERR-3.2, and the query is asked once more in `arrow`.
- **CON-10.3.** A result is never stored and never logged, by the server or by the browser
  beyond the memory of the open window (PRI-14). Every answer forbids keeping it
  (`Cache-Control: no-store`, CON-29.7).
- **CON-10.4.** `no_results` and `waiting_for_filter` are states, not errors: the first
  carries its receipt (the query ran and found nothing), the second no receipt (nothing ran)
  and `waiting_for` (the `id` of each required filter without a value).
- **CON-10.5.** The answer never carries the query, the SQL, physical names or anything of
  another person.
- **CON-10.6.** A calculated value (PRI-2) is computed only by the Ceyx server, never by the
  browser, from the exact decimals of `rows`; division follows the exact-decimal rule of
  ENG-4.5 (scale, rounding, zero and negative base; KPI-1.3). A value not computed carries its
  reason: `no_basis`, `negative_base` or `overflow`. The same rows give the same
  calculated values on every platform, on screen and in exports alike.
- **CON-10.7.** The fields of `ceyx.panel_result`:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract`, `contract_version` | string | Yes | `ceyx.panel_result` |
| `ask`, `panel` (or `filter`), `part`, `sequence` | as asked | Yes | What it answers |
| `state` | enum | Yes | CON-10.8 |
| `columns` | array | With rows | Each: `name`; `item` (the item of the panel it answers: place and position); `type`, `nullable` and the parameters of the type (`bits`, `signed`, `precision`, `scale`, `with_time_zone`, `element`), unchanged from the column of Accipiter's result (Accipiter `contracts/result.md`); `label` (that of the item in the catalog of the person, in the language of their interface, DSG-9.4; the `reference` of the item when the catalog gives none); `unit` (from the catalog, absent when the model gives none). The model gives no format: decimals shown come from `scale` and DSG-4.5 |
| `rows` | array of arrays, or Arrow | With rows | The values exactly as Accipiter writes them (decimals as strings, CON-1.27); never rounded, converted or reordered by the server |
| `parts` | array | No | The other queries of a card, each with its own columns and rows (CON-10.19) |
| `calculated` | array | No | CON-10.11 |
| `receipts` | array | Yes, except `waiting_for_filter`, `not_current`, `error` | One per query that fed the answer: `role` (`values`, `totals`, `comparison`, `reference`, `series_limit`, `axis_periods`, `headers`, `count`, `members`, `has_data`, `then`, `trend`, `secondary`, `ranking`), `receipt` (the signed receipt as Accipiter gave it) and `id` (the `Accipiter-Request-Id` of the response that delivered the result) |
| `data_as_of`, `confidence`, `notices` | instant; enum; array | With receipts | Taken from the receipts: the oldest `data_as_of`, the weakest `confidence`, the union of `notices` (`live_tables`, `past_session`…), unchanged from Accipiter's values |
| `partial` | array | With `partial` | Which of the panel's queries have not answered or failed: `role`, the `item` it would answer when the role has several, and a `ceyx.error`. Every query that did answer is complete: `partial` never means rows cut by a limit (PRI-1) |
| `more` | object | For `headers`, `block`, `members` | `remain` (boolean), `after` (the cursor of the next answer, CON-31; absent for `members`), and `total` only when a query delivered it |
| `members` | array | For `members` | Each: `value` (a value of Accipiter, CON-1.27, of the only column of `columns`), `label`, `has_data` (only when asked) |
| `waiting_for` | array of ids | With `waiting_for_filter` | CON-10.4 |
| `not_current` | object | With `not_current` | `reason`: `publication_gone`, `model_changed` or `past_only` (CON-10.9) |
| `error` | `ceyx.error` | With `error` | — |
| `fallback` | object | No | When the panel must be shown as another type or as its table (CHT-3.3, CHT-6), or without its calculated columns (CON-10.10): `type`, `reason` and, for `over_limit`, `count` and `limit`. `reason` is one of the closed list of CHT-3.4 (`over_limit`, `too_many_parts`, `negative_values`, `not_parts_of_whole`, `cut_by_limit`), or `too_many_rows_to_calculate` (CON-10.10) |
| `then` | object | With `compare_to` | CON-10.12 |
| `timing` | object | Yes | `ceyx_ms` (time in the Ceyx server), `waited_ms` (Ceyx's measured wait for Accipiter, queue included: Accipiter gives no timing to a person), and per receipt whether it came from Accipiter's cache (the receipt's `cache`) |

- **CON-10.8.** The states of an answer, with one meaning each (DSH-6 shows them; "first
  load" and "updating" are the browser's and never travel):

| `state` | Means | Carries |
|---|---|---|
| `ready` | Every query answered and verified | Rows, receipts |
| `no_results` | The queries ran and found nothing | Receipts, no rows |
| `waiting_for_filter` | A required filter has no value; nothing ran | `waiting_for` |
| `partial` | Some queries of the panel answered, each complete; others failed or are missing | Rows, receipts, `partial` |
| `not_current` | The opening can no longer be answered at its own moment (CON-9.15); nothing ran | `not_current` |
| `error` | Nothing can be shown | `error` |

- **CON-10.9.** "Not current" has one meaning, that of DSH-6: the panel shows data of an
  older moment than the dashboard's. The server answers `not_current` only in the case of
  CON-9.15; the browser then keeps the figures it holds, marked with their own "data as of",
  and offers to update everything (DSH-7.4). The browser sets the same mark by itself on a
  panel it still holds from before an "update all" (DSH-7.6). A newer publication
  (`data_published`, CON-14.9) never marks a panel "not current": it raises the new data
  notice (DSH-7.5).
- **CON-10.10.** Calculated columns and pairings (CON-10.11, CON-10.12) are made only on
  results within the bound of PRF-3.4 (10 000 rows), held whole. Above
  that the answer carries the values without them and says so in `fallback`
  (`reason`: `too_many_rows_to_calculate`). Rank is computed only over a complete set: all
  the members of the query, no top N.
- **CON-10.11.** Each item of `calculated` has `name`, `kind` (`difference`,
  `percentage_difference`, `percentage_of`, `rank`), `of` (the columns used, in order; for a
  pair, the column of now and of then), `label` and `values`: one decimal string per row, or
  `no_basis` where the base is zero or absent (KPI-1.3). The interface marks them "calculated
  in Ceyx" with the formula of their `kind`. A calculated column is never an order key.
- **CON-10.12.** `then` ("What changed", CHG) has `status`, and with `paired` also `rows`
  (same columns), `receipts`, `data_as_of`, `publication` and `pairs`:

| `status` | Means |
|---|---|
| `paired` | Both moments answered. `pairs` lists each member found in either, in the order of `rows` and then the members only in `then`: `now` and `then` (row positions, one may be absent) and `status` (`both`, `new`, `gone`) |
| `same_publication` | Then and now are the same publication: nothing was asked ("no new data since your last visit") |
| `no_earlier_visit` | The person has no visit before this one (CON-19.7) |
| `not_kept` | Accipiter no longer keeps the data of then, or cannot open it (CHG-1.7) |
| `model_incompatible` | Today's model cannot read the data of then (`ACC_SES_MODEL_INCOMPATIBLE`) |

  The differences of each pair are items of `calculated` (CON-10.11). Both sides use the date
  windows resolved in the current session.
- **CON-10.13.** Errors of Accipiter inside an answer keep their code (CON-13.5). By code:
  `ACC_SES_PUBLICATION_WITHDRAWN`, `ACC_SES_MODEL_WITHDRAWN`, `ACC_SES_PINNED_STATE_GONE` and
  `ACC_SES_EXPIRED` lead to CON-9.15; `ACC_JOB_PERMISSIONS_CHANGED` gives class `not_allowed`
  and the whole table is asked again; the rest follow ERR-3.
- **CON-10.14.** Limits of a JSON answer: the thresholds of PRF-3.15, and 200 columns. A
  result the browser must hold whole before `verified` is bounded by PRF-3; over the bound the
  answer is a `fallback` to the paged table, never a part of the rows.
- **CON-10.15.** The exact forms of the fields of CON-10.7 (CON-1.23). The head and the tail of
  an Arrow answer (CON-10.2) hold the same fields with the same forms.

| Field | Type | Required | Detail |
|---|---|---|---|
| `ask` | text(64) | Yes | The `ask` of the request, at least 1 character |
| `panel`, `filter` | id | Exactly one | `filter` exactly when `part` is `members` |
| `part` | enum | Yes | As asked: `values`, `totals`, `headers`, `block`, `level`, `count`, `members`, `detail_window` |
| `sequence` | integer 0..2^53 − 1 | Yes | As asked |
| `columns` | list ≤ 200 | With rows | Each: `name` text(200), at least 1 character; `item` (`place` text(64) and `position` integer 0..199, the place of the panel and the position in it); `type` (enum `boolean`, `integer`, `decimal`, `float`, `text`, `binary`, `uuid`, `date`, `time`, `timestamp`, `interval`, `list`); `nullable` boolean; the parameters of the type, required with their type and absent with any other: `bits` integer 1..256 and `signed` boolean (`integer`), `precision` integer 1..76 and `scale` integer 0..76 (`decimal`), `bits` (`float`), `precision` enum `s`, `ms`, `us`, `ns` and `with_time_zone` boolean (`timestamp`), `element` (`list`: a type of the same form without `name`, `item`, `nullable`, `label` and `unit`); `label` text(2000); `unit` text(200), optional |
| `rows` | list ≤ 10 000 of lists ≤ 200 | With rows | Each cell a value of Accipiter (CON-1.27); each row has one cell per column, checked by the reader of this contract |
| `parts` | list of 1 to 10 | No | Each, all required: `role` (`comparison`, `reference`, `trend`, `secondary` or `ranking`); `receipt` (integer 0..10, the position of its receipt in `receipts`); `columns`, 1 to 200, and `rows`, at most 1 000, with the forms above |
| `calculated` | list ≤ 200 | No | Each: `name` text(200); `kind`; `of`, a list of 1 or 2 column names; `label` text(500); `values`, a list ≤ 10 000, one per row, each exactly one of `value` (decimal) and `not_computed` (enum `no_basis`, `negative_base`, `overflow`) |
| `receipts` | list of 1 to 11 | With receipts | Each: `role` (enum of CON-10.7); `receipt` text(1 048 576), the JWS exactly as Accipiter gave it (RCT-1.2); `id` text(64), the `Accipiter-Request-Id`; `from_cache` boolean, the receipt's `cache` (the per-receipt part of `timing`) |
| `data_as_of` | instant | No | Absent when a receipt has none (live data) |
| `confidence` | enum | With receipts | `verifiable`, `verifiable_with_warnings`, `not_reproducible` (Accipiter RCP-2.4) |
| `notices` | list ≤ 4 of enum | With receipts | `data_stale`, `engine_untested_version`, `past_session`, `live_tables` (Accipiter RCP-2.5) |
| `partial` | list of 1 to 11 | With `partial` | Each: `role` and `error` (a `ceyx.error`), and `item` with the form of that of `columns`, optional |
| `more` | object | No | `remain` boolean; `after` text(2000), optional; `total` integer 0..2^53 − 1, optional |
| `members` | list ≤ 1 000 | No | Each: `value` (a value of Accipiter); `label` text(2000); `has_data` boolean, optional |
| `waiting_for` | list of 1 to 50 ids | With `waiting_for_filter` | — |
| `not_current` | object | With `not_current` | `reason`, enum of CON-10.7 |
| `error` | `ceyx.error` | With `error` | — |
| `fallback` | object | No | `type` (a panel type, CON-3.1), `reason` (enum of CON-10.7), and `count` and `limit` (integers 0..2^53 − 1) exactly when `reason` is `over_limit` |
| `then` | object | No | `status` (enum of CON-10.12); with `paired`, and only then, `rows`, `receipts`, `confidence`, `notices`, `publication` text(200) and `pairs`, and `data_as_of` when known; each pair has `status` and `now` and `then` (integers 0..9 999): both with `both`, only `now` with `new`, only `then` with `gone` |
| `timing` | object | Yes | `ceyx_ms` and `waited_ms`, integers 0..86 400 000 |

  By `state`: `ready` requires `columns`, `rows`, `receipts`, `confidence`, `notices` and has no
  `partial`, `waiting_for`, `not_current`, `error`; `no_results` requires the three receipt
  fields and has no `rows` nor `parts`; `partial` requires those of `ready` and `partial`;
  `waiting_for_filter`, `not_current` and `error` require their own field and have none of the
  others but `timing`. Any other combination is `CYX_CON_FIELD_MISSING` at the missing field or
  `CYX_CON_VALUE_INVALID` at the field present.

- **CON-10.16.** **The `head` of an Arrow answer** (CON-32.2) has `contract`, `contract_version`, `ask`,
  `panel` or `filter`, `part`, `sequence` and `columns`, all required, and no other member. Its
  columns come from the start of the stream and from the catalog, so the `head` leaves before the
  first row and waits for no receipt. `members` (at most 1 000 values) never travels as Arrow.
- **CON-10.17.** **Its `tail`** has `verdict`, and by it:

| `verdict` | Required | Optional | Never |
|---|---|---|---|
| `verified` | `state` (`ready`, `no_results` or `partial`), `receipts`, `confidence`, `notices`, `timing` | `data_as_of`, `calculated`, `fallback`, `more`, `then`; `partial` exactly with the state `partial` | `error` |
| `failed`: a receipt that does not verify, or any failure after the `head` | `error` (a whole `ceyx.error`), `timing` | None | Every other: no receipt travels beside a refused result |

- **CON-10.18.** **A JSON payload longer than a frame.** The payload of a `result`, a `head` or a `tail` of 1 MiB
  or more goes in several frames of that kind and `ask`, in order: each is of exactly 1 MiB but the
  last, which is shorter, and empty when nothing is left. The whole is at most 16 MiB; one byte more
  is a wrong length (CON-32.4). An answer is complete with its last frame. No other frame, of any ask or
  kind, goes between those of one payload, so the browser holds one such payload at a time.
- **CON-10.19.** **The answer of a card.** A card asks several queries (KPI-1.25) and has one
  answer, in JSON. `columns` and `rows` are those of the value. Every other query is one of `parts`,
  exactly as Accipiter gave it: nothing is joined, reordered or filled with empty cells, so "no
  value" stays distinct from "no row" (KPI-1.7). The parts go in this order: the comparisons, the
  target (`reference`), the trend, the secondary values and the ranking, each kind in the order of
  its place; the `item` of its columns says which it is, by the place of CON-3.21, or by
  `comparisons` and the position in it, the target too (with several metrics, one column each, in
  their order). A metric of another period needs its dates in the query (Menura CTX-3.1): the value
  has then one more column, with the `item` `date_range`, which no card draws. Two parts, or a part
  and the value, that one query answers name the same receipt, whose `role` is that of the first of
  them, the value before all. The names of the columns are different in the whole answer, so `of` in
  `calculated` may name a column of a part: it has one of its `values` per row of the value, made
  with the only row of the part or, in a card repeated per member, with the row of the same member,
  and `no_basis` when there is none. A part that failed is in `partial` and not in `parts`; when the
  value failed the whole answer is `error`. It is `no_results` when no query found a row, and then
  it has no `parts`; with a row in any it is `ready` or `partial`, and the `rows` of the others are
  `[]`. Only `values` of a `kpi` has `parts`.

## CON-11 `ceyx.export_request`

- **CON-11.1.** An export is "what I see, as a file": a panel or a tab, with a view state,
  in a format. It is asked by naming things, like a panel request, follows the same refusals
  (CON-9.6) and needs `export` (ROL-2.5; on a public link, `allow_export`).
- **CON-11.2.** The server runs the plan again in the same opening (CON-9.10), so the file has
  the figures of the screen: same publication, same "today". When the session ended, CON-9.15
  applies: on the same publication the export proceeds; otherwise it is refused with
  `CYX_EXP_NOT_CURRENT` and the person updates first. With `has_live_tables` the file may
  differ from the screen; the export says so before it starts and in the file's first lines.
- **CON-11.3.** Never cut. An export that would exceed a limit of the format or of Accipiter
  is refused with the limit and what would fit (`CYX_EXP_TOO_LARGE`); a shortened file is
  never delivered. An export is long when its result exceeds what one interactive answer of
  the person's lane allows (rows, bytes or time, from capabilities, CON-12.11). A long export
  runs as a background job of Accipiter (EXP-6.3) and needs the functions `background` or
  `export` in the person's capabilities; without them it is refused with the limit.
- **CON-11.4.** Every file carries its receipts (EXP-5, RCT-5.3): in Excel, a sheet; in CSV, a
  receipt file as the last member of the same archive; in Parquet, in the file's metadata. A
  file that is the unchanged result of one query carries Accipiter's receipt under
  Accipiter's key; any other file carries its receipts under `ceyx.receipts` and says "verify
  by receipt identifier". Totals are written as values, never as formulas.
- **CON-11.5.** The server stores nothing: CSV and Parquet are streamed; Excel is built in
  memory under the cap of EXP-4 and refused above it, with CSV or Parquet offered. No
  temporary file is ever written (PRI-14). The file name follows EXP-6.5.
- **CON-11.6.** The fields of `ceyx.export_request`:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract`, `contract_version` | string | Yes | `ceyx.export_request` |
| `open`, `dashboard`, `version` or `draft`, `view`, `screen` | as CON-9.8 | Yes | — |
| `what` | object | Yes | Exactly one of `panel` (an `id`) and `tab` (an `id`; `xlsx` only: one sheet per panel with data; in another format `CYX_EXP_FORMAT` at `tab`) |
| `format` | enum | Yes | `csv`, `xlsx` or `parquet` (another is `CYX_EXP_FORMAT`); the ones allowed are in capabilities |
| `options` | object | No | CON-11.7 |
| `compare_to` | object | No | As CON-9.8: the file then has the columns of now, of then and their differences (CHG-1.9) |
| `key` | string | No | 1 to 64 characters. The same `key` from the same caller within 24 hours answers the first export again instead of starting another |

- **CON-11.7.** The options. An option the format does not take is refused with
  `CYX_EXP_FORMAT` at that option; a value out of its range has its finding of CON-1. The
  schema is `contracts/schemas/ceyx.export_request.schema.json`, one form per `format`:

| Option | Type | Default | Formats | Detail |
|---|---|---|---|---|
| `structure` | `kept` or `flat` | `kept` in `xlsx`, `flat` elsewhere | `xlsx` | A pivot table with its headers and totals, or one row per combination (PVT-7) |
| `level` | integer 1 to 12 | As on screen | all | How deep a pivot table or a drill is written (PVT-7.2) |
| `all_categories` | boolean | `true` | all | `true`: every member, without the display cap of CHT-6. `false`: only the members on screen. The author's `limit` is part of the question and always applies (EXP-2.2) |
| `calculated` | boolean | `true` | all | Whether columns calculated in Ceyx are written. With `false` and one query, the file is the unchanged result (CON-11.4) |
| `names` | language tag | The person's language | all | Language of column names |
| `formats` | locale, a language tag (CON-1.12) | The person's `formats` (DSG-4.5) | `xlsx` | Number and date formats of the cells. CSV and Parquet are never localized |
| `byte_order_mark` | boolean | `false` | `csv` | Writes U+FEFF first (EXP-3) |
| `separator` | `comma` or `semicolon` | `comma` | `csv` | `semicolon` also writes a decimal comma; the choice is recorded in the receipt file |

- **CON-11.8.** The answer. A short export answers a one-use download address (CON-34). A long
  one answers `export` (an identifier) and `state` `running`; the server that took it follows
  Accipiter's job (Accipiter JOB-2.5) while the person's session lives, and `export_ready` or
  `export_failed` (CON-14.9) tells the outcome. The result can be collected only by the same
  person, with a live session, until Accipiter drops it (24 hours [Default of Accipiter],
  Accipiter JOB-3.4); after that, `CYX_EXP_EXPIRED`. Running and waiting exports per person
  follow EXP-6.9; more wait in order and the answer says `state` `waiting`.
- **CON-11.9.** Limits of an export request (constants): 256 KiB; the view state as CON-8.18.

## Errors

The codes of exports are those of EXP (`CYX_EXP_NOT_ALLOWED`, `CYX_EXP_TOO_LARGE`,
`CYX_EXP_FORMAT`, `CYX_EXP_FAILED`); a result uses the codes of RCT. This chapter adds:

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_EXP_NOT_CURRENT` | An export is asked on an opening that can no longer be answered at its own moment | `conflict` | The data on screen is no longer current. Update and export again. | CON-11.2 |
| `CYX_EXP_BACKGROUND_NOT_ALLOWED` | A long export for a person whose Accipiter functions lack `background` and `export` | `limit` | This export is too large to run now. | CON-11.3 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A result whose fingerprint differs from its receipt | The answer is `error` with `CYX_RCT_INVALID`; no row reaches the browser's drawing | CON-10.1 |
| 2 | A KPI card (single values) and a table of 50 000 rows | The first travels as JSON, the second as Arrow with `head` and `tail` | CON-10.2 |
| 3 | An Arrow result whose receipt read answers 404 | `CYX_RCT_INVALID`; the stream is dropped | CON-10.2 |
| 4 | An Arrow stream cut before its end marker | No `verified`; the browser draws nothing | CON-10.2 |
| 5 | A query that ran and found nothing; a required filter without value | `no_results` with a receipt; `waiting_for_filter` with `waiting_for` and no receipt | CON-10.4 |
| 6 | A panel of three queries where the comparison fails | `partial`; values complete; `partial` names `comparison` with its error | CON-10.8 |
| 7 | Any answer | No query text, SQL or physical name in it | CON-10.5 |
| 8 | Percentage difference with base 0; with a third as result | `no_basis`; scale and rounding of the exact-decimal rule, equal on four platforms | CON-10.6, CON-10.11 |
| 9 | A result of 10 001 rows on a panel with a rank column | Values delivered; no rank; `fallback` reason `too_many_rows_to_calculate` | CON-10.10 |
| 10 | `data_published` arrives | No panel becomes "not current"; the new data notice shows | CON-10.9 |
| 11 | "What changed" where a member exists only now, and one only then | `pairs` with `new` and `gone`; no difference computed for them | CON-10.12 |
| 12 | "What changed" when then and now are one publication | `same_publication`; no query sent | CON-10.12 |
| 13 | An answer that came from Accipiter's cache | `timing` says so from the receipt; `waited_ms` is Ceyx's own measure | CON-10.7 |
| 14 | Export of a chart with a display cap of 12 and 300 members | 300 rows by default; 12 with `all_categories` `false`; the file says which | CON-11.7 |
| 15 | Export of a chart whose author set `limit` 10 | 10 rows with either value of `all_categories` | CON-11.7 |
| 16 | CSV with `formats` set; CSV with `separator` `semicolon` | First `CYX_EXP_FORMAT`; second has `;` and decimal comma, recorded in the receipt file | CON-11.7 |
| 17 | Export after the session ended and its publication is gone | `CYX_EXP_NOT_CURRENT`; no file | CON-11.2 |
| 18 | A long export for a person without `accipiter:background` | `CYX_EXP_BACKGROUND_NOT_ALLOWED`, with the limit | CON-11.3 |
| 19 | The same export asked twice with one `key` | One job; the same answer twice | CON-11.6 |
| 20 | An Excel export over the cap of EXP-4 | Refused with the limit; CSV and Parquet offered; no file on disk at any moment | CON-11.5 |
| 21 | An export with "What changed" open | Columns of now, then and differences; receipts of both | CON-11.6 |
| 22 | A long export collected by another person, and after 24 hours | Same `CYX_EXP_EXPIRED` | CON-11.8 |
| 23 | A tab asked in CSV; `separator` in `xlsx`; format `pdf` | `CYX_EXP_FORMAT` at `/what/tab`, at `/options/separator` and at `/format` | CON-11.6, CON-11.7 |
| 24 | A `ready` answer without `receipts`; a `waiting_for_filter` answer with `receipts` | `CYX_CON_FIELD_MISSING` at `/receipts`; `CYX_CON_VALUE_INVALID` at `/receipts` | CON-10.15 |
| 25 | An answer with both `panel` and `filter`; a `members` answer without `filter` | `CYX_CON_VALUE_INVALID` at `/filter`; `CYX_CON_FIELD_MISSING` at `/filter` | CON-10.15 |
| 26 | A `decimal` column without `scale`; a `text` column with `scale`; a `timestamp` column with `precision` `minutes` | `CYX_CON_FIELD_MISSING` at its `scale`; `CYX_CON_VALUE_INVALID` at its `scale`; at its `precision` | CON-10.15 |
| 27 | A calculated value with both `value` and `not_computed`; a `fallback` `over_limit` without `count` | `CYX_CON_VALUE_INVALID` at its `not_computed`; `CYX_CON_FIELD_MISSING` at `/fallback/count` | CON-10.15 |
| 28 | A pair `new` with `then`; a notice `cache_hit` | `CYX_CON_VALUE_INVALID` at its `then`; at `/notices/0` | CON-10.15 |
| 29 | `null` in a cell of `rows`; `null` as a column's `label` | Accepted (CON-1.27); `CYX_CON_VALUE_INVALID` at the `label` | CON-10.15, CON-1.27 |
| 30 | A card with a comparison, a trend and two secondary values, one without rows and one that failed | `partial`; three `parts`, each with its receipt, one with `rows` `[]`; the failed one only in `partial`, with its `item` | CON-10.19 |
| 31 | A part with the role `values`; a part without `receipt`; `no_results` with `parts` | `CYX_CON_VALUE_INVALID` at its `role`; `CYX_CON_FIELD_MISSING` at its `receipt`; `CYX_CON_VALUE_INVALID` at `/parts` | CON-10.19, CON-10.15 |
| 32 | A card repeated per member whose comparison lacks one member | Its difference is `no_basis`; the others are of their own member, whatever the order of the rows | CON-10.19 |

## Verification

- Accipiter's specification, read 2026-12-09: in the `arrow` format the receipt is read with
  `GET /v1/receipts/{request_id}` once the stream ended (Accipiter API-4.2); `json` is allowed
  only up to 10 000 rows (REC-2.8); Accipiter gives a person no timing (times per stage are in
  the technical receipt, RCP-6.5); a background job runs in the lane `background`, notifies
  nobody (JOB-1.3), is collected only by the identity that created it with a valid token
  (JOB-3.1), fails with `ACC_JOB_PERMISSIONS_CHANGED` when permissions changed (JOB-3.2) and
  its result expires 24 hours after it ends (JOB-3.4). It needs `accipiter:background`
  (JOB-4.1). Ceyx never uses Accipiter's own export (EXP-6.3).
- `accipiter.catalog` gives a field and a metric their `label`, in 0.8.0 and in 0.9.0 (read
  2026-12-28), and no item a format or decimals. The receipt carries a label too, but only after the
  rows of a stream: it is the receipt's own text, and no column is named from it.

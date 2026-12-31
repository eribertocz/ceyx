# 11.4 Viewing: view state, opening, panel request

What a reader sets on a dashboard and how the browser or a program asks for data by naming
things. The answer (`ceyx.panel_result`) and the export request are in
[`results.md`](results.md) (CON-10, CON-11); the HTTP form is in [`http.md`](http.md) (CON-26
onward).

## CON-8 `ceyx.view_state`

- **CON-8.1.** What a reader has set on a dashboard, and nothing else. It is what the address
  holds, what a personal view saves, what the author's `default_view` and named `views`
  (CON-2.3) are, and what back and forward move through (NAV-8).
- **CON-8.2.** Two forms, named by the field `form`.
  `differences` holds only what differs from the `default_view` of the version it is opened
  on; the empty state is the author's dashboard. It is used only in the address of the live
  view. `complete` names every filter and every choice of the dashboard with its value, and
  the version it was made on (`made_on`); it is used by a personal view, a stored state
  (CON-8.6) and the address "these exact figures" (CON-8.14). Inside a definition a state has
  the form of CON-8.15. The same choices always give the same bytes (CON-1.5).
- **CON-8.3.** A reader can set only what this contract names, each from closed lists. There
  is no field for a query, an expression or a free panel: exploring never widens what the
  dashboard may ask. A field or a type a reader picks comes from the lists the author approved
  in the panel (CON-3) or, for `explore` (ROL-2.5, DSH-10), from the person's catalog.
- **CON-8.4.** Never out of date in silence. A view state names items by stable `id`. When
  the version it is opened on no longer has one (a filter, a panel, a tab removed), that part
  is not applied, the answer of the opening lists it in `dropped` (CON-9.12) and the reader is
  told which; the rest applies. A chosen value that no longer exists follows DSH-2.14: it
  stays, marked "not found". This is never a refusal.
- **CON-8.5.** In the address. The state travels in the fragment of the address (after `#`),
  as `v=` and the base64url text (RFC 4648, no padding) of its canonical bytes, when that
  fragment is at most 1 500 characters [Default]; otherwise as `s=` and the identifier of a
  stored state. It is never in the path or the query string, so the values a person chose do
  not reach server logs, proxies or the `Referer` of another site.
- **CON-8.6.** A stored state is a `complete` state, written once and named by its identity
  (CON-1.5, in base64url), so the same state gives the same address. It can be opened only by
  someone who may view the dashboard (`view`, ROL-2.5), and Delivery (8.5) removes from it
  what that person's catalog does not have. It is kept while it is used and for 13 months
  after its last use [Default]; opening an expired or unknown one answers
  `CYX_VIEW_STORED_NOT_FOUND`, and the interface opens the dashboard as the author left it and
  says so.
- **CON-8.7.** A view state holds values a person chose (members of a field, dates), never a
  result. Whoever can open the view reads those values as text; the interface says so when a
  view is saved or shared, as it does for the author's texts (ROL-4).
- **CON-8.8.** On a public link the state may set exactly: `tab`; `filters` that are not
  locked and that `may_change` of the link names (CON-18.10); `choices` that `may_change`
  names; `full_screen`; in `panels` only `as_table` and `order`; `selections` on fields of the
  pinned version; `drill` along the author's path (`path` only). Anything else (`as_of`,
  another field of `panels`, `break_down_by`, a path outside the author's) is refused with
  `CYX_VIEW_NOT_ALLOWED`.
- **CON-8.9.** The fields of `ceyx.view_state`:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract`, `contract_version` | string | Yes | `ceyx.view_state` |
| `form` | enum | Yes | `differences` or `complete` (CON-8.2) |
| `dashboard` | id | Yes | The dashboard it belongs to |
| `made_on` | identity | With `complete` | The version it was made on |
| `tab` | object | No | `id` of the open tab; for a detail tab also `received`: what the drill or the button that opened it passed (TBL-10.9), an object with `filters` (a list ≤ 50, each `field`, a field of CON-3.2, and `value`, a value form of CON-8.10, both required) and `path` (1 to 12 steps, each `field` and `member` as in CON-8.12) |
| `as_of` | object | No | "See as of" (DSH-7.7): `instant`, and `reference_time` when the address pins "today" (CON-8.14). Absent means the current data |
| `filters` | map by filter `id` | No | One value form of CON-8.10 per filter |
| `choices` | map by choice `id` | No | The position of the option taken in the choice's `options`, integer 0..19 (CON-2.17, EDT-12) |
| `selections` | array | No | Each a selection of CON-8.11 |
| `drill` | map by panel `id` | No | CON-8.12 |
| `panels` | map by panel `id` | No | CON-8.13 |
| `full_screen` | id | No | The panel shown full screen |

  Its schema is `contracts/schemas/ceyx.view_state.schema.json`. A finding of the schema
  carries its code of CON-1 (`CYX_CON_…`), as every contract; `CYX_VIEW_STATE_INVALID` is only
  for what CON-8.15 forbids in a personal view, and the limits of CON-8.18 are not in the schema.

- **CON-8.10.** The value forms of a filter, one per filter, each an object whose `form` is one
  of the table; every value is typed as the catalog types the field (CON-3.6): a text of at
  most 500 characters or a boolean, its form checked by the reader against the field's type
  (`CYX_CON_OPERATOR_TYPE`). A field the form does not name is unknown (`CYX_CON_UNKNOWN_FIELD`):

| Form | Fields | Means |
|---|---|---|
| `all` | — | No condition. A filter with no value chosen is always "All", never "nothing" |
| `values` | `values`: 1 to 1 000 typed values | The members chosen |
| `all_except` | `values`: 1 to 1 000 typed values | Everything but these; rows with no value are kept |
| `range` | `from`, `to`: typed values | Closed on numbers and dates; on an instant field, from 00:00 of the first day to 00:00 after the last, in the time zone of the session |
| `at_least` | `from`: a typed value | As `range` with no upper end |
| `at_most` | `to`: a typed value | As `range` with no lower end |
| `relative` | `unit` (`day`, `week`, `month`, `quarter`, `year`), `count` (integer 1..1 000), `include_current` (boolean), all three required, as the panel's `date_range` (CON-3) | Resolved by the planner against the reference time of the session (CON-9.7) |
| `value` | `value`: one typed value | A `yes_no` control or a model parameter |

- **CON-8.11.** A selection has `panel` (where it was made), `mode` (`filter`, `highlight`,
  `compare`; SEL-3), `group` (`a` or `b`; required in `compare`, absent otherwise: Compare
  keeps two groups side by side) and `kind`, one of the table, with the fields of that kind and
  no other; all are required but where the table says otherwise:

| Kind | Fields | Detail |
|---|---|---|
| `members` | `field`; exactly one of `values` and `all_except` (each 1 to 1 000 typed values, SEL-1.7) | Marks or cells chosen. A freehand area is stored as the members inside it |
| `range` | `field`; `from`, `to` | A range brushed on an axis of dates or numbers (SEL-1.2) |
| `area` | `fields`: a list of exactly two, each `field`, `from` and `to` | A box on two axes; on a map, latitude and longitude ("Filter to this area", MAP-7) |

- **CON-8.12.** The drill of a panel, an object with `path` required and the other fields
  optional:

| Field | Type | Detail |
|---|---|---|
| `path` | list, 1 to 12 | The steps taken from the top, each `field` (CON-3.2) and `member` (a typed value of CON-8.10), both required |
| `open` | enum | `in_place`, `beside` or `tree` (TBL-9.1, TBL-9.17). Absent: the panel's `drill.opens`. The author's `detail_tab` and `dashboard` targets are reached through `tab.received`, never set here |
| `break_down_by` | list | The steps whose field the reader chose (TBL-9.3), each `step` (integer 0..11, the position in `path`) and `field` (a field of the author's approved list), both required; a step not named follows the author's path |
| `levels` | list | What the reader set on a level (TBL-9.6), each `step` (integer 0..11) required, `order` (as CON-8.13) and `top` (integer 1..50 000, checked against the type of the panel as its `limit`, CON-3) |
| `sibling` | typed value | The member compared beside the last step (TBL-9.13) |

  A `step` beyond the last position of `path`, or named twice in one list, is
  `CYX_CON_REFERENCE_UNRESOLVED` at that `step`.
- **CON-8.13.** What a reader may change in a panel without editing. Each field is offered
  only where the panel type has it and the author did not turn it off:

| Field | Type | Detail |
|---|---|---|
| `as_table` | boolean | The chart seen as its table (DSH-5.2) |
| `order` | object | `by` (an item of the panel as CON-3.9 names it, never a column calculated in Ceyx) and `direction` (`ascending`, `descending`), both required; asked again of Accipiter, never sorted in the browser |
| `date_level` | enum | `day`, `week`, `month`, `quarter`, `year` (the grains of Menura QRY-4.1) |
| `type` | enum | Another panel type that accepts the same places (CHT-2): one of the types of CON-3.1 from `bar` to `map` |
| `breakdown` | field | "Break down by": one field (CON-3.2) of the approved list, or of the catalog with `explore` |
| `expanded` | object | What is open in a pivot table (TBL-1.3): `levels`, an object with `rows` (integer 0..8) and `columns` (integer 0..4), every node down to that level open; and `nodes`, a list ≤ 500, each `on` (`rows` or `columns`) and `path` (1 to 8 typed values, the members from the outermost field), a node whose state differs from `levels` |
| `swapped` | boolean | Rows and columns exchanged |
| `areas` | object | The pivot areas after the reader moved or added fields from the approved list (TBL-1.7): `rows` (≤ 8), `columns` (≤ 4) and `values` (≤ 20), each a list of fields (CON-3.2), all three written when any changed |
| `row_form` | enum | `compact` or `by_columns` (TBL-1.2); `cards` (TBL-8.3) |
| `hidden`, `frozen` | lists ≤ 40 of items | Hidden items; frozen columns (TBL-4.1); items as CON-3.9 names them |
| `metric_order` | list ≤ 20 of items | Order of the metrics (TBL-4.10) |
| `column_widths` | list ≤ 40 | Each `item` and `width`, pixels at the standard density, 40 to 1 200 (TBL-4.10), as the panel's `column_widths` |
| `range` | object | The range looked at closer on an axis: `from` and `to`, typed values, both required |
| `map` | object | The reader's position (MAP-7.4): `latitude`, `longitude` (decimal strings) and `zoom` (integer 0..22), all required, as the panel's `start` |
| `hidden_layers` | list ≤ 3 of layer ids | Layers of a map the reader turned off (MAP-2.1) |

- **CON-8.14.** Two addresses. "Live view" is the `differences` form without `as_of`: it shows
  the current data and resolves relative dates on each opening. "These exact figures" is a
  `complete` state with `as_of.instant` and `as_of.reference_time` taken from the opening
  (CON-9.12); PRI-13 applies to it while Accipiter can still read that data.
- **CON-8.15.** Inside a definition (`default_view`, `views`) a view state is not a document:
  it holds only `tab`, `filters`, `choices` and `panels`, with no envelope and no `form`, and
  is read against the empty state (CON-2.20). Its `tab` holds only `id`, a tab that is not a
  detail tab (else `CYX_CON_REFERENCE_UNRESOLVED`, CON-2.22). A filter it does not name is `all`; a choice it does not name is at its
  `default`; a panel it does not name is as the author made it. Another field is a field the dashboard schema does not
  have (`CYX_CON_UNKNOWN_FIELD`). A personal view (CON-16.19) may not hold `as_of` or
  `full_screen` (NAV-11.1); a document that does is rejected with `CYX_VIEW_STATE_INVALID`.
- **CON-8.16.** Opening a `complete` state on a newer version than `made_on`: every value it
  holds applies, also where the author changed a default; a filter or a choice the newer
  version added takes that version's default, and the reader is told which were added.
- **CON-8.17.** A locked filter (CON-2.6) keeps the value of `default_view`. A state that sets
  another value for it is refused with `CYX_VIEW_NOT_ALLOWED`; so is a required filter set to
  `all` when the author gave it a value (without one it is `all` until the reader chooses, DSH-2.16),
  and a state whose `dashboard` is not the one it is asked for.
- **CON-8.18.** Limits of a view state (constants): 64 KiB of canonical bytes; depth 8; 1 000
  values per filter or selection; 20 selections; 12 drill steps per panel; 500 expanded
  nodes per panel; 500 characters per text value. Over a limit: `CYX_VIEW_TOO_LARGE`, or
  `CYX_VIEW_SELECTION_TOO_LARGE` for a selection (SEL-1.7), with the limit in `accepted`.
  The reader of view states checks them, never the schema (CON-8.9): the size and the depth
  before the document is parsed, with `limit` `document_bytes` and `depth`; the others once
  the schema accepted the document, the first broken in the order of its canonical form, with
  `limit` `values_items` (a filter's or a selection's values), `selections_items`,
  `path_items` (a drill or `tab.received`), `nodes_items` or `text_length`. Inside a
  definition (CON-8.15) the limits of the dashboard apply instead (CON-2.24).

## CON-9 `ceyx.panel_request` and `ceyx.opening`

- **CON-9.1.** The browser asks for data by naming things, never by sending a query (8.3):
  the dashboard, its version, the panels and the view state. The planner alone turns that into
  Menura queries.
- **CON-9.2.** `part` is one of: `values`; `totals` (their own queries, PRI-2); `headers` (the
  members of the rows or columns area of a pivot table, PVT-2); `block` (a range of rows and
  columns of a pivot table); `level` (the next level of a drill); `count` (how many members
  the next level has, before drilling); `members` (the values a filter offers); `detail_window`
  (the small panel of EDT-15). The parameters of each are in CON-9.9.
- **CON-9.3.** One call, many panels. The server plans all the asks together and sends
  identical queries once. It keeps one queue per person, in the planner's fixed order (panels
  in view first, in reading order; asks marked `prefetch` last), and sends to Accipiter only
  what the person's limits allow (CON-9.13); where Accipiter offers batches (Accipiter API-5)
  the queries sent together go as one batch in the session. Each answer comes back on its own
  as soon as it is ready and verified (CON-32); a slow panel never holds the others.
- **CON-9.4.** `sequence` grows per panel with each new ask. The server answers with the same
  number, and the browser discards an answer older than the last it asked (NAV-8).
- **CON-9.5.** Cancelling. The browser cancels a whole call by closing it; the server then
  cancels in Accipiter the queries nobody else waits for (Accipiter API-6.2) and drops the
  call's asks from the queue. Cancelling one `ask` (CON-27) has effect only on the server that
  carries the call; any other server answers the same success and does nothing, and
  correctness never depends on it (CON-9.4). A changed filter and a closed tab close the call;
  a query sent for a panel that then leaves the view is not cancelled within 2 seconds of being
  sent (cancelled requests still count in Accipiter's rate).
- **CON-9.6.** The server refuses an ask for a panel that is not in that version or is hidden
  by its condition for that `screen` and state (both `CYX_VIEW_PANEL_NOT_FOUND`, the same
  answer), and a view state that sets what is forbidden (CON-8.8, CON-8.17:
  `CYX_VIEW_NOT_ALLOWED`). An `id` the version no longer has is not a refusal: it follows
  CON-8.4. For the public, only published panels of the pinned version.
- **CON-9.7.** "Today" is never sent by the browser: relative dates are resolved by the
  planner against the reference time of the session (PRI-12).
- **CON-9.8.** The fields of `ceyx.panel_request`:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract`, `contract_version` | string | Yes | `ceyx.panel_request` |
| `open` | string | Yes | The opening (CON-9.10), 1 to 64 characters; one the server does not find is `CYX_VIEW_OPEN_NOT_FOUND` |
| `dashboard` | id | Yes | The dashboard |
| `version`, `draft` | identity; `true` | Exactly one | A published version, or `draft` `true` for the person's draft (`edit`, ROL-2.5) |
| `view` | object | Yes | Exactly one of `state`, a whole `ceyx.view_state` document, and `stored`, the identifier of a stored one (CON-8.6, 1 to 64 characters; one the server does not find is `CYX_VIEW_STORED_NOT_FOUND`) |
| `screen` | enum | Yes | `computer`, `tablet` or `phone` (LAY-1.11): decides conditions (CON-2.7) and the bounds of PRF-3 |
| `asks` | array, at least 1 | Yes | Each: `ask` (text of 1 to 64 characters, unique in the call), `part`, `panel` (`filter` instead for `members`), `sequence` (integer 0 to 2^53 − 1), `params` (CON-9.9), `prefetch` (boolean, default `false`); all required but `params` where CON-9.9 names none and `prefetch` |
| `compare_to` | object | No | "What changed" (CHG): exactly one of `previous_visit` (`true`) and `instant`. Each ask is then answered with its pair (CON-10.12). Needs `what_changed` (ROL-2.5) |

- **CON-9.9.** The parameters of each part, in `params`. A part outside the table, a parameter
  the part does not name, or a part the panel type does not have, is refused with
  `CYX_VIEW_PART_INVALID` (the schema gives that code to the first two); a parameter missing
  or out of its range has its finding of CON-1. A path is a list of at least one step, each
  `field` (CON-3.2) and `member` (a typed value of CON-8.10), from the outermost field; a
  cursor is a text of at most 512 characters (CON-31.4):

| Part | `params` | Detail |
|---|---|---|
| `values` | None: `params` absent or empty | The marks of a chart, a KPI card with its comparisons, a table without pages; every query CHT-4 lists for the panel |
| `totals` | `of` (required): `grand`, `rows`, `columns` | Each total is its own query (PRI-2) |
| `headers` | `axis` (required: `rows` or `columns`), `under` (path, absent at the top), `after` (cursor, absent for the first answer) | At most 200 members per answer |
| `block` | `rows` and `columns`, both required objects: `rows` holds `after` (cursor of the row headers, absent from the first) and `count` (required, 1 to 200); `columns` holds `after` and `count` (required, 1 to 100) | At most 20 000 cells (PRF-3); rows are reduced to fit |
| `level` | `path` (required); `break_down_by` (a field, CON-3.2) | The children of the last step |
| `count` | `path` (required) | Asked when the action menu or the detail window opens, once per mark and visit, never on pointer over |
| `members` | `search` (text of at most 200 characters), `with_data` (boolean); both optional | CON-9.14 |
| `detail_window` | `mark` (required): the path of the members that name the mark | — |

- **CON-9.10.** An opening. Before asking, the caller opens the dashboard (CON-27); the server
  opens or joins the Accipiter session behind it and answers a `ceyx.opening`. Its `open` is
  128 random bits from the randomness port, valid only for the Ceyx session, the program
  token subject or the public link that created it; with any other caller the answer is
  `CYX_VIEW_OPEN_NOT_FOUND`, as CON-13.4. It ends with that session, token subject or link,
  or 30 minutes after its last use [Default]. A session keeps at most 200 openings [Default]: one
  more ends the one used longest ago. An `open` used with another dashboard or version than its own
  is `CYX_VIEW_OPEN_NOT_FOUND` too. The body of `POST /opens`: `dashboard` and `screen` (as in
  CON-9.8), both required; `version`, an identity (absent: the published one); `view`, as in CON-9.8
  (absent: the author's); and `as_of`, as in CON-8.9, only when `view` is absent or `stored`: a state
  holds its own.
- **CON-9.11.** An opening is stored with the person's session (STO-7), the Accipiter ticket
  sealed as SGN-4.2 says. A server that does not hold an `open` in memory reads it from
  storage before answering `CYX_VIEW_OPEN_NOT_FOUND`; a server that holds one re-reads it as
  the session cache rule of STO-7 says. No ask depends on which server opened it.
- **CON-9.12.** The fields of `ceyx.opening`:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract`, `contract_version` | string | Yes | `ceyx.opening` |
| `open` | string | Yes | 22 characters of base64url (128 bits, no padding) |
| `dashboard`, `version` | id; identity | Yes | What was opened, after Delivery |
| `session` | object | Yes | From Accipiter's description of the session (Accipiter SES-5.1), all required: `kind` (`current`, `past`); `reference_time` (an instant, Accipiter's value with its offset converted to UTC, its fraction kept); `time_zone` (its IANA name, 1 to 64 characters); `published_at` (instant); `publication` (the `manifest_id`, an opaque text of 1 to 200 characters); `has_live_tables` (boolean); `ends_at` (its `expires_at`, instant); `expiry_shortened` (boolean) |
| `view` | object | Yes | The view state applied, a whole `ceyx.view_state` in `complete` form |
| `dropped` | array | No | The parts of the view asked that this version does not have (CON-8.4), each `kind` (`tab`, `filter`, `choice`, `panel`; a panel also for its `panels`, `drill`, `selections` and `full_screen`) and `id`, both required, in the order of the canonical form of the state asked |
| `previous_visit` | instant | No | The person's visit before this one (CON-19.7); absent on a first visit and for the public |

- **CON-9.13.** The queue per person. The server reads the person's limits from
  `accipiter.capabilities` (`limits`, Accipiter LIM-11.1) and never sends a request it knows
  Accipiter will reject; the size of the queue, its share per server and what happens to a
  query Accipiter still rejects for a limit are PRF-6.15 to PRF-6.17 and PRF-5.1. Receipt
  reads (CON-10.2) and value lists count as requests. An answer `ACC_LIM_CONCURRENCY` or
  `ACC_LIM_RATE` is never an error of the panel. A queue holds at most 500 waiting queries
  per person and server [Default]; an ask over that is answered `CYX_VIEW_QUEUE_FULL` with
  `retry_after_seconds` (the whole seconds until the requests per minute let another query leave, 1 to
  60; 1 when what is full is the queries at once), and one still waiting when the call's time ends follows PRF-4.11.
  The browser sends the changes of continuous input (a range control, typed text, a search)
  250 ms after the last change [Default], never one call per keystroke.
- **CON-9.14.** `members`. The list of a filter is Accipiter's "values of a field" (Accipiter
  DIS-5): at most 1 000 values [Default of Accipiter], with whether more exist, and no paging.
  Past that, the person narrows with `search` (a text the value must contain, case ignored).
  With a parent in a cascade the query carries the parent's value. With `with_data` the
  server asks a second query under the other filters in force and marks each member
  `has_data` (DSH-2.10); "has data" involves no metric. Every list is a query with its
  receipt and counts toward the person's limits. Search is sent as CON-9.13 says for
  continuous input.
- **CON-9.15.** When the session behind an opening has ended, the server opens another by the
  same `publication`, with the original `reference_time` and `time_zone` (DSH-7.4), asking
  the longest life capabilities allow. If the new session is `past`, the model is no longer
  compatible (`ACC_SES_MODEL_INCOMPATIBLE`) or the publication is no longer kept
  (`ACC_SES_PUBLICATION_NOT_AVAILABLE`, or withdrawn), the asks are answered `not_current`
  (CON-10.9): the server never answers an opening with data of another moment. When that is known
  only after the head of a stream was sent, its tail is `failed` with the code of Accipiter, or
  `CYX_ADM_NEIGHBOR_UNAVAILABLE` when there is none; the next ask answers `not_current`.
- **CON-9.16.** Limits of a panel request (constants): 256 KiB; 120 asks per call; at most 4
  calls in progress per opening, a fifth is refused with `CYX_VIEW_TOO_MANY_ASKS`; a repeated
  `ask` in one call is `CYX_VIEW_ASK_REPEATED`. The server checks the number of asks and
  their repetition once the schema (`contracts/schemas/ceyx.panel_request.schema.json`)
  accepted the request, never the schema: over 120 is `CYX_VIEW_TOO_MANY_ASKS` with the limit
  in `accepted`. A `state` inside the request follows CON-8.18. The schema of `ceyx.opening`
  is `contracts/schemas/ceyx.opening.schema.json`.

## Errors

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_VIEW_STATE_INVALID` | A personal view holds a field its place forbids | `invalid_document` | The view state is not valid. | CON-8.15 |
| `CYX_VIEW_NOT_ALLOWED` | A state sets a locked filter, clears a required one, or sets what a public link may not | `not_allowed` | This view sets something that is not allowed here. | CON-8.8, CON-8.17 |
| `CYX_VIEW_TOO_LARGE` | A view state over a limit | `limit` | The view state exceeds a limit. | CON-8.18 |
| `CYX_VIEW_SELECTION_TOO_LARGE` | A selection with more members than the limit | `limit` | The selection has too many members. | CON-8.18 |
| `CYX_VIEW_STORED_NOT_FOUND` | A stored state is unknown, expired, or of a dashboard the caller may not view | `not_found` | This saved state was not found. | CON-8.6 |
| `CYX_VIEW_OPEN_NOT_FOUND` | `open` is unknown, ended, or belongs to another caller | `not_found` | This opening was not found. | CON-9.10 |
| `CYX_VIEW_PANEL_NOT_FOUND` | The panel or filter of an ask is not in the version, or is hidden by its condition | `not_found` | This panel was not found. | CON-9.6 |
| `CYX_VIEW_PART_INVALID` | A part the panel type does not have, or wrong parameters | `invalid_document` | This part cannot be asked of this panel. | CON-9.9 |
| `CYX_VIEW_ASK_REPEATED` | Two asks of one call share `ask` | `invalid_document` | An ask identifier is repeated. | CON-9.16 |
| `CYX_VIEW_TOO_MANY_ASKS` | More asks per call, or calls per opening, than the limit | `limit` | Too many asks at once. | CON-9.16 |
| `CYX_VIEW_QUEUE_FULL` | The person's queue of queries is full | `too_many_requests` | Too many queries are waiting. Try again later. | CON-9.13 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | The same choices written twice, in another order | Same canonical bytes and identity | CON-8.2 |
| 2 | A personal view saved with Region = North while North is the default; the author changes the default to South and publishes | The view still opens on North | CON-8.2, CON-8.16 |
| 3 | A `complete` state opened on a version that removed one filter and added another | Opens; `dropped` names the removed filter; the added one takes its default; the reader is told both | CON-8.4, CON-8.16 |
| 4 | A fragment of 1 501 characters | The address carries `s=` and a stored state; the same state stored twice gives one identifier | CON-8.5, CON-8.6 |
| 5 | A stored state opened by a person who may not view the dashboard, and an unknown one | Same `CYX_VIEW_STORED_NOT_FOUND`, same body | CON-8.6 |
| 6 | Public link: state with `panels.as_table`; with `panels.type`; with `as_of`; with a filter outside `may_change` | First accepted; the other three `CYX_VIEW_NOT_ALLOWED` | CON-8.8 |
| 7 | A filter with no value chosen | Form `all`; no condition in the query | CON-8.10 |
| 8 | `all_except` on a field with rows without value | Those rows are kept | CON-8.10 |
| 9 | A range brushed on a date axis; a box on a map | Stored as `range` and as `area`; the other panels are filtered by them | CON-8.11 |
| 10 | Compare mode with North and South | Two selections with `group` `a` and `b` | CON-8.11 |
| 11 | A selection of 1 001 members | `CYX_VIEW_SELECTION_TOO_LARGE`, limit in `accepted` | CON-8.18 |
| 12 | `default_view` holding `as_of`; a personal view holding `full_screen` | `CYX_CON_UNKNOWN_FIELD` at `/default_view/as_of`; the personal view is rejected with `CYX_VIEW_STATE_INVALID` | CON-2.20, CON-8.15 |
| 13 | A state that changes a locked filter | `CYX_VIEW_NOT_ALLOWED` | CON-8.17 |
| 14 | "These exact figures" copied today and opened tomorrow | Same figures; relative dates resolved against the pinned `reference_time` | CON-8.14 |
| 15 | An `open` of person A used with the session of person B, and a random one | Same `CYX_VIEW_OPEN_NOT_FOUND` | CON-9.10 |
| 16 | An opening made on server 1, asked on server 2 one millisecond later | Answered; server 2 read it from storage | CON-9.11 |
| 17 | A tab that plans 50 queries for a person whose Accipiter limit is 8 at once | At most 7 in Accipiter at once; no `ACC_LIM_CONCURRENCY`; every panel answers | CON-9.13 |
| 18 | Accipiter answers `ACC_LIM_RATE` to one query | The query waits and is sent again; the panel shows no error | CON-9.13 |
| 19 | An ask for a panel hidden by its condition on `phone`, and for a panel that does not exist | Same `CYX_VIEW_PANEL_NOT_FOUND` | CON-9.6 |
| 20 | `block` asked of a bar chart; `members` with an unknown parameter | `CYX_VIEW_PART_INVALID` | CON-9.9 |
| 21 | A filter list with 4 000 members | 1 000 delivered, `more` says more exist; `search` narrows; no cursor | CON-9.14 |
| 22 | The call is closed while 10 queries run | The queries nobody else waits for are cancelled in Accipiter | CON-9.5 |
| 23 | Cancel of one `ask` reaches a server that does not carry the call | Success answer, nothing done; the late answer is discarded by `sequence` | CON-9.5, CON-9.4 |
| 24 | The Accipiter session ends; the publication is still kept and the model unchanged | A new session on the same publication, same "today"; figures unchanged | CON-9.15 |
| 25 | The session ends and the publication is no longer kept | Asks answer `not_current`; no data of another moment | CON-9.15 |
| 26 | Two asks of one panel, `sequence` 4 then 5, answered in reverse order | The answer 4 is discarded | CON-9.4 |
| 27 | A person types 8 characters in a filter search within one second | At most 4 calls leave the browser; the last carries the whole text | CON-9.13 |
| 28 | 501 queries waiting for one person | The last ask answers `CYX_VIEW_QUEUE_FULL` with `retry_after_seconds` | CON-9.13 |
| 29 | A filter of form `range` with `from` only; one of form `at_least` with `to` | `CYX_CON_FIELD_MISSING` at its `to`; `CYX_CON_UNKNOWN_FIELD` at the `to` of the second | CON-8.10 |
| 30 | `choices` giving a choice the position 20 | `CYX_CON_VALUE_INVALID` at that choice | CON-8.9 |
| 31 | `panels` of a pivot table with `expanded.levels.rows` 2 and one node of `rows` closed at level 1 | Every row node of levels 1 and 2 open but that one | CON-8.13 |
| 32 | `default_view` whose `tab` names a detail tab, or holds `received` | `CYX_CON_REFERENCE_UNRESOLVED` at `/default_view/tab/id`; `CYX_CON_UNKNOWN_FIELD` at `/default_view/tab/received` | CON-8.15 |
| 33 | A `compare` selection without `group`; a `filter` selection with `group` | `CYX_CON_FIELD_MISSING` at its `group`; `CYX_CON_VALUE_INVALID` at the `group` of the second | CON-8.11 |
| 34 | A `members` selection with both `values` and `all_except`; an `area` with one field | `CYX_CON_VALUE_INVALID` at its `all_except`; `CYX_CON_VALUE_INVALID` at `fields` | CON-8.11 |
| 35 | A drill of 13 steps; a filter of 1 001 values; a text value of 501 characters | `CYX_VIEW_TOO_LARGE` with `limit` `path_items`, `values_items` and `text_length`, the limit in `accepted` | CON-8.18 |
| 36 | A drill whose `break_down_by` names step 3 of a path of 2 steps | `CYX_CON_REFERENCE_UNRESOLVED` at that `step` | CON-8.12 |
| 37 | `tab.received` with a filter and a path of 2 steps, opened on the detail tab | The detail tab is filtered by both | CON-8.9, TBL-10.9 |
| 38 | A request with both `version` and `draft`; one with neither | `CYX_CON_VALUE_INVALID` at `/draft`; `CYX_CON_FIELD_MISSING` at `/draft` | CON-9.8 |
| 39 | An ask of part `values` with `params` `{"of": "grand"}`; an ask of part `series` | `CYX_VIEW_PART_INVALID` at `/asks/0/params/of`; `CYX_VIEW_PART_INVALID` at its `part` | CON-9.9 |
| 40 | 121 asks; two asks named `a1` | `CYX_VIEW_TOO_MANY_ASKS`, 120 in `accepted`; `CYX_VIEW_ASK_REPEATED` | CON-9.16 |
| 41 | Accipiter describes the session with `reference_time` `2026-06-30T18:00:00.123456+02:00` | The opening has `2026-06-30T16:00:00.123456Z` and `time_zone` as Accipiter gave it | CON-9.12 |

## Verification

- Accipiter's specification, read 2026-12-09: a batch takes up to 50 requests (a default of Accipiter) and
  needs a session (Accipiter API-5.1); each request of a batch passes the limits on its own
  (API-5.2) and each result is collected on its own (API-5.3); the default limits per person
  are 8 simultaneous requests, queued or executing, and 120 per minute (LIM-4.2, LIM-4.3),
  counted per replica (LIM-4.5); cache hits and "check and estimate" count (LIM-3.3, JOB-7.5).
- `DELETE /v1/requests/{id}` cancels a request, and closing the connection cancels too
  (Accipiter API-6.2, API-6.3).
- "Values of a field" returns at most 1 000 values, says whether more exist, has no cursor,
  takes a text the value must contain, needs `accipiter:discover` and `accipiter:query`, and
  is a normal query with its receipt (Accipiter DIS-5.1 to DIS-5.3).
- A past session is opened by `manifest_id` or by an instant, uses today's model and
  permissions, and is marked `kind = "past"` (Accipiter SES-4.1, SES-4.3); `reference_time` is
  the one the client sends, else the instant of opening (SES-3.5).

## To verify

- Whether the items of an Accipiter batch count one by one toward `concurrent_requests`
  (asked of Accipiter; until answered CON-9.13 assumes they do).
- The request bodies of opening a session in the past and of "values of a field" with a
  text: Accipiter's OpenAPI gives them only as `object` (RDM-5).

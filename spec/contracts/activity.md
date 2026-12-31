# 11.5 Service (continued): activity record

One record of the activity log (ROL-7). How records are stored, grouped and cleaned is STO-8;
this file fixes what a record is, when it is written and how the log proves it is whole.

## CON-15 `ceyx.activity_record`

- **CON-15.1.** One record for each act that changes something in Ceyx or opens data to
  someone. The closed list of acts is CON-15.8. Reading a dashboard, a person's own
  preferences, favorites and personal views, and the use of a public link are not acts: public
  use is only the daily count of CON-18.6.
- **CON-15.2.** It holds no business data: no result, no filter value, no name of a member.
  An export record says who exported which panel of which version and when, with the receipt
  identifiers, not what the data were.
- **CON-15.3.** Written once, never changed or deleted within its keeping time. Each record
  names the identity of the one before it in its chain, so an altered or missing record
  inside a chain shows; CON-15.11 and CON-15.12 make a shortened or removed chain show too.
- **CON-15.4.** Record first. An act that changes a stored item is recorded before it is
  done, with the outcome `attempted`; the step that changes the item names the `record_id`
  and is the commit point (STO-3). If the record cannot be written, the act is not done and
  answers `CYX_ACT_UNAVAILABLE`, with `retry_after_seconds` 5, the wait of `CYX_STO_UNAVAILABLE`
  (STO-4.16). The outcome a reader of the log receives is derived: `done`
  when the item's sequence holds a step that names the record, `not_done` otherwise (the
  step lost a race or the server stopped). An act with no item step (`sign_in`, `sign_out`,
  `sessions_ended`, `export_asked`, `receipt_failed`, `download_definition`) is written once with its final outcome,
  before it is answered; when that record cannot be written, the act is undone where it can be
  and answers `CYX_ACT_UNAVAILABLE`: a session just created by a sign-in is ended again and the
  sign-in shows "Could not sign in"; a session that a sign-out or `sessions_ended` ended stays
  ended. The step that names the record is in the sequence of STO-2.3 that the
  act changes, found from the record alone; the reader looks at the first step that is
  not void after each one whose body has the identity `object.version` (CON-1) when the record has `object.version`, and at every step of the
  sequence otherwise:

  | Acts of 0.3.0 | Sequence of the step |
  |---|---|
  | `import`, `rename`, `set_tags`, `move`, `delete`, `recover`, `endorse`, `remove_endorsement` | `entries/<id>`, `<id>` the `object.id` |
  | The acts on folders, `reassign_personal_folder` | `folders` |
  | `set_grants` | `grants/<id>`, `<id>` the `object.id` |
  | `forget_person` | The record of the person `object.person` names (`people/<name>`), its step `forgotten` |
  | From 0.5.0: `publish`, `restore` | `entries/<id>`, `<id>` the `object.id` |

  `sessions_ended` has `object` of kind `person` naming the person whose sessions ended, one
  record for every session ended by one act; ending one session by its handle gives `object`
  of kind `session` with the handle as `id`. A sign-out the identity provider asks (SGN-7.2)
  is `sign_out` with `actor` the person and `door` `server`, without `object`: one record for
  each logout request that ended at least one session, none for one that ended none. A session that ends by its own
  time (SGN-4) is not an act and is not recorded.
- **CON-15.5.** Reading. Someone with `activity` (ROL-2.5) reads and filters by person,
  object, act, outcome and time; a person with `own_activity` reads their own records;
  anything else is `CYX_ACT_NOT_ALLOWED`. Lists are paged by cursor (CON-31), newest first.
  Keeping time is set by the administrator, 400 days [Default], never under 30; older records
  are removed by whole days (STO-8.5): every chain of a day with its `day_closed`, never a part of
  a chain, and the removal is itself recorded (`records_removed`).
- **CON-15.6.** Accipiter keeps its own audit log of every query and every piece of data
  delivered; Ceyx's activity log does not repeat it. The two are joined by the receipt
  identifier and by the person.
- **CON-15.7.** The fields of `ceyx.activity_record`:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract`, `contract_version` | string | Yes | `ceyx.activity_record` |
| `record_id`, `at` | uuid; instant | Yes | From the randomness and clock ports; `record_id` is a version 7 uuid, the `record_id` the step names (CON-37) |
| `actor` | object | Yes | `kind`: `person` (with `person`, the identity provider's stable identifier, CON-16.23), `operator` (a command of ADM-7 that writes, with `command`: `storage check`, `storage clean`, `storage rollback`, `restore` or `install`) or `system` (cleaning, chain records, with `server`, the server's feed identity, a uuid, STO-3.7). Each kind has its own field and never another's. Never `public`: the public makes no act |
| `door` | enum | Yes | `browser`, `program`, `mcp`, `command` or `server` |
| `program` | string | With `door` `program` or `mcp`, and only then | The client name of the token; 1 to 200 characters |
| `act` | enum | Yes | One name of CON-15.8 |
| `object` | object | For acts on an item | `kind` (`dashboard`, `pattern`, `library_panel`, `folder`, `public_link`, `person`, `session`, `resource`, `module`, `log`); `id`, the item's identifier as text (1 to 512 characters; for `log`, the name of the chain's sequence), or, for `person` only and instead of `id`, `person` (CON-16.23); and `version`, the identity it was made on, when the item has versions |
| `outcome` | enum | Yes | Stored: `attempted`, `done`, `refused`, `failed`. Delivered: `done`, `not_done`, `refused`, `failed` (CON-15.4). The schema holds the five; Storage never writes `not_done` and a reader never receives `attempted` |
| `error` | string | With `refused` or `failed`, and only then | The error code, in the form of a code of Ceyx (CON-1.26), at most 64 characters |
| `before`, `after` | object | For grants, links, moves, names, tags | What changed, as data of the contracts; never a secret or a hash of one. Their inner fields are those of the contract they come from and are not checked by this schema (CON-1.26) |
| `receipts` | array of uuid | For `export_asked`, `receipt_failed`, and only then | The `receipt_id` of each receipt (Accipiter); 1 to 100 |
| `count` | integer | For `refusals_summed`, `chain_closed`, `records_removed`, and only then | 0 or more; CON-15.5, CON-15.9, CON-15.11 |
| `chains` | array | For `day_closed`, and only then | The day's chains, at most 1 000, each `server` (uuid), `head` (the identity of its last record) and `count` (1 or more) (CON-15.12) |
| `signature` | string | For `day_closed`, and only then | The JWS of CON-15.12, in compact form; 1 to 8 192 characters |
| `request_id` | uuid | Yes | To find the technical detail (ERR-6.1) |
| `previous` | identity | Yes, except in `chain_opened` and `day_closed` | The identity of the record before it in the same chain. `chain_opened` names the last record of the server's previous chain, absent only for its first chain (CON-15.11); `day_closed` names the step before it in the digests sequence, absent only for the first day (STO-8.4) |

- **CON-15.8.** The acts, each with the action of ROL-2.5 it needs ("—": none, the act is the
  person's own or the server's):

| Act | Action | Act | Action |
|---|---|---|---|
| `sign_in`, `sign_out` | — | `create_dashboard` (CON-16.11) | `create` |
| `sessions_ended` | `own_activity`; for another person `people` | `import` | `create` |
| `forget_person` | `people` | `save_library_panel`, `delete_library_panel` | `library` |
| `export_asked` | `export` | `rename`, `set_tags`, `move` | `organize` |
| `receipt_failed` (RCT-2.5) | — | `publish`, `restore` | `publish` |
| `download_definition` | `download_definition` | `delete`, `recover` | `delete` |
| `create_folder`, `rename_folder`, `move_folder`, `delete_folder`, `recover_folder` | `folders` | `endorse`, `remove_endorsement` | `endorse` |
| `set_grants` | `grant` | `restore_point_named`, `restore_point_returned` | `edit` |
| `reassign_personal_folder` | `library_admin` | `create_link`, `change_link`, `renew_link`, `revoke_link`, `move_link_version` | `public_links` |
| `resource_changed` | `resources` | `module_changed` | `operate` |
| `refusals_summed` | — | `chain_opened`, `chain_closed`, `day_closed`, `records_removed` | — |

  Edits of a draft are not acts: they live in the draft's own history (CON-5). What a program
  did is the same act with `door` and `program`.
- **CON-15.9.** Refusals. A refused act of a signed-in person is recorded with `refused` and
  its code, at most 10 per person per minute [Default]; beyond that the refusals of that
  minute are summed into one `refusals_summed` record with their `count`. A refusal of a
  request without a valid session, token or link is counted in a metric (ADM-6.4) and never
  recorded: an anonymous caller cannot make Ceyx write. `refusals_summed` has `outcome`
  `refused` with the `error` of the first refusal it sums, `actor` the person, the `door` of
  that first refusal, no `object`, and `count` the refusals of that minute after the tenth; it is
  written with the first record the server writes after that minute ends, or when its chain
  closes, whichever comes first. In 0.3.0 the acts a signed-in person can have refused are
  those of CON-15.18, the two of Administration (CON-67.8) and
  ending a session by a handle that is not one of their live sessions (`DELETE
  /me/sessions/{session}`): `sessions_ended` `refused` with `CYX_HTTP_ROUTE_NOT_FOUND` and
  `object` of kind `session` with the handle, recorded only when the handle has the form of a
  handle (64 lowercase hexadecimal digits, CON-44.2); any other form is not recorded.
  `ceyx_refusals_without_session_total` counts every answer of class `not_signed_in` to a route that needs a session, every refused
  `GET /signin/return` and every refused back-channel logout request.
- **CON-15.10.** A chain belongs to one server and one day (UTC). Records are written in
  groups (STO-8); within a chain their order is the order of `previous`.
- **CON-15.11.** A chain opens with `chain_opened`, which names the identity of the last
  record of that server's previous chain (absent only for the first chain of a server), and
  closes with `chain_closed`, which carries the `count` of its records: those before it in the
  chain, `chain_opened` included, so a chain holds `count` + 1 records. A server that stops
  in order closes its chain; a chain left open by a server that stopped is closed by
  Maintenance, which says so in the record: that `chain_closed` has `actor.kind` `system`
  with the `server` of whoever closed it, and `object` of kind `log` naming the chain's
  sequence. A server that closes its own chain gives no `object`.
- **CON-15.12.** Day close. After each day ends, one `day_closed` record lists that day's
  chains with their head identities (the identity of each `chain_closed`) and counts (the
  `count` of each `chain_closed`), has `object` of kind `log` with `id` the sequence of its
  joined day, `activity/<day>/joined` (CON-57.1), and is signed as a JWS with the key of
  SGN-11; the technical log (ADM-6.9) gets a line with the event `activity_day_closed`, so a
  day close shows outside the store too. The JWS is in compact form:
  its header holds `alg` and `kid` of the first key of `keys.signing` and `typ`
  `ceyx-day-digest+jws`; its payload is the canonical form (CON-1) of the record without its
  `signature`. It verifies when a key of the key set with that `kid` verifies it and the payload
  equals the record that carries it. It is one-at-a-time work
  (STO-7) and safe when two servers do it. `ceyx activity verify` (ADM-7) fails on a missing
  day, a missing chain, a chain without its closing record, a wrong count, a broken
  `previous` or a signature that does not verify. A day past `keep.activity` is verified by its
  digest alone, by the command and by CON-67.6: its chains are never missing. After the keeping
  time is raised, a day removed before is reported missing until it is past the new time.
- **CON-15.13.** The chain proves order and wholeness against anyone who cannot write to the
  store and sign with Ceyx's key. Who can do both can forge it (STO-10.4); the installation
  guide (ADM-9) therefore requires that only the cleaning role may delete under the activity
  prefix, or an object lock on it.
- **CON-15.14.** Limits (constants): a record is at most 16 KiB; `before` and `after` at most
  4 KiB each; a page of a list has at most 200 records.
- **CON-15.15.** **Reading the log** (`GET /activity`). Its parameters, each at most once
  (CON-31.5): `person`, the person whose records are read, as `<issuer> <subject>` encoded as an
  address (for `own_activity`, only the person's own, or none); `object`, as `<kind>:<id>`;
  `act`, one name of CON-15.8; `outcome`, one delivered outcome (CON-15.7); `from` and `to`,
  instants of RFC 3339 in UTC, `from` included and `to` excluded; `after` and `limit`
  (CON-31). Without `from`, the list starts with the newest record; without `to`, it reaches
  the oldest kept. A person with `own_activity` and without `activity` who names another
  person answers `CYX_ACT_NOT_ALLOWED`.
- **CON-15.16.** **What `before` and `after` hold**, per act; an act not listed has
  neither:

| Act | `before` | `after` |
|---|---|---|
| `rename`, `rename_folder` | `name`, and `description` for an entry | The same |
| `set_tags` | `tags` | `tags` |
| `move`, `delete`, `recover` | `folder` | `folder` (absent for `delete`) |
| `move_folder` | `parent` | `parent` |
| `create_folder`, `import` | — | `parent` and `name`; `folder` and `name` |
| `delete_folder` | `parent` and `name` | — |
| `set_grants` | `grants` | `grants` |
| `reassign_personal_folder` | `owner` | `owner` |
| `publish` | `published`: the `identity` of the version, absent when there was none | `published`, the same; and `note` when given |
| `restore` | `draft`: the `identity` of the draft | `draft`, the same |

  The `object.version` of `publish` and `restore` is `on`, as for the other acts on an entry; that
  of `download_definition` is the version or the draft downloaded.

- **CON-15.17.** **The acts of 0.3.0** are `sign_in`, `sign_out`, `sessions_ended`,
  `forget_person`, `import`, `rename`, `set_tags`, `move`, `delete`, `recover`, `endorse`,
  `remove_endorsement`, the acts on folders, `set_grants`, `reassign_personal_folder`,
  `refusals_summed` and the four acts of the log. The others enter with their function
  (RDM-4.1); the schema holds every name. The act `delete` of CON-16.12 on a library panel is
  recorded as `delete_library_panel`.
- **CON-15.18.** **A refused act of the library.** An act on an entry or a folder, a
  `create_folder` or an `import` answered `CYX_LIB_NOT_ALLOWED`, `CYX_LIB_NOT_FOUND` or
  `CYX_LIB_PROGRAM_NOT_ALLOWED` before its record `attempted` is recorded `refused` with that
  code. Any other failure of an act (a state that changed, a name taken, a limit, a body) refuses
  no right and is not recorded. The record has no `before` nor `after`, and its `object` no
  `version`. `object.id` is the identifier the request names, and `object.kind` is `folder` for
  an act on a folder; for `create_folder` and `import` it is the folder asked to hold the item,
  and there is no `object` when the request names none. For an act on an entry `kind` is the
  entry's when the person may view it; with `CYX_LIB_NOT_FOUND` it is always `dashboard`, so the
  person's own records (CON-15.5) are the same for an item hidden from them and for one that
  does not exist (PRI-8). An identifier without the form of an `id` is not recorded.

## Errors

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_ACT_UNAVAILABLE` | The record of an act cannot be written; the act is not done | `unavailable` | The activity log is not available. Nothing was changed. | CON-15.4 |
| `CYX_ACT_NOT_ALLOWED` | Records of someone else are asked without `activity` | `not_allowed` | You cannot read these activity records. | CON-15.5 |
| `CYX_ACT_CHAIN_BROKEN` | `ceyx activity verify` finds a missing or altered record, chain, day or signature | `internal` | The activity log is not whole. | CON-15.12 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Each act of CON-15.8 that 0.3.0 has, done through the browser | One record each, with `door` `browser` | CON-15.1, CON-15.8 |
| 2 | From 0.16.0: 1 000 openings of a public link | No activity record; the daily count of the link rises | CON-15.1 |
| 3 | From 0.8.0: an export | The record names person, panel, version and receipt identifiers; no value, filter value or member | CON-15.2 |
| 4 | Storage refuses the record of a `create_folder` | No folder is created; `CYX_ACT_UNAVAILABLE` | CON-15.4 |
| 5 | Two servers rename the same entry at once, each to another name | Two records `attempted`; delivered as one `done` and one `not_done` | CON-15.4 |
| 6 | The server stops between the record and the item step | The record reads `not_done`; the item is unchanged | CON-15.4 |
| 7 | A reader asks for the records of another person | `CYX_ACT_NOT_ALLOWED`; their own are delivered | CON-15.5 |
| 8 | A person is refused 50 acts in one minute | 10 `refused` records and one `refusals_summed` with `count` 40 | CON-15.9 |
| 9 | 10 000 requests without a session | No record; the metric rises | CON-15.9 |
| 10 | The last 3 records of a chain are deleted from storage | `ceyx activity verify` fails: no closing record, or wrong count | CON-15.11, CON-15.12 |
| 11 | A whole day of chains is deleted | `verify` fails on the missing day | CON-15.12 |
| 12 | One record is altered | `verify` fails on `previous` | CON-15.3 |
| 13 | Two servers close the same day | One valid `day_closed` is read; `verify` passes | CON-15.12 |
| 14 | Records older than the keeping time | Removed as whole chains; a `records_removed` record with the count | CON-15.5 |
| 15 | `ceyx storage clean` removes the activity records of a day past their keeping time | A `records_removed` record with `actor.kind` `operator`, `command` `storage clean` and `door` `command` | CON-15.7 |
| 16 | A record with `actor.kind` `public`; a person actor without `person`; an operator actor with `person` | `CYX_CON_VALUE_INVALID` at `/actor/kind`; `CYX_CON_FIELD_MISSING` at `/actor/person`; `CYX_CON_VALUE_INVALID` at `/actor/person` | CON-15.7 |
| 17 | `door` `program` without `program`; `door` `browser` with `program`; `refused` without `error`; `done` with `error` | `CYX_CON_FIELD_MISSING` at `/program`; `CYX_CON_VALUE_INVALID` at `/program`; `CYX_CON_FIELD_MISSING` at `/error`; `CYX_CON_VALUE_INVALID` at `/error` | CON-15.7 |
| 18 | `export_asked` without `receipts`; `publish` with `count`; `day_closed` without `signature`; `publish` without `previous` | `CYX_CON_FIELD_MISSING` at `/receipts`; `CYX_CON_VALUE_INVALID` at `/count`; `CYX_CON_FIELD_MISSING` at `/signature`, at `/previous` | CON-15.7, CON-15.12 |
| 19 | The act `read_dashboard`; a `person` object with `id`; a `record_id` that is not a uuid | `CYX_CON_VALUE_INVALID` at `/act`, `/object/id`, `/record_id` | CON-15.1, CON-15.7 |
| 20 | `GET /activity?act=import&act=move`; `?from=yesterday`; a reader with `?person=` someone else | `CYX_HTTP_PARAMETER_INVALID` at `/act`, at `/from`; `CYX_ACT_NOT_ALLOWED` | CON-15.15 |
| 21 | Records of 3 days; `from` the start of the second day, `to` the start of the third | Only the records of the second day, newest first | CON-15.15 |
| 22 | A rename, a move of a folder, a `set_grants` and a `create_folder` | `before` and `after` as CON-15.16 gives them; a `sign_in` has neither | CON-15.16 |
| 23 | A `delete` of a library panel; a `publish` asked of a 0.3.0 server | One record `delete_library_panel`; no record, `CYX_NOT_YET_AVAILABLE` | CON-15.17 |
| 24 | A server stops with its chain open; Maintenance of another server closes it | `chain_closed` with the closer's `server` and `object` `log` naming the chain; `verify` passes | CON-15.11 |
| 25 | Someone who can write to the store but has no signing key replaces a day's chains and its `day_closed` | `verify` fails on the signature | CON-15.13 |
| 26 | The day close | One line of the technical log with the event `activity_day_closed` | CON-15.12 |
| 27 | From 0.15.0: each act of CON-15.8 done through the program door | One record each, with `door` `program` and `program` | CON-15.1, CON-15.8 |
| 28 | A `create_folder`, a `rename` and an `import` | No field of the record holds a value of a dashboard, a filter value or a member; the import names the draft, never the content of the file | CON-15.2 |
| 29 | From 0.5.0: storage refuses the record of a publish | Nothing is published; `CYX_ACT_UNAVAILABLE` | CON-15.4 |
| 30 | From 0.5.0: two servers publish the same draft at once | Two records `attempted`; delivered as one `done` and one `not_done` | CON-15.4 |
| 30a | From 0.5.0: a definition downloaded; one refused because the person lacks `download_definition` | One record `done` with the version downloaded, written before the file is answered; one `refused` | CON-15.4, CON-15.16, CON-15.18 |
| 31 | From 0.14.0: `ceyx install` adds a map resource | A record with `actor.kind` `operator`, `command` `install` and `door` `command` | CON-15.7 |
| 32 | 13 refused acts of one person in one minute, the first with `CYX_HTTP_ROUTE_NOT_FOUND` | 10 records `refused`; then one `refusals_summed` `refused` with that code and `count` 3, written with the next record of the server or when its chain closes | CON-15.9 |
| 33 | `DELETE /me/sessions/{session}` with a handle of 64 lowercase hexadecimal digits that is not a live session of the person; with the handle `abc` | `sessions_ended` `refused` with `CYX_HTTP_ROUTE_NOT_FOUND` and `object` of kind `session`; no record | CON-15.9 |
| 33a | A reader sends 14 `rename_folder` in one minute on a folder they may only view | 14 times `CYX_LIB_NOT_ALLOWED`; 10 records `rename_folder` `refused` with `object` of kind `folder`, and one `refusals_summed` with `count` 4 | CON-15.9, CON-15.18 |
| 33b | A person sends `rename` on a pattern hidden from them, and on an identifier no item has | Two records that differ only in `record_id`, `at`, `request_id`, `previous` and `object.id`: `CYX_LIB_NOT_FOUND`, `kind` `dashboard`, no `version` | CON-15.18 |
| 33c | An `import` with a folder the person may not create in; a `rename` with an old `on`; a `create_folder` with a name taken | One record `import` `refused` naming the folder; no record; no record | CON-15.18 |
| 34 | Storage refuses the record of a sign-in; of a sign-out | The new session ended again and "Could not sign in"; the session stays ended; `CYX_ACT_UNAVAILABLE`, each | CON-15.4 |
| 35 | A back-channel logout that ends 2 sessions of one person; one that ends none | One `sign_out` with `door` `server` and no `object`; no record | CON-15.4 |
| 36 | The `day_closed` of 2026-06-30 | `object` of kind `log` with `id` `activity/2026-06-30/joined` | CON-15.12 |

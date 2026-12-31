# 11.6 Library and access (continued): the routes of Administration

The routes of the areas of Administration of 0.3.0 (ADM-3.5, ADM-3.7, ADM-3.8, ADM-3.11,
ADM-3.12), their bodies and answers, and which code refuses each act. It continues
[`library-and-access.md`](library-and-access.md); the screens are in
[`interface/navigation-administration.md`](../interface/navigation-administration.md).

## CON-67 The routes of Administration

- **CON-67.1.** **The closed list.** The routes under `/api/v1/admin` are these, and no
  other (CON-27.1). Each answers `Cache-Control: no-store`. A person is named in a path by the
  name of their sequence (STO-2.3), its 64 lowercase hexadecimal digits; a session by its
  `handle` (CON-44.2).

| Route | Body | Answer | Action | From |
|---|---|---|---|---|
| `GET /admin/people` (`order`, `after`) | — | A page (`library-requests.md`) of `ceyx.admin_person` (CON-67.3) | `people` | 0.3.0 |
| `GET /admin/people/{person}/sessions` | — | `ceyx.sessions` (CON-44.2); `current` is `true` only for the session of the request itself, as in CON-44.2 | `people` | 0.3.0 |
| `DELETE /admin/people/{person}/sessions/{session}` | — | 204; the act `sessions_ended` | `people` | 0.3.0 |
| `POST /admin/people/{person}/forget` | — | 204; the act `forget_person` (CON-19.3, STO-9.4) | `people` | 0.3.0 |
| `GET /admin/personal_folders` (`after`) | — | A page of `ceyx.admin_personal_folder` (CON-67.4), unused first | `library_admin` | 0.3.0 |
| `GET /admin/health` | — | `ceyx.health` (CON-67.5) | `operate` | 0.3.0 |
| `POST /admin/activity/verify` (`from`, `to`) | — | `ceyx.activity_verification` (CON-67.6) | `activity` | 0.3.0 |
| `GET /admin/activity/download` (`from`, `to`) | — | The records of the range (CON-67.7) | `activity` | 0.3.0 |

- **CON-67.2.** **What Administration uses that is not under `/admin`.** The area Folders
  (ADM-3.5) uses the routes of folders (CON-27.1); the area Library (ADM-3.8) uses
  `GET /folders` and `GET /entries`, which, for a person with `library_admin`, deliver every
  folder and entry of the installation, personal folders and the trash bin of everyone
  included; reassigning a personal folder is the act `reassign_personal_folder` of
  `POST /folders/{folder}/acts`. The area Activity (ADM-3.11) reads with
  `GET /activity` (CON-15.15).
- **CON-67.3.** **`ceyx.admin_person`.** One person as the area People shows them (ADM-3.7):

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract`, `contract_version` | string | Yes | `ceyx.admin_person` |
| `person` | 64 lowercase hexadecimal digits | Yes | The name of their sequence (STO-2.3) |
| `id` | object | Yes | Their identity, `issuer` and `subject`, as CON-16.23 gives it: what `GET /activity?person=` (CON-15.15) and `reassign_personal_folder` take |
| `name`, `email` | string | No | As `ceyx.person` holds them (CON-19.5) |
| `last_sign_in` | date | Yes | As `ceyx.person` holds it |
| `role` | `reader`, `author` or `administrator` | No | The role of the token of their newest session alive (ROL-1); absent when no session is alive, since roles are never stored (CON-19.1) |
| `groups` | array of 0 to 100 strings | No | "Groups used": of the groups of that token, those the configuration names (`roles`, `roles.shareable_groups`), in the order of the configuration; absent with `role` |
| `sessions_alive` | integer | Yes | 0 to 100 |
| `personal_folder` | object | No | `folder` (its `id`, CON-17) and `last_used` (date); absent when the person has none (ROL-10.1) |

  `order` is `name` (CNV-4.3, in the language of the administrator; the default; a person
  without `name` comes after every named person, by `person`) or `last_sign_in` (latest first, a tie within a day by `person`); a page holds 50 people. A forgotten person is not listed.
- **CON-67.4.** **`ceyx.admin_personal_folder`.** One personal folder (ROL-8.3): `folder`,
  `owner` (`person`, `id` as in CON-67.3, `name`), `last_used` (date) and `unused` (boolean: true when `last_used`
  is older than `keep.unused_personal_folders`, CFG-6.10). The list holds every personal folder;
  the unused ones come first, oldest first, then the others by `last_used`, oldest first.
- **CON-67.5.** **`ceyx.health`.** What the area Health shows in 0.3.0 (ADM-3.12), each part
  read when the route is asked, never stored:

| Field | Type | Detail |
|---|---|---|
| `contract`, `contract_version` | string | `ceyx.health` |
| `identity_provider` | object | `state` (`reachable` or `unreachable`) and `checked_at` (instant): the last read of its discovery document (ADM-6.1) |
| `identity_providers` | array of 1 to 8 objects | From 0.4.0: one for each entry of `identity.issuers`, in its order: `id`, `name` (1 to 253 characters), `state` and `checked_at` as above (REL-5.8); `identity_provider` describes the first |
| `accipiter` | object | From 0.5.0, only when the configuration has the table `accipiter`: `state` (`reachable` or `unreachable`) and `checked_at` (instant), of its `/readyz` (ADM-4.1); `version` (`MAJOR.MINOR.PATCH`), the one its capabilities state, or the configured one until they are read; and `supported` (boolean): inside the compatibility matrix |
| `storage` | object | `state` (`writable`, `read_only` or `unreachable`), `last_proof_at` (instant, STO-4.2) and `clock_offset_seconds` (integer, rounded to the second, STO-4.5) |
| `read_only` | boolean | ADM-6.6 |
| `servers` | array of 1 to 64 objects | Each server alive (STO-7.5): `name`, `version`, `configuration` (the hash of STO-7.5) and `last_sign_of_life` (instant), by `name`. `name` is `server.name` for the server that answers and the feed identity (CFG-2.15) for each other server |
| `configurations_differ` | boolean | True when two servers alive of the same version have different hashes (ADM-2.4); two versions alive are never a difference (CFG-1.5) |
| `feeds_lag_seconds` | integer | The age of the last feed round of the server that answers (`ceyx_feeds_round_age_seconds`, ADM-6.11), in whole seconds rounded down |
| `index` | object | `entries` (integer) and `memory_bytes` (integer), of the server that answers (STO-5.7) |
| `damage` | array of 0 to 100 objects | What the reads of the server that answers found damaged since it started (STO-3.1), held in memory: `found_at` (instant), `sequence` (its name) and `finding` (a code of the registry), newest first |
| `damaged` | integer | The number of damaged objects of the last `done` step of verification (STO-11.6, CON-53.3); absent before the first |
| `limits` | object | `requests_per_minute` (ADM-5.1) and `servers_alive` (the count that shares it, ADM-5.6) |

- **CON-67.6.** **Verifying the chains from the screen.** `POST /admin/activity/verify` checks
  the days from `from` to `to` (query parameters, dates; the request has no body; at most 31 days, `to` not before `from`) as
  `ceyx activity verify` does (CON-15.12), on the server that answers, and answers
  `ceyx.activity_verification`: `outcome` (`whole` or `broken`), `days` (the count checked) and,
  when broken, `first_problem`: `day`, `chain` (the name of its sequence), `record_id` when a
  record is named, and `what` (`missing_record`, `altered_record`, `missing_day` or
  `signature`). `missing_day` and `signature` name the digests sequence, `activity/digests`, as `chain`; the others name the chain `activity/<day>/<server>`. The findings of CON-15.12 map onto `what` so: a day without its digest or a gap in the digests is `missing_day`; a chain missing or not listed, a chain not closed or a wrong count is `missing_record`; a broken `previous` is `altered_record`; a signature that does not verify is `signature`. The first problem is the first finding in the order of days, then of chains by name. A range out of bounds answers `CYX_HTTP_PARAMETER_INVALID` at `/to`. It writes
  nothing and is not an act.
- **CON-67.7.** **Downloading a range.** `GET /admin/activity/download` answers the records of
  the days from `from` to `to` (at most 31 days) as `application/x-ndjson`: one
  `ceyx.activity_record` per line, as a reader receives it (CON-15.4), oldest first, with
  `Content-Disposition: attachment; filename="ceyx-activity-<from>-<to>.ndjson"`. The answer is
  streamed, never held whole in memory. It counts among the 100 requests in course of its connection
  until it ends, and stops reading storage as soon as its answer is closed (STO-3.17). It is not an
  export: it holds no business data (CON-15.2) and is not recorded.
- **CON-67.8.** **Which code refuses.** A person without the action of a route of CON-67.1 is
  refused with `CYX_ADM_NOT_ADMINISTRATOR` (ADM-3.1). The refusal of the two acts is recorded
  (ADM-1.2, CON-15.9): `DELETE /admin/people/{person}/sessions/{session}` as `sessions_ended`, with `object` of kind `session`, and `POST /admin/people/{person}/forget` as `forget_person`, with no `object`; the refusal of a read of CON-67.1 is not recorded. A person without `activity` who asks `GET /activity` for
  someone else is refused with `CYX_ACT_NOT_ALLOWED` (CON-15.5). An act of the folders and
  entries, an administrator's included, is refused with `CYX_LIB_NOT_ALLOWED` when the action
  is missing on that folder (CON-16.11, CON-17.10). A `{person}` or `{session}` that does not
  exist answers 404 `CYX_HTTP_ROUTE_NOT_FOUND`.
- **CON-67.9.** **One's own activity.** A person reads their own records at the screen
  `/activity` (NAV-15.7), from `GET /activity` with `person`, themselves, which needs `own_activity`
  (CON-15.5).
- **CON-67.10.** **The contracts of this chapter.** `ceyx.admin_person`,
  `ceyx.admin_personal_folder`, `ceyx.health` and `ceyx.activity_verification` enter the closed
  list of names with their schemas, examples and test kit on a specification branch paired
  with the issue of the routes of Administration (CIN-3.11), since the generated types cannot
  change without the code that fills them; on that branch the row of `/admin` of CON-27.1 also
  names `DELETE` and points to this list, since a test reads that table against the code.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A Reader asks each route of CON-67.1 | `CYX_ADM_NOT_ADMINISTRATOR` each; one `refused` record for each of the two acts, none for a read | CON-67.1, CON-67.8 |
| 2 | `GET /admin/people` of 120 people, `order=last_sign_in` | Pages of 50, 50 and 20; latest sign-in first; a forgotten person absent | CON-67.3 |
| 3 | A person with no session alive | No `role` and no `groups`; `sessions_alive` 0 | CON-67.3 |
| 4 | A person whose token holds a group the configuration does not name | That group absent from `groups` | CON-67.3 |
| 5 | An administrator ends the phone session of another person | 204; that session ends on every server; one record `sessions_ended` | CON-67.1 |
| 6 | `POST /admin/people/{person}/forget` | 204; the step `forgotten`; their sessions end; one record `forget_person`; the person no longer listed | CON-67.1 |
| 7 | A `{person}` that does not exist; a `{session}` of someone else | 404 `CYX_HTTP_ROUTE_NOT_FOUND` each | CON-67.8 |
| 8 | Personal folders last used 200, 100 and 10 days ago, with the default keeping time | The first two `unused`, the oldest first; then the third | CON-67.4 |
| 9 | Two servers alive with different configurations | `configurations_differ` true; both in `servers` with their hashes | CON-67.5 |
| 9a | Accipiter reachable with a version outside the matrix; no table `accipiter` in the configuration | `supported` false; no member `accipiter` | CON-67.5 |
| 10 | `verify` of 7 whole days; of a range where one record was altered | `whole`, `days` 7; `broken` with `altered_record` and its `record_id` | CON-67.6 |
| 11 | `verify` and `download` of 32 days; `to` before `from` | `CYX_HTTP_PARAMETER_INVALID` at `/to` each | CON-67.6, CON-67.7 |
| 12 | `download` of 3 days with 10 000 records | 10 000 lines, oldest first; the file name of CON-67.7; no record written | CON-67.7 |
| 12a | `download` of 31 days over a slow store, closed during the first day | No read of storage begins after the one in course; its place in the connection is free | CON-67.7 |
| 13 | An administrator lists `GET /entries?trash=true` | The items in the trash bin of everyone, personal folders included | CON-67.2 |
| 14 | A person reads `GET /activity` without `person` | Their own records only | CON-67.9 |

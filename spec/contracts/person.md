# 11.6 Library and access (continued): person

The record of a person. It continues [`library-and-access.md`](library-and-access.md).

## CON-19 `ceyx.person`

- **CON-19.1.** The minimum Ceyx keeps about a person (ROL-8.4), and what that person set for
  themselves. It is never used to decide a permission: roles and groups come from the token at
  each sign-in (ROL-1). The fields are in CON-19.5; nothing else about a person is stored
  besides their sessions (STO-7), their personal views (CON-16.19), their personal folder and
  their activity records (CON-15).
- **CON-19.2.** A person reads and changes only their own `preferences`, `favorites`, `pinned`
  and `recent` (`favorites`, ROL-2.5; preferences need no action). Others see of a person
  only the name, where the interface shows who did something on an item they may see.
- **CON-19.3.** Forgetting a person. Someone with `people` can erase a person's record: name,
  e-mail, preferences, favorites, pinned items, recents and personal views go, and their
  sessions end. History and the activity log keep the stable identifier only, shown as
  "former member". The act is recorded (`forget_person`).
- **CON-19.4.** A favorite, a pinned item or a recent that points to something the person may
  no longer see is left out of what they receive, without saying why; it is kept, and shows
  again if access returns.
- **CON-19.5.** The fields of `ceyx.person`:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract`, `contract_version` | string | Yes | `ceyx.person` |
| `id` | object | Yes | `issuer` and `subject` of the identity provider (a person as CON-16.23): stable, not the e-mail |
| `name`, `email` | string | No | Copied from the identity provider at each sign-in, to show who published or who has a draft open; 1 to 200 and 1 to 320 characters |
| `last_sign_in` | date | Yes | The day, not the instant |
| `preferences` | object | Yes | CON-19.6; only what differs from the defaults |
| `favorites` | array of `id` | No | Entries and folders; at most 500; in the person's order |
| `pinned` | array of `id` | No | Items pinned to the side bar of the application (NAV-2); at most 20 |
| `recent` | array | No | The last dashboards opened, newest first: 50 [Default], at most 200, as `limits.recent_dashboards` says (CFG-7.15); each `id` (the dashboard, required), `current_visit` (required) and `previous_visit`, each an object of `at` (instant) and `publication` (the `manifest_id` of CON-9.12, 1 to 200 characters) (CON-19.7), and `left_at`, the identifier of the stored state in which the person last left it (CON-8.6, 1 to 64 characters; NAV-3.20) |

- **CON-19.6.** The preferences. Each has a default, so an empty object is valid; a value
  outside its list is refused with `CYX_PERSON_PREFERENCE_INVALID`:

| Preference | Type | Default | Detail |
|---|---|---|---|
| `language` | `es` or `en` | The first language of the browser that the interface has, else the installation's | Language of the interface (NAV-6.5) |
| `formats` | locale, in the form `language` (CON-1.23) | From the browser at first sign-in, among the closed list in capabilities | Separators, grouping, date order (DSG-4.5) |
| `theme` | `light`, `dark`, `system` | `system` | DSG-1 |
| `high_contrast` | `system`, `on`, `off` | `system` | DSG-1.6; its precedence is DSG-1.8 |
| `reduced_motion` | `system`, `on` | `system` | DSG-7.3. There is no `off`: the system setting is never overridden toward more motion |
| `patterns` | boolean | `false` | Series told apart by patterns as well as color (VIS-14.7) |
| `density` | `comfortable`, `compact` | Absent: the dashboard's `look.density` applies | DSG-5.4 |
| `default_navigation` | `tabs`, `side_bar`, `pages`, `long_page` (NAV-3.23) | Absent: the author's | The layout the person prefers where the author did not fix it |
| `navigation` | map dashboard `id` → layout, as `default_navigation` | Empty | The layout chosen for one dashboard; at most 200, oldest dropped |
| `side_bar` | object | Open, standard width | `width` (integer pixels, 200 to 480), `collapsed` (boolean), and `dashboards`, a map dashboard `id` → `pinned_tabs` (at most 10 tab `id`, in the order pinned); at most 200 dashboards, oldest dropped (NAV-3.14, NAV-3.27). A dashboard entry may also hold `open_groups` (at most 200 group `id`), written by 0.1.0: it is read and kept as it is, never used, and Ceyx never writes a new one; it leaves with the next major version of `ceyx.person` (CON-1.15) |
| `shortcuts` | object | Defaults of NAV-10 | `single_key` (boolean, default `true`: `false` turns every one-key shortcut off) and `map`: command code (an `id`, the `code` of `commands` in capabilities, CON-12) → a combination written as NAV-10.5 writes it (`Ctrl+K`, `Alt+Page Down`), or `off` (NAV-10.4), 1 to 40 characters; at most 200 |
| `editor` | object | Standard widths | `left_width` (the area of Add and Structure) and `right_width` (Properties), integer pixels, 200 to 480 each (EDT-2.1, EDT-2.2) |
| `start_views` | — | — | Not a preference: "my start" is the `start` of a personal view (CON-16.10) |

- **CON-19.7.** Visits. Opening a dashboard (CON-9.10) is a visit when at least 30 minutes
  [Default] passed since `current_visit.at`, or there is none; a visit moves `current_visit` to
  `previous_visit` and sets `current_visit` to the instant and the `publication` of the
  opening. "What changed" compares with `previous_visit` (CHG-1.2); with none, or when the
  dashboard fell out of `recent`, it is not offered (`no_earlier_visit`, CON-10.12). A public
  visitor has no visits.
- **CON-19.8.** Preferences follow the person, not the device: they are read at sign-in and
  written when changed, one write per change at most every 2 seconds: a change made less
  than 2 seconds after the last write was sent waits, the changes that wait are sent together
  in one `PATCH /me` when the 2 seconds end, and a later change of the same preference
  replaces the one that waits. A write that fails keeps its changes for the next one
  (CON-13.11). A preference never
  overrides a system accessibility setting toward less accessibility (DSG-1.8).
- **CON-19.9.** A person's own record is changed without an activity record (CON-15.1); a
  change is made on the state read (`on`) and a stale one answers `CYX_PERSON_STATE_CHANGED`,
  which the browser resolves by reading again (`GET /me`) and sending once more, on the state
  read, only the changes that were refused.
- **CON-19.10.** Limits (constants): the document is at most 256 KiB; the counts of CON-19.5
  and CON-19.6. Over a count that has no "oldest dropped" rule: `CYX_PERSON_TOO_MANY`.
- **CON-19.11.** Reading the document and changing it. A stored record is read with the
  findings of CON-1.19 (`CYX_CON_*`): a preference outside its list or range is
  `CYX_CON_VALUE_INVALID` at its place, a count over its limit `CYX_CON_LIMIT`. The codes of
  this chapter answer a change: a preference the schema refuses, or a `formats` locale outside
  the closed list of capabilities, is `CYX_PERSON_PREFERENCE_INVALID`; a favorite or a pin over
  its limit is `CYX_PERSON_TOO_MANY`; a count with an "oldest dropped" rule drops the oldest
  and is never refused.

## CON-44 `ceyx.sessions`

- **CON-44.1.** The answer of `GET /me/sessions` (CON-27.3): the sessions of the person who
  asks, from every server, each as SGN-4.6 shows it. It needs `own_activity` (ROL-2.5) and is
  never kept by a cache (`Cache-Control: no-store`).
- **CON-44.2.** The fields:

| Field | Type | Detail |
|---|---|---|
| `contract`, `contract_version` | | `ceyx.sessions` |
| `sessions` | list of 0 to 100 objects | Ordered by `last_used`, latest first, then by `handle` |
| `sessions[].handle` | 64 lowercase hexadecimal digits | The name of the session's sequence (STO-2.3): the SHA-256 of its identifier, never the identifier |
| `sessions[].kind` | `person` or `screen` | SGN-4.9 |
| `sessions[].device` | `computer`, `tablet`, `phone` or `unknown` | SGN-4.15 |
| `sessions[].started`, `sessions[].last_used` | instant | SGN-4.2, to the minute |
| `sessions[].current` | boolean | True only for the session that asks |

- **CON-44.3.** `DELETE /me/sessions/{session}`, where `{session}` is a `handle`, ends that
  session as SGN-4.3 ends one, on every server, and answers 204. A handle that is not one of the
  person's own sessions answers 404 `CYX_HTTP_ROUTE_NOT_FOUND`, the same as one that does not
  exist (PRI-8). Ending the current session signs out of this device: its 204 also clears the
  session cookie, as `POST /signout` does, and sends no one to the provider (that is
  "Sign out" of the person's menu).
- **CON-44.4.** Limits (constants): the document is at most 64 KiB; a person with more than
  100 sessions sees the 100 used last.

## CON-46 `ceyx.person_change`

- **CON-46.1.** **The state read.** `GET /me` and `PATCH /me` carry the step number of the
  person's sequence as a strong `ETag` (CON-29.6), `"0"` for a person whose record has no step
  yet. That number is the `on` of a change (CON-19.9).
- **CON-46.2.** **The body of `PATCH /me`** is `ceyx.person_change`: `on`, an integer from 0,
  and `person`, the `ceyx.person` read with the person's changes made to it. Only
  `preferences`, `favorites` and `pinned` are taken from it, each whole; `id`, `name`,
  `email`, `last_sign_in` and `recent` are the server's and are never taken from a change. The
  body is read with its schema, and its findings answer in this order. First, any finding
  outside `/person/preferences`, other than `CYX_CON_LIMIT` under `/person/favorites` or
  `/person/pinned`, answers all the findings of CON-1.19 (`CYX_CON_*`). Otherwise any
  `CYX_CON_LIMIT` answers `CYX_PERSON_TOO_MANY` (CON-19.11): too many favorites or pinned
  items, or more entries than allowed in `navigation`, `side_bar.dashboards`, `pinned_tabs` or
  `shortcuts.map`. Otherwise a finding under `/person/preferences` answers
  `CYX_PERSON_PREFERENCE_INVALID`. Nothing is stored.
- **CON-46.3.** **A preference equal to its default** is not stored (CON-19.5): `theme`,
  `high_contrast` and `reduced_motion` `system`; `patterns` `false`; `shortcuts.single_key`
  `true`; `side_bar.collapsed` `false`; an empty `navigation`, `shortcuts.map` or
  `side_bar.dashboards`; and an object left with no member. `language`, `formats`, `editor` and
  `side_bar.width` are stored as sent, since their default is not one fixed value.
- **CON-46.4.** **The answer** of an accepted change is 200 with the `ceyx.person` stored and
  its new `ETag`. A stale `on` answers `CYX_PERSON_STATE_CHANGED` and stores nothing.

- **CON-46.5.** **A person with no record** (CON-46.1) reads with `GET /me` the record sign-in
  would write (SGN-3.20): `id` of the session, `last_sign_in` the UTC day the session started,
  empty `preferences`, and nothing else (a session keeps no name or e-mail, SGN-4.2).
- **CON-46.6.** **What the person cannot see is kept.** The `favorites` and `pinned` of a change
  replace only those the person received (CON-19.4). The server keeps, after them, the stored
  ones it left out, in their stored order; a limit of CON-19.5 counts both. So a change never
  erases a favorite or a pin the person can no longer see.
- **CON-46.7.** **An `id` of `favorites` or `pinned`** names a folder or an entry: no `id` is
  both (CON-16.10, CON-17.8). The server reads it against the tree of folders, then the
  entries; one that names nothing the person may see, existing or not, is kept and left out as
  CON-19.4 says, so a change never tells what exists (PRI-8).
- **CON-46.8.** **`recent` in 0.3.0** is always empty: a recent is written by opening a dashboard
  (CON-19.7), which enters in 0.5.0.

## Errors

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_PERSON_PREFERENCE_INVALID` | A preference has a value outside its list or range | `invalid_document` | This preference value is not accepted. | CON-19.6 |
| `CYX_PERSON_STATE_CHANGED` | The person's record changed since the state the change names | `conflict` | Your settings changed in another window. | CON-19.9 |
| `CYX_PERSON_TOO_MANY` | More favorites or pinned items than the limit | `limit` | The limit of items was reached. | CON-19.10 |
| `CYX_PERSON_NOT_FOUND` | A person asked by someone with `people` does not exist, or the record of a forgotten person is changed (CON-61.3) | `not_found` | Person not found. | CON-19.3 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A person's role is changed in the identity provider; their stored record is not | The new role applies at the next sign-in; nothing of the record decides it | CON-19.1 |
| 2 | A person asks for another person's record | Only the name, and only on items they may see | CON-19.2 |
| 3 | A person is forgotten | Record, views and sessions gone; history shows "former member"; a `forget_person` record exists | CON-19.3 |
| 4 | A favorite whose folder the person can no longer view | Left out, no reason; shown again when access returns | CON-19.4 |
| 5 | `formats` set to a locale outside the list of capabilities | `CYX_PERSON_PREFERENCE_INVALID` | CON-19.6 |
| 6 | `shortcuts.single_key` set to `false` | No one-key shortcut acts | NAV-10.4 |
| 7 | System reduced motion on; `reduced_motion` is `system` | Motion reduced; no value turns it back on | CON-19.6, CON-19.8 |
| 8 | A dashboard opened at 9:00, 9:10 and 15:00 | Two visits; `previous_visit` is 9:00 after the third opening | CON-19.7 |
| 9 | First opening of a dashboard, then "What changed" | Not offered: `no_earlier_visit` | CON-19.7 |
| 10 | The 51st dashboard opened | The oldest recent is dropped | CON-19.5 |
| 11 | Two windows change two preferences at once | Both end applied; no preference lost | CON-19.9 |
| 12 | Sign-in on a second device | The same preferences apply | CON-19.8 |
| 13 | A record with `theme` `sepia`; `reduced_motion` `off`; a side bar `width` of 600 | `CYX_CON_VALUE_INVALID` at `/preferences/theme`, `/preferences/reduced_motion`, `/preferences/side_bar/width` | CON-19.6, CON-19.11 |
| 14 | A record with 501 favorites; 21 pinned items; 51 recents; 11 pinned tabs of one dashboard | `CYX_CON_LIMIT` at `/favorites`, `/pinned`, `/recent`, that dashboard's `pinned_tabs` | CON-19.5, CON-19.11 |
| 15 | A record without `preferences`; `last_sign_in` written as an instant | `CYX_CON_FIELD_MISSING` at `/preferences`; `CYX_CON_VALUE_INVALID` at `/last_sign_in` | CON-19.5 |
| 16 | A change of `theme` to `sepia`; the 501st favorite added | `CYX_PERSON_PREFERENCE_INVALID`; `CYX_PERSON_TOO_MANY` | CON-19.11 |
| 17 | A person with sessions on a phone and on a computer asks `GET /me/sessions` from the computer | `ceyx.sessions` with two entries, the computer's first and `current` true only for it; no identifier, token or header in it | CON-44.1, CON-44.2 |
| 18 | `DELETE /me/sessions/{handle}` of the phone's session | 204; the phone's next request is answered as signed out; its streams receive `session_ended` | CON-44.3 |
| 19 | `DELETE /me/sessions/{handle}` of another person's session; of 64 zeros | 404 `CYX_HTTP_ROUTE_NOT_FOUND` both, the same answer | CON-44.3 |
| 20 | A person with 101 sessions | 100 entries, without the one used first | CON-44.4 |
| 21 | `GET /me` for a person with no record; then a first change on `0` | `ETag: "0"`; 200 with the record and `ETag: "1"` | CON-46.1, CON-46.4 |
| 22 | A change whose `person` has another `name` and a `recent` added | Only `preferences`, `favorites` and `pinned` are stored; `name` and `recent` stay as they were | CON-46.2 |
| 23 | A body with `contract` `ceyx.person`; a change of `theme` to `sepia` | `CYX_CON_*` findings; `CYX_PERSON_PREFERENCE_INVALID` | CON-46.2 |
| 24 | `theme` changed to `system` | The stored record has no `theme` | CON-46.3 |
| 25 | Two windows change on the same `on` | The first is stored; the second answers `CYX_PERSON_STATE_CHANGED` and stores nothing | CON-46.4 |
| 26 | A change with a wrong `recent` and a refused `theme`; a favorite that is not an `id`; a refused `theme` and 501 favorites; 201 entries of `navigation`; a refused `theme` alone | `CYX_CON_*` findings with every finding; `CYX_CON_*`; `CYX_PERSON_TOO_MANY`; `CYX_PERSON_TOO_MANY`; `CYX_PERSON_PREFERENCE_INVALID`; nothing stored in each | CON-46.2 |
| 27 | A change with `patterns` `false`, `shortcuts.single_key` `true`, an empty `navigation` and a `language` | The stored record has no `patterns`, `shortcuts` or `navigation`, and keeps the `language` | CON-46.3 |
| 28 | `GET /me` for a person with no record | 200 with `id` of the session and no `name` or `email`, `last_sign_in` the day the session started, empty `preferences`; `ETag: "0"` | CON-46.5, CON-46.1 |
| 29 | `DELETE /me/sessions/{handle}` of the current session | 204 that clears the session cookie; no redirection | CON-44.3 |
| 30 | A person with favorites A, B, C loses access to B and sends favorites C, A, D | Stored C, A, D, B; received C, A, D; B shows again when access returns | CON-46.6, CON-19.4 |
| 31 | 499 favorites received and 2 kept unseen; a change that adds one | `CYX_PERSON_TOO_MANY` | CON-46.6 |
| 32 | A favorite naming a folder, one naming an entry, one naming nothing, one naming an entry of someone else | The first two received; the last two kept and left out, alike | CON-46.7 |
| 33 | `GET /me` on a server of 0.3.0 after any use | No `recent` | CON-46.8 |

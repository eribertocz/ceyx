# 11.5 Service: capabilities, error, event

What the server says about itself, how it reports a failure and what it tells without being
asked. The activity record (CON-15) is in [`activity.md`](activity.md).

## CON-12 `ceyx.capabilities`

- **CON-12.1.** What this Ceyx can do for the identity that asks. The interface is built from
  it: the command palette, the list of panel types, the places of each type, the options of
  the editor. A program reads the same document to know what it may write. What is not in it
  cannot be done; what is in it works.
- **CON-12.2.** It depends on who asks. A reader does not receive the edit operations; the
  public receives only what a public link needs (`may`, `limits`, `languages`, `panel_types`
  without options, `export_formats`). It never reveals what exists for others.
- **CON-12.3.** The document has an identity (CON-1.5) and says until when it may be kept
  (`keep_until`); the browser asks again when it changes (`capabilities_changed`, CON-14.9)
  and revalidates by identity (CON-29.6). It holds nothing of the model or of the business, no
  address of another system and no name of a person.
- **CON-12.4.** A test proves it true both ways: every panel type, option, operation, action
  and limit it lists is accepted by the server, and nothing the server accepts is missing
  from it.
- **CON-12.5.** The fields of `ceyx.capabilities`:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract`, `contract_version` | string | Yes | `ceyx.capabilities` |
| `ceyx_version` | string | Yes | Semantic version of this Ceyx |
| `keep_until` | instant | Yes | CON-12.3; at most 5 minutes ahead [Default] |
| `contracts` | array | Yes | Each `ceyx.*` contract: the versions supported and, for one about to stop, the date (CON-1.17) |
| `accipiter` | object | Yes | CON-12.6 |
| `role` | enum | Yes | `public`, `reader`, `author` or `administrator` |
| `may` | array of enum | Yes | CON-12.7 |
| `administration` | array of enum | For an administrator | The areas of the Administration screen this person sees (ADM-3.1, ADM-3.4): `folders`, `public_links`, `people`, `library`, `resources`, `modules`, `activity`, `health`. Never sent to a person who is not an administrator |
| `scopes` | array of enum | For a program | `ceyx:read`, `ceyx:edit` (SGN-8.3): what the token narrows `may` to |
| `panel_types` | array | Yes | Each type: its places (what each accepts and how many), its options with default and allowed values, its minimum and suggested size per size class (LAY-1.12), and the equivalent place in each other type, used by `set_panel_type` (EDT-5.4) |
| `size_classes` | array | Yes | The size classes and their thresholds (LAY-1.12), and the thresholds of PRF-3 the browser applies (marks drawn as vector, marks moved) |
| `operations` | array | With `edit` | The edit operations accepted (CON-5.2), each with its fields |
| `operators` | array | Yes | The filter operators and the field types each fits (CON-3.6) |
| `intent` | object | With `edit` | The purposes accepted and `rules_version` of the completion (CON-4.2) |
| `suggestion` | object | With `edit` | `rules_version` of the chart suggestions (CHT-5.3) |
| `check` | object | With `edit` | `rules_version` and the list of rules with code, level and stage (CON-6.7, 11.9) |
| `design_defaults` | object | Yes | The sets available and the current one (CON-2.3) |
| `palettes`, `themes`, `typefaces` | arrays | Yes | What the design system and the administrator offer: palettes `ceyx`, `soft`, `vivid`, `color_safe` (DSG-3.10) and `company` when configured (DSG-3.11); themes `light`, `dark`, `high-contrast-light`, `high-contrast-dark`; typefaces `sans`, `serif`, `condensed`, `mono` and `company` when installed (DSG-1, DSG-3, DSG-4.8) |
| `unicode_version` | string | Yes | The Unicode version of the door Text, used by search and order (CNV-4): a constant of that door |
| `export_formats` | array of enum | Yes | `csv`, `xlsx`, `parquet`: the ones this identity may ask for; empty without `export`. With them, whether a long export is possible (CON-11.3) |
| `link_hosts` | array of host names | Yes | The hosts a link of a text or a button may name (ADM-2.2; CON-3.3). Empty: no outside link |
| `limits` | object | Yes | CON-12.8 |
| `languages` | object | Yes | Languages of the interface (`es`, `en`); the closed list of `formats` locales (DSG-4.5); language and `formats` in use |
| `commands` | array | Yes | The commands of the palette for this person: code, the action or screen each opens, its default shortcut, and `navigation` (boolean: it only navigates; CON-22.9) |
| `host` | array | No | The pieces of other modules mounted for this person (11.7) |

- **CON-12.6.** `accipiter` holds what Ceyx found: the Accipiter version and contract
  versions, whether they are in the compatibility matrix (ADM-4), and for the person who asks
  the `functions` Accipiter grants them (`query`, `discover`, `background`…, by their
  scopes; Accipiter DIS-7.1). It is read with a valid token of that person, never at
  start: before the first person signs in, only the configured version is known. The
  interface hides what a missing function forbids (long exports without `background`).
- **CON-12.7.** `may` lists exactly the names of the actions of ROL-2.5 this identity may do
  somewhere, narrowed for a program by its scopes (ROL-2.3). ROL-2.5 is the only list; this
  contract defines no other. Whether an action is allowed on one folder or item is told by
  that item (`may` of `ceyx.entry` and `ceyx.folder`, CON-16.10, CON-17.8).
- **CON-12.8.** `limits` holds three groups, each a name and a number:

| Group | Holds |
|---|---|
| `contracts` | Every limit of CON-1.13, per contract (the constants of each contract's limits rule) |
| `use` | The limits of use of this person in Ceyx (ADM-5): requests per minute, calls and asks at once (CON-9.16), running exports (CON-11.8), import sizes (EXP-7.4), personal views per dashboard (CON-16.19) |
| `accipiter` | What Accipiter reports for this person's lane (Accipiter LIM-11.1): `concurrent_requests`, `requests_per_minute`, `max_rows`, the interactive time, and whether a quota is spent. Ceyx sizes its queue from them (CON-9.13) |

- **CON-12.9.** Limits of the document (constants): 1 MiB; 200 commands; 100 panel types.
- **CON-12.10.** A person's capabilities are computed from their session (role, groups) and
  from `accipiter.capabilities` read with their token, kept at most `keep_until`. A change of
  role or of grants reaches them as CON-14.9 says.
- **CON-12.11.** For a public link the `accipiter` limits are those of the public identity
  (one user of Accipiter for every visitor, CON-18.12).
- **CON-12.12.** **The fields by version.** Each field of CON-12.5 is filled from the version
  that brings its function; before it, the field has the value below, so a reader never meets a
  field that is missing when CON-12.5 requires it, and never meets one that names what does not
  exist (RDM-4.1). The schema of each version allows exactly the values of this table.

| Field | Filled from | Its value before |
|---|---|---|
| `contract`, `contract_version`, `ceyx_version`, `keep_until`, `role` | 0.2.0 | — |
| `contracts` | 0.2.0: one entry for each of `ceyx.capabilities`, `ceyx.error`, `ceyx.event`, `ceyx.installation`, `ceyx.person` and `ceyx.sessions`, with `contract`, `major` (integer) and, for one about to stop, `stops` (a date). 0.3.0: every `ceyx.*` contract the HTTP door of the version sends or receives (CON-27), never a stored form (CON-48 to CON-61): the 19 contracts `ceyx.access_preview`, `ceyx.activity_record`, `ceyx.activity_verification`, `ceyx.admin_person`, `ceyx.admin_personal_folder`, `ceyx.capabilities`, `ceyx.design_tokens`, `ceyx.entry`, `ceyx.error`, `ceyx.event`, `ceyx.folder`, `ceyx.health`, `ceyx.installation`, `ceyx.library_request`, `ceyx.page`, `ceyx.person`, `ceyx.person_change`, `ceyx.sessions` and `ceyx.sign_out`, in that order, each of major 1. 0.5.0: also `ceyx.check_report`, `ceyx.dashboard`, `ceyx.entry_version`, `ceyx.opening`, `ceyx.panel_request` and `ceyx.panel_result`, all in alphabetical order; each enters with the first route that carries it | — |
| `accipiter` | 0.5.0: `version`, the configured version (ADM-4.1, CFG-4.3), or `0.0.0` when it is not written (REL-3.7). 0.8.0: `in_matrix`, `contract_versions` and `functions` from Accipiter with the person's token (CON-12.6) | `version` `0.0.0`, no `in_matrix`, `contract_versions` empty and `functions` empty: 0.2.0 has no key `accipiter.version` |
| `may` | 0.2.0: the names of ROL-2.5 whose function exists in this version; in 0.2.0 only `own_activity`, for every role but `public`. 0.3.0 adds, as the role allows: `view` (to list folders and entries, ROL-9.2; opening a dashboard comes in 0.5.0), `favorites`, `create` (by import), `organize`, `delete`, `endorse`, `folders`, `grant`, `personal_folder`, `library_admin`, `activity`, `people`, `operate` (Health). 0.5.0 adds `receipt`, `edit` (to read the draft and ask for its check; saving enters in 0.10.0), `publish` and `download_definition` | — |
| `administration` | 0.3.0: `folders`, `people`, `library`, `activity`, `health`; each other area from its version in ADM-3.4 | Absent |
| `themes` | 0.2.0: the four themes | — |
| `languages` | 0.2.0: `interface` (`es`, `en`), `locales` (the closed list of DSG-4.12), `language` and `locale` in use | — |
| `unicode_version` | 0.2.0 | — |
| `design_defaults` | 0.7.0 | `sets` empty and no `current` |
| `panel_types` | 0.5.0: `kpi`, the name alone; its places, options and sizes enter with the editor (0.10.0) | Empty |
| `palettes` | 0.6.0 (`ceyx`); 0.15.0 (the others, DSG-3.10, DSG-3.11) | Empty |
| `size_classes`, `commands`, `typefaces` | 0.7.0 | Empty |
| `export_formats` | 0.8.0 | Empty |
| `operators`, `limits` | 0.9.0 | Empty; `limits` with its three groups empty |
| `operations`, `suggestion`, `check` | 0.10.0 | Absent |
| `link_hosts` | 0.10.0 | Empty |
| `intent`, `scopes` | 0.15.0 | Absent |
| `host` | 0.17.0 | Absent |

## CON-13 `ceyx.error`

- **CON-13.1.** Every failure is an error with a code of Ceyx's registry
  (`reference/error-codes.md`, generated). No error without a code, no free-text error. A
  check proves the code emits nothing outside the registry. A published code never changes
  meaning and is never reused.
- **CON-13.2.** Nothing leaks. A message never holds a data value, a filter value, a name of
  the model the person may not see, a query, an address, a path or a token (PRI-15). The
  technical detail goes only to the log, tied to `request_id`.
- **CON-13.3.** Classes, each with one meaning for the interface (ERR-2 gives the meaning, the
  HTTP status and what is shown): `invalid_document`, `not_signed_in`, `not_allowed`,
  `not_found`, `conflict` (someone changed it first, in Ceyx), `model_changed` (a broken
  reference), `limit` (too large, too many), `too_many_requests`, `timeout`, `cancelled`,
  `unavailable` (Accipiter or storage cannot be reached), `receipt_invalid`,
  `not_yet_available`, `internal`.
- **CON-13.4.** What does not exist and what belongs to someone else give the same answer,
  `not_found`, with the same body and the same timing class, for dashboards, views, stored
  states, openings, links, library panels, folders and exports.
- **CON-13.5.** Errors of Accipiter and Menura keep their own code in `upstream`; Ceyx never
  renames or groups them. Ceyx adds its class so the interface knows what to show (ERR-3). An
  Accipiter `conflict` is never Ceyx's `conflict`.
- **CON-13.6.** The interface writes the words. For each code the browser has a text in each
  language of the interface and what the person can do next; the English `message` is for
  programs and logs. A test fails when a code has no text in a language.
- **CON-13.7.** An unexpected failure becomes `CYX_INTERNAL`, with `request_id` and no detail.
  The server does not stop because one request failed.
- **CON-13.8.** Every door gives the same code and class for the same failure.
- **CON-13.9.** The fields of `ceyx.error`:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract`, `contract_version` | string | Yes | `ceyx.error` |
| `code` | string | Yes | A code of the registry: `CYX_<AREA>_<NAME>`, or one of the two general codes (CNV-2.2) |
| `class` | enum | Yes | One of CON-13.3 |
| `source` | enum | Yes | `ceyx`, `accipiter` or `menura` |
| `message` | string | Yes | The fixed English text of the code |
| `request_id` | uuid | Yes | Identifier of this request in Ceyx (ERR-6.1), made by the randomness and clock ports; with it an administrator finds the technical detail |
| `location` | object | No | `pointer`: where in the document sent, as a JSON Pointer; for an edit, also `operation` (its position) |
| `accepted` | list ≤ 100 | No | When known and not secret, the values or the limit that would have been accepted; each item a string, an integer or a boolean (CON-1.9, CON-1.12) |
| `limit` | id | No | With `CYX_CON_LIMIT`: the identifier of the limit (CON-1.13) |
| `available_in` | string | With `CYX_NOT_YET_AVAILABLE` | The version that brings the function, `MAJOR.MINOR.PATCH` (RDM-4.1, CON-26.7) |
| `findings` | array of `ceyx.error` | No | When one document has several problems, all of them, in a fixed order (CON-1.19); at most 100. Absent with one problem. The top-level `code`, `class`, `location`, `accepted` and `limit` are those of the first finding; each item is a whole `ceyx.error` document, without `findings`, and the members HTTP adds (CON-30.1) are only at the top |
| `findings_omitted` | integer 1 to 2^53 − 1 | No | With `findings`, when more than 100 were found: how many were left out (CON-1.19) |
| `upstream` | object | With `source` not `ceyx` | Accipiter's `code`, `class`, `request_id`, `location` and `diagnostics` (Accipiter ERR-2.2, ERR-2.3), unchanged; `location` is given only after Delivery: a pointer into a query is translated by the planner to the panel field it came from, or left out |
| `retry_after_seconds` | integer | In `too_many_requests` and `unavailable` | From 1. For an upstream error, Accipiter's own value |
| `retried` | boolean | No | `true` when the server already retried the call (PRF-5.1); the browser then does not retry it by itself (PRF-5.5) |

- **CON-13.10.** Over HTTP an error is the body `application/problem+json` (ERR-2.1) with the
  status of its class (CON-30). Inside a panel call it travels in the answer of its ask, and
  the call itself succeeds (CON-32).
- **CON-13.11.** `retry_after_seconds` is obeyed, never shortened. Ceyx waits and tries again
  by itself only as PRF-5 says, and never for `ACC_LIM_QUOTA`, `ACC_JOB_USER_QUOTA` or
  `ACC_IDN_TOO_MANY_FAILURES`: these show their own text with the time to wait.
- **CON-13.12.** Limits (constants): 64 KiB; 100 findings; depth 4.

## CON-14 `ceyx.event`

- **CON-14.1.** What the server tells without being asked, over one stream per Ceyx session
  and window, or per program token (CON-33). An event says that something changed and names
  it; it never carries a result, a definition or a value. The receiver then asks for what it
  needs.
- **CON-14.2.** Each event has `id`, `event`, `at` and the identifiers it concerns. `id` is an
  opaque cursor: a position in each feed the server follows (STO-5), never a counter of one
  server. A receiver that reconnects, to any server, gives the last `id` it saw and receives
  the replayable events it missed (CON-14.9), at most 100; when more were missed, or the
  cursor is older than the feed still kept, or it cannot be read, it receives `resync` and
  asks for the state again. A stream that lost its connection reconnects after a random delay
  of 0 to 10 seconds (CON-33). No event is required for correctness: a receiver that hears
  nothing is still right after asking.
- **CON-14.3.** A person receives only events about what they may see, after Delivery.
  `draft_opened` names a person only to those who may edit that draft.
- **CON-14.4.** With several servers, an event born in one reaches the streams held by the
  others through the feed, as a notice (STO-5.11), within 5 seconds as STO-5.3 measures it. While
  storage cannot be read, STO-5.10 applies.
- **CON-14.5.** The fields of `ceyx.event`:

| Field | Type | Required | Detail |
|---|---|---|---|
| `id` | string | Yes | The cursor; at most 512 characters |
| `event` | enum | Yes | One name of CON-14.9 |
| `at` | instant | Yes | From the clock port |
| `about` | object | No | Only for `library_changed`: `folder` and only it (CON-14.13) |
| `published` | object | No | Only for `version_published`, from 0.5.0: `dashboard` and `version`, the identity of the version published now (CON-14.14) |
| `newer` | object | No | Only for `data_published`, from 0.5.0: `open`, the opening that is behind, and `changed`, `data`, `model` or `both`, what is newer than in it (CON-14.7, DSH-7.5) |
| `detail` | object | No | Only for `session_ending`: `seconds_left` (integer) and `end` (`idle` or `longest`) (SGN-4.7) |
| `read_only` | boolean | No | Only for `read_only_changed`, from 0.4.0: whether the server that sends it is read-only (REL-6.4) |

- **CON-14.6.** When a session ends, every stream of it receives `session_ended` and is
  closed within the same 5 seconds, together with its panel calls and downloads; a running
  export ends in error (EXP-6.4). The stream of a program is closed at the `exp` of the token
  that opened it.
- **CON-14.7.** `data_published` has one source: each server asks Accipiter's news of the
  session (`GET /v1/sessions/current/news`) at the interval of PRF-6.19, with the newest live
  session it holds and never once per opening. An opening is behind when that answer says that data or
  model changed, or when it pinned another publication or model than that session.
  Accipiter pushes nothing. After a reconnection the server
  compares again instead of replaying.
- **CON-14.8.** `session_ending` is computed by the server that holds the stream, from the
  session record, with the lead times of SGN-4.7, and again at each connection. Its
  `seconds_left` is the whole seconds left, rounded down; when the warnings of both ends are
  due, only the one of the end that comes first is sent.
- **CON-14.9.** The events:

| Event | Says | Carrier | Replayed | The interface |
|---|---|---|---|---|
| `version_published` | A dashboard has a new published version | Feed | Yes | Shows "new version"; the reader changes when they choose (NAV-8) |
| `draft_changed` | The draft the person has open was changed by another session | Feed notice (STO-5.11) | Yes | Offers to bring the changes; an edit made meanwhile follows CON-5.6 |
| `draft_opened`, `draft_left` | Another author opened or left the same draft | Presence notices (STO-7.3) | No | Shows who is there (EDT-20.4) |
| `proposal_ready` | A program left a proposal on the draft | Feed notice (STO-5.11) | Yes | Shows the changes one by one |
| `data_published` | Accipiter has a newer publication, of data or of the model, than the one of an opening of the current data; one of a past moment (DSH-7.7) gets none | News of Accipiter (CON-14.7) | No | Raises the new data notice (DSH-7.5); figures stay as they are until the person updates |
| `export_ready`, `export_failed` | A long export finished | The server that polls the job (EXP-6.7); feed notice (STO-5.11) | Yes | Offers the download or shows the error |
| `capabilities_changed` | Capabilities, permissions or the person's catalog changed | Feed | Yes | Asks for them again |
| `library_changed` | What a folder the person may view holds, or the folder itself, changed (CON-14.13) | Feed | Yes | The list of that folder says that it changed and offers to show it (NAV-21.17), and the tree reads it at the next opening of a folder (NAV-18.1); nothing on the screen changes by itself |
| `session_ending` | The person's session is about to end | Session record (CON-14.8) | No | The warning of SGN-4.7; unsaved work is not lost |
| `session_ended` | The session ended | Feed | No | Shows sign-in over the page (SGN-10) |
| `read_only_changed` | Whether the server that holds the stream is read-only: first in every stream, and when it changes (from 0.4.0) | The stream itself | No | Shows the line of REL-6.3, or takes it away |
| `resync` | Events were missed and cannot be replayed | The stream itself | No | Asks again for everything it shows that an event could have changed |

- **CON-14.10.** Limits (constants): an event is at most 2 KiB; at most 4 streams per session,
  a fifth is refused with `CYX_EVENT_TOO_MANY_STREAMS`, with a wait of 60 seconds (the longest
  reconnection delay of CON-33.4).
- **CON-14.11.** The first events. From the first version with a stream, the stream carries
  `capabilities_changed`, `session_ending`, `session_ended` and `resync` as CON-14.9 says; each
  other event of CON-14.9 enters with the function that causes it: `library_changed` in 0.3.0; `version_published` and `data_published`
  in 0.5.0.
- **CON-14.12.** The carriers of the first events. A server that holds streams of a session
  reads that session again when a notice `session_step` names it (STO-5.11, STO-7.7), and the
  server that wrote the step does so at once, without waiting for its feed. When the step ends
  the session, it sends `session_ended` on each of those streams and closes them (SGN-4.3).
  When the step holds another role or other groups than those the server held, a change of
  roles at renewal included (SGN-6.6), it sends `capabilities_changed`. A step that changes
  only "last used" or the tokens sends nothing.
- **CON-14.13.** **The events of the library** (0.3.0). Their carrier is the feed record "done"
  of the act (STO-3.15, step 5), which every server reads (CON-14.4); the server that made the
  act sends them on its own streams at once.
  1. After `set_grants`, or an act on the tree of folders (CON-17.10) that changes who may see
     or do what, every stream of a session whose groups gained or lost a level on some folder
     (the `effective` of before against after), and of every administrator, receives
     `capabilities_changed`.
  2. After an act of CON-16.12, CON-16.11 or CON-17.10, every stream of a session that may view
     the folder before or after the act receives `library_changed` with that folder in
     `about.folder`: one event per folder, so a move names the folder left and the folder
     reached in two events. A personal folder's events go only to its owner.
  3. Within one second, a stream receives each of these events at most once per folder; more
     are joined into one.
- **CON-14.14.** **The event of a new version** (0.5.0). After `publish` (CON-16.7), every stream of a
  session that may view the dashboard receives `version_published` with the version published
  now, by the carrier of CON-14.13 and beside its `library_changed`; `restore` makes a draft
  and sends none. Within one second a stream receives it at most once
  per dashboard, with the last version.

## CON-43 `ceyx.installation`

- **CON-43.1.** What the browser receives before a session (S9): the values the sign-in page,
  the notice screens and the frame need before anyone is signed in. It is served by
  `GET /installation` (CON-27.3) to anyone, with no session and no header of CON-29.1, with
  `Cache-Control: no-cache`; it holds nothing that is not shown on the sign-in page.
- **CON-43.2.** The fields. Those marked "If set" are absent when their key is not configured
  (`null` is never written, CON-1.12); the others are required:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract`, `contract_version` | | Yes | `ceyx.installation` |
| `name` | text(64) | If set | `brand.name`; absent: the frame shows "Ceyx" (ADM-10.3) |
| `logo_light`, `logo_dark` | path | If set | `/brand/{identity}` of the logo written again (ADM-10.2). Without `logo_dark` the dark themes use `logo_light` |
| `scale` | list of 9 colors `#rrggbb` | If set | The brand scale of DSG-2.5, lightest first; absent without `brand.color` |
| `typeface` | list of 2 to 4 objects | If set | Each `weight` (`regular` or `bold`), `style` (`normal` or `italic`), `file` (`/brand/{identity}`) and, when DSG-4.11 sets one, `size_adjust` (the percentage DSG-4.11 gives, without the sign and always with its two decimals, as `97.50`); absent without `brand.typeface` |
| `help` | https address | If set | `help.address` (CFG-9.5) |
| `development` | boolean | Yes | `server.development` (ADM-8.8) |
| `language`, `locale` | language; locale | Yes | `language.default` and `language.locale` (CFG-9.1, CFG-9.2) |
| `issuers` | list of 2 to 8 objects | If several | From 0.4.0: the `id` and the `name` (1 to 253 characters) of each entry of `identity.issuers`, in its order (REL-5.8); absent with one |

- **CON-43.3.** `GET /brand/{identity}` serves the bytes of a logo or a typeface file, where
  `{identity}` is the 64 lowercase hexadecimal digits of the SHA-256 of the bytes served. The
  answer is `immutable` with a year of cache (ADM-8.7), has the type of the file and the policy
  of "Any other file" (ADM-8.9), and needs no session. Any other identity answers
  `CYX_HTTP_ROUTE_NOT_FOUND` (CON-26.5).
- **CON-43.4.** **A failed sign-in reaches the screen.** When `GET /signin` or
  `GET /signin/return` fails, Ceyx answers the page of SGN-3.18, which navigates to
  `/#signin` followed by `?code=`, the code of the error, `&request=`, the request identifier
  (CON-13), and, for `CYX_SIGN_TOO_MANY_ATTEMPTS` only, `&retry=`, the seconds to wait. The
  page navigates with `<meta http-equiv="refresh">`, so no script runs on it. The fragment is
  never sent to a server nor logged. The application reads it once, removes it from the
  address, and shows the screen of SGN-10.1 for the code: `CYX_SIGN_TOO_MANY_ATTEMPTS` "Too
  many attempts", `CYX_SIGN_NO_ROLE` "No role", every other code "Could not sign in". A
  fragment that does not have this form is ignored.

## Errors

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_EVENT_TOO_MANY_STREAMS` | A session opens more event streams than the limit | `too_many_requests` | Too many open windows receive events. | CON-14.10 |

`CYX_INTERNAL` and `CYX_NOT_YET_AVAILABLE` are in ERR-4.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Every panel type, option, operation, action and limit in capabilities | Accepted by the server; nothing accepted is missing | CON-12.4 |
| 2 | Capabilities of a reader, of an author, of the public | `may` holds exactly the names ROL-2.5 gives each; the reader has no `operations` | CON-12.2, CON-12.7 |
| 3 | A program with `ceyx:read` for an author | `may` has no `edit`, `create` or `publish`; `scopes` says why | CON-12.7 |
| 4 | Capabilities asked before any person signed in | `accipiter` holds only the configured version | CON-12.6 |
| 5 | A person without `accipiter:background` | `functions` lacks it; long exports are not offered | CON-12.6 |
| 6 | A text link to a host outside `link_hosts` | Refused by the check | CON-3.3 |
| 7 | A dashboard of someone else and one that does not exist | Same class, body and timing class | CON-13.4 |
| 8 | An Accipiter error with `location` and `diagnostics` | `upstream` keeps code, class, `request_id`, `location` and `diagnostics` | CON-13.9 |
| 9 | Any error message, with hostile values in the request | No value, name, address or token in it | CON-13.2 |
| 10 | `ACC_LIM_QUOTA` with 5 hours to wait | Shown with its time; no automatic retry | CON-13.11 |
| 11 | An unexpected failure | `CYX_INTERNAL`, `request_id`, no detail; the server keeps serving | CON-13.7 |
| 12 | The same failure through the web door and the program door | Same code and class | CON-13.8 |
| 13 | A version is published on server 1 while a reader's stream is on server 2 | `version_published` within 5 seconds | CON-14.4 |
| 14 | A stream reconnects to another server with its last `id` after missing 3 feed events | Receives the 3, once each | CON-14.2 |
| 15 | A stream reconnects after missing 101 events, or with a cursor older than the feed kept | `resync` | CON-14.2 |
| 16 | Accipiter adopts a new publication | Each opening on the older one gets `data_published` within one interval of PRF-6.19 plus 5 seconds; one news request per server per round | CON-14.7 |
| 17 | The administrator ends a person's sessions | `session_ended`; streams, panel calls and downloads closed within 5 seconds | CON-14.6 |
| 18 | A program's stream reaches the `exp` of its token | Closed | CON-14.6 |
| 19 | `draft_opened` for a reader of the dashboard | Not delivered | CON-14.3 |
| 20 | A receiver that ignores every event and asks again | Sees the correct state | CON-14.2 |
| 21 | Server A ends a session whose stream is held by server B | B reads the session on the notice `session_step`, sends `session_ended` and closes the stream | CON-14.12 |
| 22 | A renewal on server A brings a group that changes the role; B holds a stream of that session | B sends `capabilities_changed` | CON-14.12 |
| 23 | A step that changes only "last used" | No event | CON-14.12 |
| 24 | `GET /installation` without a cookie, with brand name, light logo and help address configured | 200, `ceyx.installation` with `name`, `logo_light` a `/brand/` path, no `logo_dark`, `help` set, `development` false; `Cache-Control: no-cache` | CON-43.1, CON-43.2 |
| 25 | `GET /installation` with no table `brand` | No `name`, `logo_light`, `logo_dark`, `scale` nor `typeface` | CON-43.2 |
| 26 | `GET /brand/{identity}` of the light logo; with the identity of no file | The bytes, whose SHA-256 is the identity, `immutable`; 404 | CON-43.3 |
| 27 | `GET /signin/return` with an unknown `state` | The page of SGN-3.18 navigating to `/#signin?code=CYX_SIGN_FAILED&request=…`; no script in it | CON-43.4 |
| 28 | `GET /signin` over the start limit | The page navigating to `/#signin?code=CYX_SIGN_TOO_MANY_ATTEMPTS&request=…&retry=…` | CON-43.4 |
| 29 | The application opened at `/#signin?code=CYX_SIGN_NO_ROLE&request=r1`; at `/#signin?code=<script>` | The screen "No role" and the fragment removed; the screen "Could not sign in" | CON-43.4 |
| 30 | The capabilities of 0.2.0 for an author | `may` is `["own_activity"]`; `panel_types`, `palettes`, `commands` empty; no `operations`; no `accipiter.in_matrix`; valid against the schema | CON-12.12 |
| 31 | A capabilities document with the panel type `kpi_card`, or with `operations`, in 0.5.0 | Refused by its schema | CON-12.12 |
| 32 | Two servers; a person renames an entry of folder A through server 1 while a reader of A holds a stream on server 2 | `library_changed` with `about.folder` A on server 2 within 5 seconds as STO-5.3 measures it | CON-14.4, CON-14.13 |
| 33 | `set_grants` gives group G View on folder A; a session of G, a session of another group, an administrator | `capabilities_changed` to the first and the third; nothing to the second | CON-14.13 |
| 34 | An entry moved from A to B; a reader of A only; a reader of B only | Each receives one `library_changed` naming its folder | CON-14.13 |
| 35 | 30 renames in one folder within one second | One `library_changed` per stream for that folder in that second | CON-14.13 |
| 36 | An import into a personal folder | `library_changed` only to the owner's streams | CON-14.13 |
| 37 | Two versions of one dashboard are published within one second; a reader of its folder and a person who may not view it hold a stream | The reader receives one `version_published`, with the last version; the other person nothing | CON-14.14, CON-14.3 |
| 38 | News of Accipiter say that the model changed, and an opening pinned an older publication of data too | `data_published` with that opening in `newer.open`, and `newer.changed` `both` | CON-14.7, CON-14.5 |

## Verification

- Accipiter's errors (Accipiter ERR-1, ERR-2, read 2026-12-09) have a single registry, fixed
  English messages without data, one class per code, and carry `location` and `diagnostics`
  (Accipiter ERR-2.2, ERR-2.3); `retry_after_seconds` is mandatory in `rate_limited` and
  `unavailable` (Accipiter ERR-2.4). Ceyx follows the same form.
- Accipiter's capabilities need a valid token and depend on the identity (Accipiter DIS-7.1,
  DIS-7.2); its health addresses carry no version (API-9.3).
- Accipiter pushes no event: a newer publication is learned from the news of the session
  (Accipiter SES-5, SES-6.1).

# 11.6 Library and access (continued): requests and answers

The bodies the routes of the library take, the answer of `try`, the page of a list and its
parameters, search in 0.3.0, a folder deleted with its content, and a version of the history. It continues
[`library-and-access.md`](library-and-access.md); the routes are in CON-27.1.

## CON-62 `ceyx.library_request`

- **CON-62.1.** **One body for the library.** `POST /folders`, `POST /folders/{folder}/acts`,
  `POST /entries/{entry}/acts`, `POST /entries/{entry}/check`, `POST /search` and the ways of
  `POST /entries` other than `import` take `ceyx.library_request`. Its `request` names what is asked, and each route takes
  only these values; another value answers `CYX_HTTP_BODY_INVALID` (CON-26.3):

| Route | `request` |
|---|---|
| `POST /folders` | `create_folder` |
| `POST /folders/{folder}/acts` | `rename_folder`, `move_folder`, `delete_folder`, `recover_folder` (CON-66.3), `set_grants`, `reassign_personal_folder` |
| `POST /entries` | `create_dashboard` (with its `way`), `save_library_panel` |
| `POST /entries/{entry}/acts` | `rename`, `set_tags`, `move`, `publish`, `restore`, `delete`, `recover`, `endorse`, `remove_endorsement`, `download_definition` |
| `POST /entries/{entry}/check` | `check` (CON-6) |
| `POST /search` | `search` (CON-65) |

- **CON-62.2.** **The fields of `ceyx.library_request`.** Besides `contract`,
  `contract_version` and `request`, each request has exactly the fields of its row; any other
  is `CYX_CON_UNKNOWN_FIELD`. "On" is `on`, the `identity` of the entry or folder named by the
  path (CON-16.9); a name is 1 to 200 characters (CON-16.10, CON-17.8):

| `request` | Required | Optional |
|---|---|---|
| `create_folder` | `name` | `parent` (absent: at the top) |
| `rename_folder` | `on`, `name` | — |
| `move_folder` | `on` | `parent` (absent: to the top), `try` |
| `delete_folder`, `recover_folder` | `on` | — |
| `set_grants` | `on`, `grants`: the whole list, each `group` (1 to 256 characters) and `level` (`view`, `edit`, `manage`), at most 100 | `try` |
| `reassign_personal_folder` | `on`, `owner` (a person, CON-16.23) | — |
| `rename` | `on`, `name` | `description` (at most 2 000 characters; absent: none) |
| `set_tags` | `on`, `tags` (at most 20, each 1 to 50 characters) | — |
| `move` | `on`, `folder` | `try` |
| `delete`, `recover`, `endorse`, `remove_endorsement` | `on` | — |
| `search` | `text` (1 to 200 characters) | `kind`, `after`, `limit` (CON-65.1) |
| `create_dashboard` | `way`: `empty`, `from_pattern`, `from_metric`, `duplicate` or `copy_on_conflict` | The input of its way, with the version that brings it (CON-62.5) |
| `publish` | `on`, `draft`: the identity of the draft to publish | `note` (1 to 500 characters) |
| `restore` | `on`, `version`: an identity of the history | — |
| `download_definition` | `on` | `version`: an identity of the history (absent: the current draft) |
| `check` | `version`: the identity of the current draft or of a version of the history | `tab` or `panel`, not both (CON-6.6; absent: the whole dashboard) |
| `save_library_panel` | — | Its input, with the version that brings it (CON-62.5) |

- **CON-62.3.** **`try`.** `try` is accepted only by `move`, `move_folder` and `set_grants`
  (CON-17.4). With `true` the act is checked as if it were done, answers 200 with
  `ceyx.access_preview` (CON-63), changes nothing and writes no activity record. Absent or
  `false`, the act is done.
- **CON-62.4.** **The answer of an act.** An act that is done answers 200 with the document of
  its item after the act, `ceyx.entry` or `ceyx.folder`, and its `identity` as `ETag`
  (CON-29.6); `create_folder` answers 201 with the new `ceyx.folder`, and a creation of
  `POST /entries` 201 with the new `ceyx.entry` (CON-16.13). `delete` and `delete_folder`
  answer the item with its `trash`; `recover` and `recover_folder` answer it out of the trash
  bin. `download_definition` answers 200 with the file of EXP-7.11, and `check` 200 with
  `ceyx.check_report`; neither changes the item.
- **CON-62.5.** **A request of a later version.** A body that meets the schema and
  asks one of these before its version answers `CYX_NOT_YET_AVAILABLE` with that version in `available_in`
  (CON-26.7). It is answered after the session is checked and the body read, before the role
  is checked and before any item is read, and it is not recorded, as a route of a later
  version is not:

| Asked | Version |
|---|---|
| The `order` `opened` of `GET /entries` (CON-64.5) | 0.5.0 |
| `create_dashboard` with any `way` (EDT-3.1 to EDT-3.4, EDT-20.4) | 0.10.0 |
| The parameter `broken` of `GET /entries` (CON-16.17) | 0.10.0 |
| `save_library_panel` (EDT-6.1) | 0.15.0 |

  The input of each is specified, and checked, with the rule that brings it; until then the
  schema accepts any field beside `request` and `way`.
- **CON-62.6.** Limits (constants): a `ceyx.library_request` is at most 64 KiB; the texts and
  lists as CON-62.2.
- **CON-62.7.** **What a request names must be there.** A `version` that is not one of those its
  row allows, in a body or in the address of `GET /entries/{entry}/versions/{version}`, is
  `CYX_LIB_NOT_FOUND`: the answer never tells an identity that exists elsewhere from one that
  does not. A `draft` of `publish` that is not the current draft is `CYX_LIB_STATE_CHANGED`: the
  draft moved after the person saw it. `publish` when the draft is the published version, and
  `restore` of the version the draft already is, change nothing and are `CYX_LIB_WRONG_STATE`
  (CON-16.24). `on` is checked first, then `version` or `draft`, then the state, then the check.

## CON-63 `ceyx.access_preview`

- **CON-63.1.** **What `try` shows.** The answer of an act in `try` mode lists each group
  whose access changes: for `set_grants` and `move_folder`, on the folder and on each folder
  under it whose `effective` level for that group would change; for `move`, on the entry,
  whose level is the one of its folder before and after. A level absent is no access, so a
  group that gains access has only `after` and one that loses it only `before`. A change is
  listed only on a folder where the person who asks has `grant`, and for `move` only when they
  have `grant` on both folders (CON-17.6). Public links affected are listed with the links
  themselves (CON-18, 0.16.0).
- **CON-63.2.** **The fields of `ceyx.access_preview`:**

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract`, `contract_version` | string | Yes | `ceyx.access_preview` |
| `act` | enum | Yes | `move`, `move_folder` or `set_grants`: the act tried |
| `changes` | array | Yes | Each `group` (1 to 256 characters), exactly one of `folder` and `entry` (an `id`), and `before`, `after` or both (`view`, `edit`, `manage`), never equal; at most 1 000 |
| `changes_omitted` | integer | No | How many changes past the first 1 000 are not listed; absent when none |

- **CON-63.3.** **Order.** `changes` is ordered by the `id` of the folder or entry, then by
  `group`, both in the order of their code points, so the same tree and the same act give the
  same bytes (ENG-4.1).
- **CON-63.4.** Limits (constants): an access preview is at most 2 MiB; 1 000 changes.

## CON-64 `ceyx.page` and the parameters of a list

- **CON-64.1.** **Every list is a page.** Every route that answers a list answers 200 with
  `ceyx.page`: `items`, and `after` when more remain (CON-31.1). Each item is a whole document
  of the contract the route lists, with its own `contract` and `contract_version`:

| Route | Items |
|---|---|
| `GET /folders` | `ceyx.folder` |
| `GET /entries`, `POST /search` | `ceyx.entry`; also `ceyx.search_entry` in search, from 0.17.0 (CON-24) |
| `GET /entries/{entry}/versions` | `ceyx.entry_version` (CON-68) |
| `GET /activity` | `ceyx.activity_record` |
| `GET /admin/people` | `ceyx.admin_person` (CON-67.3) |
| `GET /admin/personal_folders` | `ceyx.admin_personal_folder` (CON-67.4) |

- **CON-64.2.** **The fields of `ceyx.page`:**

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract`, `contract_version` | string | Yes | `ceyx.page` |
| `items` | array | Yes | At most 200 documents, each of a contract of CON-64.1; empty when nothing is listed |
| `after` | string | No | The cursor of the next page (CON-31.2), 1 to 2 048 characters; absent on the last page |

- **CON-64.3.** **Query parameters.** A parameter of a list is `name=value` in the query
  string, each at most once, with the values of its rule; a value of a boolean parameter is
  `true` only, and `false` is written by leaving it out. `limit` is the decimal digits of an
  integer 1 to 200, 50 when absent (CON-31.3). An unknown parameter, a parameter given twice
  or a value outside its rule is refused before any item is read.
- **CON-64.4.** **`GET /folders`** (`parent`, `trash`, `after`, `limit`) lists the folders the
  person may view, in the order `name` of CON-16.4: with `parent`, only the folders directly
  in it; without, all of them. With `trash`, only the folders in the trash bin (CON-66.2).
- **CON-64.5.** **`GET /entries`** (`folder`, `kind`, `order`, `trash`, `broken`, `after`,
  `limit`) lists the entries the person may view (CON-16.4): with `folder`, only those
  directly in it; with `kind` (`dashboard`, `pattern` or `library_panel`), only of that kind;
  in the `order` `name` (when absent), `changed` or `opened`. Without `trash`, the entries out
  of the trash bin; with it, only those in it, and with `folder` those that came from it
  (`trash.from`).
- **CON-64.6.** Limits (constants): a page is at most 16 MiB and 200 items. A page ends before
  the item that would take it past 16 MiB, and `after` gives the rest: fewer items than `limit`
  never mean that the list ended, only the absence of `after` does.

## CON-65 Search in 0.3.0

- **CON-65.1.** **The request and the answer.** `POST /search` takes `ceyx.library_request`
  `search`: `text`, and optionally `kind` and `after`, and `limit` as CON-64.3. It answers a
  `ceyx.page` of `ceyx.entry`, at most `limit` items, in the order `name` of CON-16.4. A later
  page repeats the same body with `after` (CON-31.1).
- **CON-65.2.** **What is read.** Search finds an entry the person may view, out of the trash
  bin, whose name, description or tags match `text` (CNV-4). The names of tabs and the titles
  of panels of a draft count only for a person who receives the draft (`edit` on the folder,
  CON-16.10). The names of metrics and fields count with CON-16.15 (0.5.0).

## CON-66 A folder deleted with its content

- **CON-66.1.** **One act.** `delete_folder` sends to the trash bin, in one act, the folder,
  every folder under it and every entry they hold that is not in the trash bin already. All of
  them get the same `trash.since` and `trash.until`; each folder and entry under the folder
  deleted also holds `trash.with`, the `id` of that folder, and `trash.from`, its own folder
  before the act. An entry already in the trash bin keeps its own `trash`.
- **CON-66.2.** **What the trash bin shows.** The folder deleted is listed by
  `GET /folders` with `trash`; a folder whose `trash` holds `with` is not listed, and a read of
  it or an act on it answers `CYX_LIB_NOT_FOUND`. An entry with `with` is listed and may be
  recovered alone; its folder is then gone, so it goes to the personal folder of whoever
  recovers it (CON-16.8).
- **CON-66.3.** **Recovered as one.** `recover_folder` (`folders`, recorded, CON-15.8) on the
  folder deleted brings it back into its `trash.from`, or to the top when it has none or when
  that folder is itself in the trash bin, with
  every folder and entry still in the trash bin whose `trash.with` names it, each into its own
  `trash.from`, in one act. Its name is claimed among its new siblings first (CON-17.9):
  `CYX_LIB_NAME_TAKEN` recovers nothing.
- **CON-66.4.** **Removal as one.** When `trash.until` passes, the folder deleted and every
  folder and entry whose `trash.with` names it are removed together.

## CON-68 `ceyx.entry_version`

- **CON-68.1.** **One published version, as the history gives it.** `GET /entries/{entry}/versions`
  (`after`, `limit`) answers a `ceyx.page` of `ceyx.entry_version`, newest first, to whoever holds
  `view` on the entry. The history is read from the steps of the sequence `entries/<id>`
  (CON-48.1): each step whose `published` is not the one of the step before it is one version.
  Nothing more is stored for it, and no step of an entry is removed while the entry lives
  (STO-2.1).
- **CON-68.2.** **The fields of `ceyx.entry_version`:**

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract`, `contract_version` | string | Yes | `ceyx.entry_version` |
| `number` | integer | Yes | Its place in the history, from 1, the oldest |
| `identity` | identity | Yes | The version, named by `version` in CON-62.2 and in its address |
| `at` | instant | Yes | When it was published |
| `by` | person | Yes | Who published it (CON-16.23) |
| `note` | string | No | 1 to 500 characters |
| `summary` | `ceyx.change_summary` | No | What changed since the version before it, only for who holds `edit`; absent in the first version. From 0.10.0, with CON-7 |

- **CON-68.3.** **A version published again.** Restoring a version and publishing it gives a new
  item with its own `number`, `at`, `by` and `note` and the same `identity`: the history is never
  rewritten (CON-16.6).
- **CON-68.4.** Limits (constants): `number` is at most 1 000 000; a version without its `summary`
  is at most 16 KiB.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | `POST /folders/{folder}/acts` with `request` `rename`; `POST /search` with `delete` | `CYX_HTTP_BODY_INVALID` both | CON-62.1 |
| 2 | A `rename` with `try` `true`; a `set_tags` with 21 tags | `CYX_CON_UNKNOWN_FIELD` at `/try`; `CYX_CON_LIMIT` at `/tags` | CON-62.2, CON-62.3 |
| 3 | `move` of an entry in `try` mode from a personal folder to a folder where `finance` has `view` | 200 `ceyx.access_preview`: `finance` on the entry with `after` `view` only; the entry unchanged; no activity record | CON-62.3, CON-63.1 |
| 4 | `rename` done; `create_folder` done | 200 `ceyx.entry` with its new `identity` as `ETag`; 201 `ceyx.folder` | CON-62.4 |
| 5 | In 0.5.0: `create_dashboard` `empty`; `GET /entries?broken=true`; `save_library_panel`; `save_library_panel` by a person without `library` | `CYX_NOT_YET_AVAILABLE` with `available_in` 0.10.0; 0.10.0; 0.15.0; 0.15.0, no record in any | CON-62.5 |
| 6 | `set_grants` in `try` mode by someone with `grant` on the folder but not on a folder under it | Changes listed on the folder only | CON-63.1 |
| 7 | The same tree and `set_grants` tried twice | The same bytes; changes ordered by `id`, then `group` | CON-63.3 |
| 8 | A `set_grants` tried that changes 1 200 levels | 1 000 changes and `changes_omitted` 200 | CON-63.2, CON-63.4 |
| 9 | `GET /entries?folder=f_sales&limit=2` on a folder of 3 entries, then with `after` | `ceyx.page` of 2 items and `after`; then 1 item and no `after` | CON-64.1, CON-64.2 |
| 10 | `GET /entries?kind=report`; `?limit=201`; `?trash=false`; `?folder=a&folder=b`; `?colour=red` | Refused, nothing read | CON-64.3 |
| 11 | `GET /folders?parent=f_company` | The folders directly in `f_company` the person may view, by name | CON-64.4 |
| 12 | `GET /entries?trash=true&folder=f_sales` | Only the entries in the trash bin that came from `f_sales` | CON-64.5 |
| 13 | A search for a word in the title of a panel of a draft, by a reader with `view` and by an author with `edit` | The reader finds nothing by it; the author finds the entry | CON-65.2 |
| 14 | A search that matches an entry in the trash bin | Not found | CON-65.2 |
| 15 | `delete_folder` of a folder with a sub-folder and 3 entries, one already in the trash bin | One act; 2 entries and the sub-folder with `with`; the third entry's `trash` unchanged | CON-66.1 |
| 16 | `GET /folders?trash=true` after case 15; a read of the sub-folder | The folder deleted only; `CYX_LIB_NOT_FOUND` | CON-66.2 |
| 17 | `recover` of one entry of case 15, then `recover_folder` | The entry goes to the personal folder; the folder returns with its sub-folder and the other entry, one record `recover_folder` | CON-66.2, CON-66.3 |
| 18 | `recover_folder` when a sibling with the same name was created meanwhile | `CYX_LIB_NAME_TAKEN`; nothing recovered | CON-66.3 |
| 19 | The trash time of the folder of case 15 passes | The folder, its sub-folder and the entries with `with` are removed together | CON-66.4 |
| 20 | `POST /search?colour=red`; `GET /entries` with `limit` twice | `CYX_HTTP_PARAMETER_INVALID` at `/colour` and at `/limit`; nothing read | CON-31.5, CON-64.3 |
| 21 | `GET /folders?limit=200` of 200 folders, each with 100 grants to groups of 256 characters of 4 bytes | Pages of at most 16 MiB, each but the last with `after`; the 200 folders once each | CON-64.6 |
| 22 | `restore` and `GET` of an identity that is the version of another entry; `download_definition` of one that exists nowhere | `CYX_LIB_NOT_FOUND`, each with the same bytes but the request's own | CON-62.7 |
| 23 | `publish` with the `draft` of before a restore and the right `on`; `publish` when the draft is the published version; `restore` of the version the draft is | `CYX_LIB_STATE_CHANGED`; `CYX_LIB_WRONG_STATE` twice; nothing changed | CON-62.7 |
| 24 | `check` with `tab` and `panel`; `publish` with an empty `note` | `CYX_HTTP_BODY_INVALID`; `CYX_CON_VALUE_INVALID` at `/note` | CON-62.2 |
| 25 | An entry renamed, published, endorsed, published again and moved; its history with `limit` 1, then with `after` | Number 2, then number 1; no more | CON-68.1, CON-68.2 |
| 26 | Version 1 restored and published after version 2 | Three items; 3 and 1 have the same `identity`, each its own `at` and `by` | CON-68.3 |

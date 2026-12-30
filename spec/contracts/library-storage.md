# 11.11 Storage (continued): the library and the work of one server

What the library (CON-16, CON-17) and the work that one server does at a time (STO-7.4, STO-8,
STO-9, STO-11.7) store. It continues [`storage.md`](storage.md): the step that carries each
body is CON-37, the names of the sequences are in STO-2.3, and a content document is named by
its identity (STO-3.1).

Every document of this file is read strictly (CON-1.2). A body, or a content document, that
fails its contract or a check its chapter gives the reader is damaged: `CYX_STO_CORRUPT`
(CON-37.3), never used and never skipped (STO-3.7). A **content name** is an object of `sha256`
(the 64 lowercase hexadecimal digits) and `generation` (integer 0..999999), the two parts of
the object name of STO-3.1, as in CON-47.1; a step names content only through one. A **person**
is the object of CON-16.23 (`issuer` text(2000), `subject` text(255), both required). Each
chapter ends with its limits, constants of the contract version (CON-1.13).

## CON-48 `ceyx.entry_state`

- **CON-48.1.** The body of every step of the sequence of an entry, `entries/<id>` (STO-2.3),
  but its last step `removed` (CON-61): a step of kind `state` that holds what is stored of
  the item, whole (STO-3.10). It is written at the commit point (STO-3.15) of each act of
  CON-16.11, CON-16.12 and CON-17.7 on the item. An entry of kind `view` has no such sequence:
  personal views are named by the sequence of their owner (STO-2.1).
- **CON-48.2.** The fields:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract` | enum | Yes | `ceyx.entry_state` |
| `contract_version` | text(32) | Yes | `1.0.0` |
| `id` | id | Yes | The entry's `id` (CON-16.10); equal to the `<id>` of its sequence |
| `kind` | enum | Yes | `dashboard`, `pattern` or `library_panel` |
| `name` | text(200) | Yes | 1 to 200 code points (CON-16.10) |
| `description` | text(2000) | No | As CON-16.10 |
| `tags` | list ≤ 20 | No | Each text(50), of 1 to 50 code points (CON-16.10) |
| `folder` | id | Yes | The folder it is in (CON-16.10) |
| `first_version` | object | Yes | The content name of the first version of its draft (CON-5.14): the draft `drafts/<id>` is that version followed by its steps (STO-6.2) |
| `published` | object | No | The published version: `content` (its content name), `at` (instant) and `by` (person), required, and `note` (text(500)) |
| `draft` | object | No | The draft a restore made (CON-48.6): `content` (its content name), `at` (instant), `by` (person) and `after` (integer, 0 or more), all required |
| `trash` | object | No | As CON-16.10: `since`, `until` (instants) and `from` (id), required; and `with` (id), the folder whose deletion sent it there, when it was sent with its folder (CON-66.1); CON-66.3 recovers by it; and `by` (person, as `created.by`, required), who deleted it, or the folder it was sent with, for ROL-9.5. `by` is stored only: `ceyx.entry` does not deliver it |
| `endorsed` | object | No | As CON-16.10: `by` (person) and `at` (instant), both required |
| `uses` | list ≤ 1 000 | No | As CON-16.10, of the published version: each `id` (id) and `version` (identity) |
| `search` | object | No | What the index searches of the version indexed (CON-48.4) |
| `created` | object | Yes | `at` (instant) and `by` (person), both required |
| `changed` | instant | Yes | The `at` of the last act of CON-16.11, CON-16.12 or CON-17.7 that changed this state, set at its commit point; `created.at` until then. The order `changed` of CON-16.4 reads it |

- **CON-48.3.** What is not stored, and why. The `ceyx.entry` delivered (CON-16.10) is built
  from this body: `identity` is the identity (CON-1.5) of the body; `published.identity` is
  `sha256:` followed by the `sha256` of `published.content`; `draft` comes from the draft's
  sequence (STO-6.2): the identity of the version its last step gives, the `at` of that step
  and the person of its edit, or, when no step follows, those of `draft` (CON-48.6) or of
  `created`; absent when that identity is the published one; `may` is computed
  for the person who asks (ROL-2.5); `public` from the public links that pin the item
  (CON-18); `used_in` from the `uses` of the other entries the person may view, in the index;
  `model_state` per request (CON-16.16). None of them is a fact of the item alone: stored, each
  would go stale when a grant, a link, a draft, another entry or a catalog changes. `uses` is
  stored, as the names of `search`, so that the index reads one step and never a dashboard
  (STO-5.2). `dashboard`, `owner` and `start` belong to `view` only.
- **CON-48.4.** `search` holds, of the version indexed, `catalog`, a list ≤ 200 of the catalog
  items it uses (CON-3.2: `reference` text(500), required, and `id` text(200) when the version
  gives one), each once, in the order they first appear in the document; and `texts`, a list
  ≤ 200 of text(200): the names of its tabs, then the titles of its panels, in the order of the
  document (a library panel has its title only). The version indexed is the published one, or
  the first version while none is published: edits of a draft are not indexed (STO-5.6). The
  texts indexed follow the order of STO-5.12: name, description, tags, tab names, panel
  titles, 4 096 UTF-8 bytes in all. The writer takes the tab names, then the panel titles,
  whole, while the bytes of `name`, `description`, `tags` and of what it took stay within
  4 096, and leaves out every text from the first that does not fit; the index never cuts the
  description. The catalog items are not texts and do not count in the 4 096 bytes (STO-5.2
  lists them apart). `search` is absent when both lists would be empty.
- **CON-48.5.** Limits (constants): a body is at most 256 KB, which holds every field at its
  largest; depth 8; the texts and lists as CON-48.2 and CON-48.4 give them.
- **CON-48.6.** **A restored draft.** `restore` writes `draft`: `content` is the version restored,
  `at` and `by` are those of the act, and `after` is the number of the last step of `drafts/<id>`
  at that moment, 0 when it has none. From then on the draft is that content followed by the
  steps after `after` (STO-6.2); the steps up to it stay as history (STO-6.3) and are not
  applied. Only another `restore` replaces it. `publish` keeps it: without it the draft would be
  `first_version` again, and an entry just published would show a draft nobody wrote.

## CON-49 `ceyx.folder_tree`

- **CON-49.1.** The body of every step of the sequence `folders` (STO-3.13): a step of kind
  `state` that holds the whole tree. The folders are kept in parts (CON-50), content the body
  names, one part per bucket: the bucket of a folder is the first byte of the SHA-256 of the
  UTF-8 bytes of its `id`, 0 to 255. An act that changes one folder writes one part again and
  names the others as they were.
- **CON-49.2.** The fields:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract` | enum | Yes | `ceyx.folder_tree` |
| `contract_version` | text(32) | Yes | `1.0.0` |
| `parts` | list ≤ 256 | Yes | Each `bucket` (integer 0..255) and `content` (the content name of the `ceyx.folder_tree_part` of that bucket), both required, in increasing order of `bucket`, each bucket once. A bucket with no folder has no part; an empty list is a tree with no folder |

- **CON-49.3.** Why parts. A folder takes at most about 11 KB in canonical form (an `id` of 64
  characters, a name of 200 code points, a `parent`, and the `owner` of a personal folder, of
  2 000 and 255 code points). Held whole in the body, the 10 000 folders of CON-17.11 could
  reach 110 MB, far above the 5 MB of a step (CON-37.6). In parts they give 39 folders per part
  on average, at most about 430 KB of content each, and the body is at most 256 parts of about
  110 bytes, under 29 KB. A part of 64 MB (CON-50.4) holds about 5 800 folders of the largest
  size, and about 200 000 of a usual size: the limit is reached only near a million folders,
  a hundred times the measured size.
- **CON-49.4.** **Last used.** `last_used_on` of a personal folder (CON-50.3) is the UTC day of
  the last act of CON-16.11, CON-16.12 or CON-17.10 on an item or a folder in it, or that moved
  one into it or out of it, and of the last edit saved on a draft in it (STO-6.6): "last used"
  of CON-17.5 and of ROL-8.3, compared with `keep.unused_personal_folders` (CFG-6.10). Creating
  or reassigning the folder sets it to the day of that act. After the commit point of such an
  act or edit, and before it answers, the server creates the next step of `folders` with that
  day, unless the tree holds that day or a later one. This step is announced (STO-5.1) but is
  not part of the act: it writes no activity record and does not change the answer; on
  `conflict` it is made again on the new tree (STO-3.3); when storage fails it is left, and the
  next such act writes it.
- **CON-49.5.** Limits (constants): a body is at most 64 KB; depth 4.

## CON-50 `ceyx.folder_tree_part`

- **CON-50.1.** Content (STO-3.1) named by a `ceyx.folder_tree` (CON-49): the folders of one
  bucket, in increasing byte order of `id`. A folder's grants are not here but in its own
  sequence (CON-51); `effective` and `may` of `ceyx.folder` are computed for the person who
  asks (CON-17.6), and its `identity` is the identity (CON-1.5) of the `ceyx.folder` built from
  its part and its grants, with `grants` whole and without `effective`, `may` and `identity`.
- **CON-50.2.** The fields:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract` | enum | Yes | `ceyx.folder_tree_part` |
| `contract_version` | text(32) | Yes | `1.0.0` |
| `bucket` | integer 0..255 | Yes | The bucket of every folder of the part (CON-49.1) |
| `folders` | list ≤ 2 000 000 | Yes | 1 or more folders, each as CON-50.3. The count is bounded by the 64 MB of CON-50.4, never reached first: a folder takes at least 39 bytes |

- **CON-50.3.** A folder of `folders`:

| Field | Type | Required | Detail |
|---|---|---|---|
| `id` | id | Yes | The folder's `id` (CON-17.8) |
| `name` | text(200) | Yes | 1 to 200 code points; unique among the shared folders of its parent, compared as CNV-4.2 says (STO-3.13); a personal folder takes part in no such comparison (ROL-10.2) |
| `parent` | id | No | Absent at the top |
| `kind` | enum | Yes | `shared` or `personal` |
| `owner` | object | Only `personal`, and there required | The person whose folder it is |
| `last_used_on` | date | Only `personal`, and there required | CON-49.4 |
| `trash` | object | No | When the folder is in the trash bin, as in `ceyx.folder` (CON-17.8, CON-66): `since` and `until` (instants), required; `from` and `with` (ids), when present; and `by` (person, as `owner`, required), who deleted it, for ROL-9.5, stored only: `ceyx.folder` does not deliver it |

- **CON-50.4.** The reader of the tree reads every part the body names. The tree is damaged
  when a part's `bucket` differs from the one the body gives it or from the bucket of one of
  its folders; when the folders of a part are not in increasing byte order of `id`; or, over
  the whole tree, when an `id` appears twice, a `parent` names no folder, the parents form a
  cycle, or two shared folders of one parent have the same name (CNV-4.2). The depth (CON-17.8) is a
  [Default] and is checked by the acts, never on reading. Limits (constants): a part is at
  most 64 MB; depth 5 (a folder's `trash.by`). An act that creates, moves or renames a folder and would make its part
  pass 64 MB is refused with `CYX_LIB_TOO_MANY` (CON-17.11).

## CON-51 `ceyx.grants`

- **CON-51.1.** The body of every step of the sequence of a folder's grants, `grants/<id>`,
  `<id>` the folder's `id` (STO-2.3): a step of kind `state` written at the commit point of
  `set_grants` (CON-17.10), holding the whole list. A folder whose sequence has no step has no
  grants. A personal folder has none (CON-17.5): its sequence is never written. When the
  folder is deleted the sequence ends with `removed` (CON-61).
- **CON-51.2.** The fields:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract` | enum | Yes | `ceyx.grants` |
| `contract_version` | text(32) | Yes | `1.0.0` |
| `grants` | list ≤ 100 | Yes | What the folder adds (CON-17.8), in the order the act gave: each `group` (text(256), 1 or more code points) and `level` (`view`, `edit` or `manage`), both required. An empty list removes every grant |

- **CON-51.3.** Limits (constants): a body is at most 256 KB; depth 4; 100 grants.

## CON-52 `ceyx.name_claim`

- **CON-52.1.** The body of every step of a name claim, `names/<name>` (STO-3.12), a step of
  kind `state`. `<name>` is the 64 lowercase hexadecimal digits of the SHA-256 of these bytes,
  in UTF-8 and with nothing between: the folder's `id`; one line feed (0x0A); the item's `kind`
  (`dashboard`, `pattern` or `library_panel`); one line feed; and the item's name in NFC, then
  mapped by simple case folding (the mappings of status `C` and `S` of the Unicode file
  `CaseFolding.txt`), with its diacritics kept (CNV-4.2, CON-16.3). Unicode keeps NFC and case
  folding stable for every assigned character, so one name gives one claim in every version.
- **CON-52.2.** The fields:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract` | enum | Yes | `ceyx.name_claim` |
| `contract_version` | text(32) | Yes | `1.0.0` |
| `state` | enum | Yes | `claimed` or `released` |
| `item` | id | Only `claimed`, and there required | The `id` of the item that claims the name |

- **CON-52.3.** Step 3 of STO-3.12 creates a step `claimed`; the step of the item that commits
  names it in `claim` (CON-37.2); after it, the claim of the name the item left is released by
  a step `released`. Limits (constants): a body is at most 1 KB; depth 1.

## CON-53 `ceyx.work_step`

- **CON-53.1.** The body of every step of a work sequence, `work/<work>` (STO-7.4, STO-2.3), a
  step of kind `state`. `<work>` is `snapshots`, `day_close`, `cleaning` or `verification`;
  `work` repeats it, and a body whose `work` differs from its sequence's is damaged.
- **CON-53.2.** The fields:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract` | enum | Yes | `ceyx.work_step` |
| `contract_version` | text(32) | Yes | `1.0.0` |
| `work` | enum | Yes | `snapshots`, `day_close`, `cleaning` or `verification` |
| `snapshot` | object | Only `snapshots`, and there required | The content name of the `ceyx.snapshot` (CON-54) |
| `day` | date | Only `day_close`, and there required | The UTC day the turn closes (STO-8.4) |
| `phase` | enum | Only `cleaning` and `verification`, and there required | For `cleaning`, `condemn` (STO-9.5) or `delete` (STO-9.7); for `verification`, `start` or `done` (CON-53.3). Another value for its work is damaged |
| `condemned` | object | Only `cleaning`, and there required | The content name of the `ceyx.condemned` list (CON-56): the one the turn wrote, for `condemn`; the one of the `condemn` step before it, which the turn deletes from, for `delete` |
| `damaged` | integer 0..9007199254740991 | Only `phase` `done`, and there required | The number of damaged content objects the turn found (STO-11.6) |

- **CON-53.3.** When each step is written. A step of `snapshots`, and a step `condemn`, is
  created after the content it names (STO-3.4) and commits it. A step of `day_close`, a step
  `delete` and a step of `verification` take the turn and are created before its work: the
  `day_close` of `day` closes the open chains of that day, writes its joined day (CON-57) and
  then its digest (STO-8.4), and the day is closed once the digests sequence holds its
  `day_closed`; a `verification` `start` verifies every content object (STO-11.6), and the same
  turn then creates a step `done` with the number found. Health on every server shows the
  `damaged` of the last `done` step when it is above 0 (ADM-3.12); the names of the damaged
  objects, which hold only hashes and numbers (STO-10.3), go only to the log of the server that
  ran the turn (ADM-6.2, ADM-6.3).
- **CON-53.4.** **When the next step is due** (STO-7.4). On the taker's clock, `at` being the
  instant of the last step (CON-37.2); every period is far above the bound of STO-4.5:
  1. `snapshots`: when `at` plus `storage.snapshot_every` has passed, or when the feeds hold at
     least `storage.snapshot_records` records after the positions of the snapshot the last
     step names (CFG-5.8); with no step, at once.
  2. `day_close`: let D be the day after the last `day_closed` of the digests sequence; with
     none, the earliest `<day>` of the names listed under `activity/` (one list, STO-3.5), or
     the day before the taker's UTC day when there is none. A step of `day` D is due once D has
     ended 10 minutes ago, when the last step's `day` is not D, or is D and its `at` is more than
     10 minutes old: a turn that stopped is taken again.
  3. `cleaning`: after a `condemn`, a `delete` with the same `condemned`, once
     `storage.removal_wait` (CFG-5.11) has passed since it; after a `delete`, a `condemn`, once
     `storage.cleaning_every` (CFG-5.15) has passed since the last `condemn`; with no step, a
     `condemn`, at once. One list waits at a time.
  4. `verification`: a `start`, when the `at` of the last `start` plus `storage.verify_every`
     (CFG-5.12) has passed; with no step, at once.
- **CON-53.5.** Limits (constants): a body is at most 1 KB; depth 2.

## CON-54 `ceyx.snapshot`

- **CON-54.1.** Content named by a step of `work/snapshots` (CON-53): the index of STO-5.2 as
  content, in parts (CON-55), with the positions it reflects in the registry and in each feed
  and the announcements not settled then (STO-5.5). A snapshot taken when the index has not
  changed names the same parts with the new positions.
- **CON-54.2.** The fields:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract` | enum | Yes | `ceyx.snapshot` |
| `contract_version` | text(32) | Yes | `1.0.0` |
| `registry` | integer 0..999999999999 | Yes | The last step of `registry` (STO-5.9) the index reflects |
| `feeds` | list ≤ 1 000 | Yes | Every feed followed then (STO-5.9), each `server` (uuid) and `number` (integer 0..999999999999: the last step of the feed it reflects), both required, in byte order of `server` |
| `unsettled` | list ≤ 10 000 | Yes | The announcements not settled then (STO-5.8), each `sequence` (text(489)) and `number` (integer 1..999999999999), both required, in byte order of `sequence`, then of `number` |
| `parts` | list ≤ 4 096 | Yes | Each `bucket` (integer 0..4095) and `content` (the content name of the `ceyx.snapshot_part` of that bucket), both required, in increasing order of `bucket`, each bucket once |

- **CON-54.3.** **What of the index it holds.** The parts hold, for every sequence of
  `entries/…`, `grants/…` and `sessions/…`, and for `folders`, the last step the index knows
  and the body of its state. From them a server builds again what STO-5.2 lists: of an entry its
  name, folder, tags, state and last step, the catalog items and texts of `search` (CON-48);
  the folder tree and the grants of each folder; of a live session its name and last step; the
  person, `sid` and start of a session are read from its sealed step when needed (STO-7.7).
  Not in it: the notices and what they carry (presence, STO-7.3; the mark of STO-5.6), which
  enter again from the feeds; the condemned names (STO-9.5), which a server that starts reads
  from the last `condemn` step of `work/cleaning`; public links, which enter with the version
  that brings them (CON-18).
- **CON-54.4.** A server that loads a snapshot reads its parts, then the registry and every
  feed after its positions, and holds each unsettled announcement as just read (STO-5.8). A
  snapshot that would pass a limit of CON-54.5 or CON-55.4 is not taken; the next turn tries
  again, and a server with no snapshot starts as STO-5.16 says.
- **CON-54.5.** Limits (constants): a snapshot is at most 8 MB; depth 4; the lists as CON-54.2.

## CON-55 `ceyx.snapshot_part`

- **CON-55.1.** Content named by a `ceyx.snapshot` (CON-54): the indexed sequences of one
  bucket. The bucket of a sequence is the first three hexadecimal digits of the SHA-256 of the
  UTF-8 bytes of its name, read as a number from 0 to 4 095, so that a snapshot after a few
  acts writes few parts again.
- **CON-55.2.** The fields:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract` | enum | Yes | `ceyx.snapshot_part` |
| `contract_version` | text(32) | Yes | `1.0.0` |
| `bucket` | integer 0..4095 | Yes | The bucket of every sequence of the part |
| `sequences` | list ≤ 1 000 | Yes | 1 or more, each as CON-55.3, in byte order of `sequence`, each sequence once |

- **CON-55.3.** A sequence of `sequences`:

| Field | Type | Required | Detail |
|---|---|---|---|
| `sequence` | text(489) | Yes | The name of the sequence (STO-3.5) |
| `number` | integer 1..999999999999 | Yes | The last step of it the index knows |
| `body` | object | No | The body of its state (STO-3.2), whole, as CON-37.2 holds it; present exactly when the sequence is not sealed (STO-7.6) |

  The part is damaged when its `bucket` differs from the one the snapshot gives it or from the
  bucket of one of its sequences, when its sequences are out of order or repeated, or when
  `body` is present or absent against the sealing of its sequence. A `body` is read by the
  reader of its own contract.
- **CON-55.4.** Limits (constants): a part is at most 64 MB; depth 16; 1 000 sequences.

## CON-56 `ceyx.condemned`

- **CON-56.1.** Content named by a step `condemn` of `work/cleaning` (CON-53) and by its notice:
  the names of the objects the turn found removable (STO-9.1, STO-9.5), each an object name
  (STO-4.11), in byte order (STO-3.6), each once. A turn that finds more than 50 000 condemns
  the first 50 000 in that order; the others are condemned by a later turn. The objects of a
  forgotten person are not in it: they go without the wait (STO-9.4).
- **CON-56.2.** The fields:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract` | enum | Yes | `ceyx.condemned` |
| `contract_version` | text(32) | Yes | `1.0.0` |
| `names` | list ≤ 50 000 | Yes | Each text(512), 1 or more characters; empty when the turn found nothing |

- **CON-56.3.** A list out of order or with a name twice is damaged. Limits (constants): a list
  is at most 32 MB; depth 2.

## CON-57 `ceyx.activity_joined`

- **CON-57.1.** The body of the one step of `activity/<day>/joined` (STO-2.3, STO-8.2), a step
  of kind `state` that the day-close turn of `<day>` (CON-53) creates after it closed the
  day's chains and before the digest. It names in order the parts of the joined day
  (CON-58). The sequence is under the activity prefix and is not a chain: `joined` is not a
  uuid. Two turns at once write the same body, since the parts depend only on the closed
  chains and on the steps they name.
- **CON-57.2.** The fields:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract` | enum | Yes | `ceyx.activity_joined` |
| `contract_version` | text(32) | Yes | `1.0.0` |
| `day` | date | Yes | The `<day>` of its sequence |
| `count` | integer 0..9007199254740991 | Yes | The records of the day, in all its chains |
| `parts` | list ≤ 10 000 | Yes | The content names of its `ceyx.activity_day` parts, in order; `count` divided by 1 000, rounded up |

- **CON-57.3.** A body whose `day` differs from its sequence's, or whose number of `parts`
  differs from `count` divided by 1 000 and rounded up, is damaged. Limits (constants): a body
  is at most 1 MB; depth 3.

## CON-58 `ceyx.activity_day`

- **CON-58.1.** Content named by a `ceyx.activity_joined` (CON-57): records of one closed day,
  for reading by person, object, act and time (STO-8.2). The records of every chain of the
  day are in the order of `at`, then of `record_id` in byte order, 1 000 per part, the last part
  with the rest. Each record is whole, as its chain holds it, so its identity is the same
  (CON-15.3); each `attempted` record carries the outcome a reader receives (CON-15.4).
- **CON-58.2.** The fields:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract` | enum | Yes | `ceyx.activity_day` |
| `contract_version` | text(32) | Yes | `1.0.0` |
| `day` | date | Yes | The day of the joined day that names it |
| `records` | list ≤ 1 000 | Yes | 1 or more, each as CON-58.3 |

- **CON-58.3.** A record of `records`:

| Field | Type | Required | Detail |
|---|---|---|---|
| `record` | object | Yes | A whole `ceyx.activity_record` (CON-15.7) |
| `delivered` | enum | No | `done` when the item's step that names the record's `record_id` exists, `not_done` otherwise; present exactly when the record's `outcome` is `attempted` |

- **CON-58.4.** A part is damaged when its `day` differs from that of the joined day, a record's
  `at` is of another day (except a `chain_closed`, whose `at` may be after its day when the
  day-close work or the first write of the next day closed it, STO-8.3), its records are out
  of order, or `delivered` is present or absent
  against `outcome`. Limits (constants): a part is at most 20 MB; depth 32.

## CON-59 `ceyx.bundles`

- **CON-59.1.** The body of every step of the sequence `bundles` (STO-11.7), a step of kind
  `state` that lists every version of Ceyx whose browser application is stored, alive or kept
  (`keep.browser_bundles`, CFG-6.8).
- **CON-59.2.** The fields:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract` | enum | Yes | `ceyx.bundles` |
| `contract_version` | text(32) | Yes | `1.0.0` |
| `versions` | list ≤ 64 | Yes | 1 or more, each `version` (the Ceyx version, `MAJOR.MINOR.PATCH`) and `files` (the content name of its `ceyx.bundle_files`, CON-60), required, and `last_seen` (instant: when the cleaning turn last found none of its servers alive), in increasing order of version, each version once |

- **CON-59.3.** A server, at start and before it serves, writes the files of its browser
  application as content, several at once with a bound, and, when every one is stored, its
  `ceyx.bundle_files`, then, unless `bundles` holds its version with those `files` and no
  `last_seen`, the next step with them and without `last_seen`. The `condemn` turn of cleaning
  (CON-53) creates the next step when it finds no server alive (STO-7.5) of a version without
  `last_seen`, giving it the instant on its clock, or a version whose `last_seen` is older than
  `keep.browser_bundles`, which it leaves out; the files of a version left out are named by no
  kept step and go as STO-9 says. Limits (constants): a body is at most 64 KB; depth 4.

## CON-60 `ceyx.bundle_files`

- **CON-60.1.** Content named by a `ceyx.bundles` (CON-59): every file of the browser
  application of one version, by the path it is served at (ADM-8.7), in byte order of `path`,
  each path once.
- **CON-60.2.** The fields:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract` | enum | Yes | `ceyx.bundle_files` |
| `contract_version` | text(32) | Yes | `1.0.0` |
| `version` | text(32) | Yes | The Ceyx version, `MAJOR.MINOR.PATCH` |
| `files` | list ≤ 10 000 | Yes | 1 or more, each `path` (text(512), 1 or more characters) and `content` (the content name of its bytes), both required |

- **CON-60.3.** A list out of order or with a path twice is damaged. Limits (constants): a list
  is at most 32 MB; depth 4.

## CON-61 `ceyx.end`

- **CON-61.1.** The body of the last step of a sequence, of kind `state`: `removed` when the
  sequence is removed (STO-9.8), `forgotten` as the last step of the sequence of a person,
  `people/<name>` (STO-9.4, CON-19.3). No step follows it: a step after it, or `forgotten`
  outside `people/`, is damaged.
- **CON-61.2.** The fields:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract` | enum | Yes | `ceyx.end` |
| `contract_version` | text(32) | Yes | `1.0.0` |
| `reason` | enum | Yes | `removed` or `forgotten` |

- **CON-61.3.** A reader that meets it as the state of a sequence (STO-3.2) holds the thing for
  gone: an act or a read of it answers as for something that does not exist (ERR-1.5): a
  change of a forgotten person's record answers `CYX_PERSON_NOT_FOUND` and writes nothing. The
  index leaves it out, and nothing of a forgotten person is delivered (STO-9.4). Limits
  (constants): a body is at most 1 KB; depth 1.

## Errors

None of its own: a damaged body or content document is `CYX_STO_CORRUPT` (CON-37.3, STO-3.1).

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | The examples of each contract of this file | Read; written again to the same bytes | CON-48.2 to CON-61.2, CON-1.18 |
| 2 | Each file of the test kit of each contract of this file, as a step body or as content | `CYX_STO_CORRUPT`; the place and code of `expected.json` as the first finding of strict reading | CON-1.16, CON-37.3 |
| 3 | An entry renamed, then the state read as `ceyx.entry` by two people | One `identity`, the identity of the body; `may` per person; no `draft`, `public`, `used_in` or `model_state` in the step | CON-48.3 |
| 4 | A body of `entries/d_a` whose `id` is `d_b` | `CYX_STO_CORRUPT` | CON-48.2 |
| 5 | A dashboard named in 20 bytes, with a description of 1 000 bytes, no tags, 3 metrics, 2 tabs and 300 panels of titles of 20 characters | `search` with the 3 metrics, the 2 tab names and the titles that fit in the 3 076 bytes left, in order; the description indexed whole | CON-48.4 |
| 6 | 10 000 folders with personal folders whose `owner` has an issuer of 2 000 code points | Every tree step under 64 KB; every part under 1 MB | CON-49.3, CON-50.4 |
| 6a | A folder created in a part of 63.99 MB, whose part would pass 64 MB | `CYX_LIB_TOO_MANY`; no tree step written | CON-50.4, CON-17.11 |
| 7 | A folder renamed in a tree of 300 folders | One part written again; the body names the others unchanged | CON-49.1 |
| 8 | A tree whose part holds a folder of another bucket; whose `parent` names no folder; with a cycle; with "Sales" and "sales" under one parent | `CYX_STO_CORRUPT`, each | CON-50.4 |
| 9 | Two acts in one personal folder on one day; an edit saved there on the next day | One tree step for the first day, one for the next; neither changes an answer | CON-49.4 |
| 10 | The name "Papá" of a `dashboard` in the folder `f_sales` | The claim `names/49130bb3f01ce58e3810a488ef4899957b61d052168a330201941689acad4cfd`; "papá" gives the same; "papa" gives `names/fe7d70ceb90d7f4d2520565f1ca355e92534b5ee029956129e277195d2d583e7` | CON-52.1, CNV-4.2 |
| 11 | A claim `released` with `item`; `claimed` without it | `CYX_STO_CORRUPT`, each | CON-52.2 |
| 12 | A step of `work/cleaning` whose `work` is `snapshots`; a `day_close` without `day` | `CYX_STO_CORRUPT`, each | CON-53.1, CON-53.2 |
| 13 | The last step of `work/snapshots` 9 minutes old with 4 999 records after its positions; 11 minutes old | Not due; due | CON-53.4 |
| 14 | A `day_close` of 2026-06-30 whose turn stopped before the digest, 11 minutes later | A new step of `day` 2026-06-30 is due | CON-53.4 |
| 15 | A `condemn` step at 01:00 with `storage.removal_wait` `24h`, read at 00:59 and at 01:01 of the next day | No step due; a `delete` naming the same list | CON-53.4 |
| 16 | A server started from a snapshot and the feeds after it, beside one that built its index from storage | The same index, the condemned names included | CON-54.3, CON-54.4 |
| 17 | A snapshot part holding `sessions/…` with a `body`; `entries/…` without one | `CYX_STO_CORRUPT`, each | CON-55.3 |
| 18 | A cleaning turn that finds 50 001 removable objects | 50 000 condemned, in byte order; the last at the next turn | CON-56.1 |
| 19 | A day of 2 500 records, one `attempted` whose step lost a race | A joined step with `count` 2 500 and 3 parts of 1 000, 1 000 and 500; that record `delivered` `not_done` | CON-57.2, CON-58.1 |
| 20 | A server of 0.3.1 starting beside servers of 0.3.0 | A `bundles` step with both versions; 0.3.0 kept until 30 days after its last server, then left out | CON-59.3 |
| 21 | A folder's grants sequence ended with `removed`, then `set_grants` on it; a person ended with `forgotten`, then a read of their record, then a change of it | As for what does not exist (ERR-1.5), each; the change `CYX_PERSON_NOT_FOUND`; nothing written | CON-61.3 |
| 22 | `forgotten` in `entries/d_a`; a step after `removed` | `CYX_STO_CORRUPT`, each | CON-61.1 |
| 23 | A verification turn that finds 2 damaged objects; then a `start` read before and after `storage.verify_every` | A `start` step, then a `done` step with `damaged` 2, shown in Health on every server and the names only in that server's log; the next `start` due only after the period | CON-53.3, CON-53.4 |

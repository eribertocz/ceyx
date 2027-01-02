# 13. Storage

How Ceyx keeps what it stores (8.1, PRI-14) on object storage or a local folder, with several
servers and no database, and how lists and search answer within the times of STO-12. It answers
8.10. This file holds the model (STO-1 to STO-3, STO-5 to STO-7) and the test cases of STO-1 to
STO-7; [`storage-store.md`](storage-store.md) holds the store and its clients (STO-4);
[`storage-upkeep.md`](storage-upkeep.md) holds the activity log, removing, protection, copies and
the measurement (STO-8 to STO-12).

## STO-1 Principles

- **STO-1.1.** One module reads and writes storage (8.5). It uses four operations only: write
  an object that must not exist yet ("create"), read an object by its name, list names, and
  delete. It never changes an object in place and never depends on "update if unchanged" (8.9).
  Only cleaning deletes (STO-9). A list never decides anything (STO-4.1).
- **STO-1.2.** Every object is written once. What changes over time is a sequence of objects,
  never an object.
- **STO-1.3.** Storage is the only truth. A server keeps in memory only copies it can build
  again from storage; any server serves any request (8.9).
- **STO-1.4.** Nothing is half saved. An act either left a complete record or left nothing a
  reader can meet.
- **STO-1.5.** No business data: no result, no value of a row (PRI-14). What is stored is in
  the table of STO-2.1 and nothing else.
- **STO-1.6.** Same layout on object storage and on a local folder, so an installation moves
  from one to the other by copying.
- **STO-1.7.** Every act has one commit point: the "create" of one step (STO-3.3). What is
  written before it is preparation that no reader takes for done; what is written after it can
  be written again by any server from what storage holds.
- **STO-1.8.** Every instant, wait and random value comes from the ports (ENG-4.2). A duration
  is measured on the server's own monotonic clock. Instants written by two servers are compared
  only where a rule says so, and only with a margin above the bound of STO-4.5.

## STO-2 What is stored

- **STO-2.1.** This table is the complete list of what Ceyx stores, with the time each thing is
  kept. After that time it is removed as STO-9 says. "Old steps" are, in a sequence whose
  steps hold the whole state (STO-3.10), the steps before the one that holds the state
  (STO-3.2): the void steps after it are kept with it.

| What | Form | Kept until |
|---|---|---|
| Content: dashboards, panels, view states | `ceyx.dashboard`, `ceyx.panel`, `ceyx.view_state` | No step that is kept names it |
| State of each item | `ceyx.entry`, a sequence | The item leaves the Trash bin (CON-16.8) |
| Draft history, with the key of each edit | `ceyx.edit`, a sequence | STO-6.3 |
| Proposals | `ceyx.edit` beside the draft (CON-5.10) | Accepted, rejected or 30 days old [Default] |
| Folder tree | One sequence (STO-3.13), its parts as content | Never; old steps, after 400 days |
| Grants of a folder | `ceyx.folder`, a sequence | The folder is deleted; old steps, 24 hours |
| Name claims | A sequence per name (STO-3.12) | Released or over, plus 24 hours |
| Public links | `ceyx.public_link`, a sequence | Removed by the administrator |
| Use of public links | One object per day: a number per link (CON-18.6) | 400 days [Default] |
| Passes of a link password | The hash of CON-18.9 | Their end (CON-18.9), plus one day |
| People, with favorites, recents and last visits | `ceyx.person`, a sequence | Forgotten (CON-19.3); old steps, 24 hours |
| Personal views | `ceyx.view_state`, named by the person's sequence | Deleted by the person, or forgotten |
| "Used" marks of view states | One mark per state per month (STO-9.2) | 13 months (CON-8.6) |
| Pending exports | Per person: the Accipiter job identifier, panel, version and format; never a result | Downloaded, cancelled or 7 days old [Default] |
| Sessions | A sequence, sealed (STO-7.6) | Ended, plus one day; old steps, 24 hours |
| Sign-in attempts | Two steps, sealed (STO-7.6) | 10 minutes (SGN-3.2), plus one day |
| Renewal claims | A sequence per session and token generation, sealed (STO-7.2, STO-7.6) | With their session |
| Openings of dashboards | With the session that made them (CON-9.11) | With their session |
| One-use download addresses and mount addresses | Their SHA-256, the session and the file or piece they name (CON-34.2, CON-20.11) | Used or 60 seconds old, plus one hour |
| Activity log: chains, joined days | `ceyx.activity_record` (STO-8) | Its keeping time (CON-15.5) |
| Activity digests | One signed step per day (STO-8.4) | Never removed |
| Feeds: announcements, notices, signs of life, presence | A sequence per server (STO-5.1) | Covered by a snapshot, plus 24 hours [Default] |
| Server registry | One sequence (STO-5.9) | As the feeds |
| Snapshots of the index | Content named by a work sequence (STO-5.5) | The last 3; older ones, 24 hours |
| Work sequences and condemned lists | STO-7.4, STO-9.5 | 30 days |
| Proof objects | STO-4.2 | 24 hours |
| Layout sequence and rollback points | STO-11.2 | Never removed |
| Map resources, images of dashboards, company logo and typefaces | Content, named by the resources sequence | Replaced or unused |
| Module manifests accepted by the administrator | `ceyx.ui_manifest` | Removed |
| Browser application of each version | Content, named by the bundles sequence (STO-11.7) | 30 days [Default] after the last server of that version |

- **STO-2.2.** Never stored: the count of wrong passwords of a link (CON-18.3), the counters of
  the limits of use (ADM-5.3), the address of a visitor, a result or a file of an export, a
  cursor (it carries its own check, CON-31.2), and a secret of a one-use address in clear.
- **STO-2.3.** The names of the sequences that every server reads, fixed because servers of
  different versions and the installation guide (CON-15.13) name them:

| Sequence | Name | Body of its steps |
|---|---|---|
| The registry (STO-5.9) | `registry` | `ceyx.server_registration` (CON-40) |
| The feed of a server (STO-5.1) | `feeds/<server>`, `<server>` its feed identity (a uuid) | `ceyx.feed_records` (CON-39) |
| A chain of the activity log (STO-8.1) | `activity/<day>/<server>`, `<day>` the UTC day as `YYYY-MM-DD` | `ceyx.activity_group` (CON-41) |
| The digests of the activity log (STO-8.4) | `activity/digests` | `ceyx.activity_record`, one `day_closed` per step |
| A session (STO-7.1) | `sessions/<name>`, `<name>` the 64 lowercase hexadecimal digits of the SHA-256 of its identifier (STO-7.6) | Sealed (STO-7.6) |
| The record of a person (SGN-3.20) | `people/<name>`, `<name>` the 64 lowercase hexadecimal digits of the SHA-256 of the issuer, one line feed and the subject, in UTF-8 | `ceyx.person` (CON-19) |
| A sign-in attempt (SGN-3.2) | `sign_in_attempts/<name>`, `<name>` the 64 lowercase hexadecimal digits of the SHA-256 of its identifier (STO-7.6) | Sealed (STO-7.6) |
| The resources (STO-2.1) | `resources` | `ceyx.resources` (CON-47), every step the whole list |
| A renewal claim (STO-7.2) | `renewal_claims/<session>/<generation>`, `<session>` the `<name>` of the session's sequence and `<generation>` the token generation it claims (STO-7.2), in decimal without leading zeros | Sealed (STO-7.6) |
| The state of an entry (CON-16) | `entries/<id>`, `<id>` the entry's `id` (CON-1.6) | `ceyx.entry_state` (CON-48); the last step `removed` (CON-61) |
| The draft of an entry (STO-6.1) | `drafts/<id>`, `<id>` the entry's `id` | `ceyx.edit` as stored (CON-5.22), one `change` per edit |
| The folder tree (STO-3.13) | `folders` | `ceyx.folder_tree` (CON-49), every step the whole tree, its parts `ceyx.folder_tree_part` (CON-50) |
| The grants of a folder (CON-17.8) | `grants/<id>`, `<id>` the folder's `id` (CON-1.6) | `ceyx.grants` (CON-51); the last step `removed` |
| A name claim (STO-3.12) | `names/<name>`, `<name>` the 64 lowercase hexadecimal digits of the SHA-256 of the folder's `id`, the kind and the name, as CON-52.1 gives the bytes | `ceyx.name_claim` (CON-52) |
| A work sequence (STO-7.4) | `work/<work>`, `<work>` one of `snapshots`, `day_close`, `cleaning` and `verification` | `ceyx.work_step` (CON-53) |
| A joined day of the activity log (STO-8.2) | `activity/<day>/joined`, `<day>` the UTC day as `YYYY-MM-DD` | `ceyx.activity_joined` (CON-57), one step |
| The bundles (STO-11.7) | `bundles` | `ceyx.bundles` (CON-59), every step the whole list |

  The record of a person ends with the step `forgotten` (CON-61). The steps of `entries/…`,
  `folders`, `grants/…`, `names/…`, `work/…`, `activity/<day>/joined` and `bundles` are of
  kind `state` (STO-3.10). The content documents their steps name are `ceyx.folder_tree_part`,
  `ceyx.snapshot` and `ceyx.snapshot_part` (CON-54, CON-55), `ceyx.condemned` (CON-56),
  `ceyx.activity_day` (CON-58) and `ceyx.bundle_files` (CON-60). Everything under `activity/` is the activity
  prefix of CON-15.13. The sequences of later versions (public links, proposals, pending
  exports and others) enter with the versions that write them.

## STO-3 Objects, steps and how an act is decided

- **STO-3.1.** **Content** is named by its identity: the SHA-256 of its canonical bytes
  (CON-1.5), followed by a generation number, 0 unless STO-9.6 raised it. Its object is named
  `content/`, the 64 lowercase hexadecimal digits of the SHA-256, `/` and the generation in
  decimal without leading zeros, 0 to 999 999. Writing the same content twice is one object:
  a "create" answered "exists" is a success. A content object is verified against its name
  when read; a mismatch is `CYX_STO_CORRUPT`, never served.
- **STO-3.2.** **A sequence** is what changes: the state of an entry, the edits of a draft,
  a folder's grants, a session. Each step is an object whose name ends in its number,
  written with "create". The state is the step with the highest number that is not void
  (STO-3.11). A reader finds it by reading back from the last step over the void steps; a
  sequence whose steps from 1 are all void has no state, and a step absent on the way is
  `CYX_STO_CORRUPT`.
- **STO-3.3.** Two servers that write the same step at once: one "create" succeeds. The other
  reads the step, finds another writer (STO-3.8), and its act answers `conflict` (CON-16.9,
  CON-5.6) or is tried again on the new state when the act allows it. This is the only way
  concurrency is decided.
- **STO-3.4.** Content is always written before the step that names it, so a step never
  names something missing.
- **STO-3.5.** A step is named `<sequence>/<block>/<number>`: the number in 12 digits, the block
  the number divided by 1 000 in 9 digits. The first step of a sequence is 1. A sequence name
  has the form of an object name (STO-4.11) and at most 489 characters; it is never `content`
  or `proof`, never starts with `content/` or `proof/`, and is never another sequence name
  followed by `/` and more. A name under `<sequence>/` that is not of the form of a step is
  not a step of it. A server that knows step n of a sequence finds its end by reading n+1,
  n+2 and so on until one is absent. A server that knows no step lists the names under
  `<sequence>/`, takes the highest step number listed (0 when none), then reads forward the
  same way. So the answer never rests on a list, and a known sequence costs one read to
  confirm.
- **STO-3.6.** Ceyx never relies on the order in which storage lists names: it sorts what it
  receives.
- **STO-3.7.** Every step is a `ceyx.step` (CON-37). It holds, besides its body: its sequence,
  its number, a write identifier (a uuid, new for each act), the feed identity of the server,
  the instant, and the SHA-256 of all of it. A step whose checksum fails is `CYX_STO_CORRUPT`:
  it is never used and never skipped.
- **STO-3.8.** **A "create" with no clear answer.** When a "create" times out, the store
  answers that a write is in course (STO-4.6), or a local folder fails after the link
  (STO-4.9), the writer first reads the step (PRF-5.3): when absent, it sends the same bytes
  again. When the step exists, by that read or because the store
  answers "exists", its own write identifier means its act succeeded; another one means
  STO-3.3. A time-out is never answered as `conflict`. The writer sends the same bytes again
  at most twice for one act; when the third answer is still unclear, or the read fails, the
  act ends with `CYX_STO_UNAVAILABLE` and its outcome is not known: a later reader of the
  sequence finds it done or not done, never half done (STO-1.4).
- **STO-3.9.** **No gaps.** A writer creates step n+1 only after it has read step n. A reader
  advances only through contiguous numbers: it never uses step n+1 before it holds step n.
- **STO-3.10.** A step holds the whole state of its sequence, except in the sequences of
  changes: a draft (STO-6.1), a feed (STO-5.1), the registry
  (STO-5.9), a chain of the activity log and the digests sequence (STO-8.6).
- **STO-3.11.** **A void step** changes nothing. A server writes it in the sequence of another
  server's act to settle an act that was promised and not seen (STO-5.8, STO-3.12). It names
  what it settles. "Create" decides between the void step and the late step of the act: the
  loser's act is not done.
- **STO-3.12.** **Name claims** decide CON-16.3. A claim sequence is named by the SHA-256 of
  the folder identifier, the kind and the name as CNV-4.2 normalizes it (CON-52.1). To give an
  item a name in a folder (create, rename, move, recover), the server:
  1. reads the claim sequence. An absent or released claim, or a claim of the same item, is
     free. A claim of another item holds when that item's state has this folder and name: the
     act answers `CYX_LIB_NAME_TAKEN` (CON-16.3). Otherwise the claim is over when a step of that item
     names it, and pending when none does;
  2. on a pending claim younger than 10 seconds, answers `CYX_LIB_NAME_TAKEN` (CON-16.3); on an older
     one, writes a void step that names the claim in that item's sequence, and reads again;
  3. creates the next step of the claim sequence with the item; then creates the item's step,
     which names the claim and is the commit point; then releases the claim of the old name.
- **STO-3.13.** **The folder tree** is one sequence. Every act on the structure of folders
  (create, rename, move, delete, reassign) is one step of it, so two such acts never both
  succeed on the same state. The step is refused when it would give two folders of one parent
  the same name (CNV-4.2), make a cycle or pass the depth of CON-17. Every step holds the whole
  tree, its folders in parts named as content (CON-49). A part a server has verified never changes,
  so while it holds that part it does not read it again: an act reads the last step and the parts
  that changed since.
- **STO-3.14.** Every rule that spans more than one item names the sequence that decides it:

| Invariant | Decided by |
|---|---|
| One state of an entry after another (CON-16.9) | The entry's sequence |
| One name per kind in a folder (CON-16.3) | The name claim (STO-3.12) |
| Folder names, no cycle, depth, a folder deleted only when empty (CON-17.7) | The folder tree (STO-3.13) |
| An item placed in a folder while the folder is deleted | The folder tree: the item is in the Trash bin with the folder's content (CON-17.7) |
| The grants of a folder | The folder's grants sequence |
| A public link created, changed, renewed or revoked | The link's sequence |
| A resource removed while a version starts to use it | The resources sequence: the panel is broken, as the second choice of ADM-3.3 |
| One renewal of a session at a time | The renewal claim (STO-7.2) |
| A sign-in attempt used once (SGN-3.2) | The attempt's second step |
| Work for one server at a time | The work sequence (STO-7.4) |

- **STO-3.15.** **The order of an act** that the feed announces (STO-5.1):
  1. read from storage the state the act is made on (STO-5.4) and check it;
  2. write the activity record with outcome `attempted` (STO-8.1) and the announcement
     (STO-5.1), and wait for both;
  3. write the content (STO-3.4);
  4. create the item's step, which names the `record_id`: the commit point;
  5. write the feed record "done" and answer.
- **STO-3.16.** The writer sends the "create" of step 4, and any repeat of it (STO-3.8), only
  within 10 seconds of its announcement. After that it abandons the act, writes "done" with
  outcome `abandoned`, and starts once more from step 1; a second failure answers
  `CYX_STO_UNAVAILABLE`.
- **STO-3.17.** **An act goes to its end.** A request that may write, once its body is read, is
  finished by the server even when the person closes the page, goes away or stops waiting: the
  record, the announcement, the step and "done" are written, and only the answer is lost. Such a
  request is still in course (ADM-8.6) and holds the place of its connection (CON-29.13); one
  connection has at most 100 requests in course [Default], those left included, and the next
  ones wait. A writer that several acts share (a feed, a chain of the activity log) depends on
  none of them: after a write that ended without its answer known, for whatever reason, it reads
  the end of its sequence before the next step (STO-3.9), and loses no record that waited.

## STO-5 Lists and search without a database

- **STO-5.1.** **The feed.** Every act that changes what a list or a permission check would
  answer (an entry created, renamed, moved, published, sent to the Trash bin or recovered; the
  folder tree; grants; a public link; a session created or ended; a manifest; a resource) is
  announced in a feed before it is done. Each server has its own feed, a sequence only it
  writes, named by an identity, a uuid it takes from the clock and randomness ports at each
  start, so servers never compete to write a feed. An announcement names the item and the number of the step the act is
  about to create. The "create" of that step then decides the act (STO-3.15).
- **STO-5.2.** **The index.** Each server keeps in memory an index built from the feeds: per
  item its name, folder, tags, state and last step, the catalog items it uses and its texts for
  search (STO-5.12); the folder tree and each folder's grants; per public link its state; per
  live session its name (STO-7.6), person, `sid`, start and last step. The step of an entry
  carries these values, so indexing an item reads one step and never a dashboard. Lists,
  search and "used in" are answered from the index, never by walking storage, and always
  through the filters of CON-16.4 and CON-16.5.
- **STO-5.3.** A server follows every feed every 2 seconds [Default; never above 2]: a round
  reads, by name,
  the next object of the registry (STO-5.9), of the layout sequence (STO-11.2) and of each feed,
  and goes on while there is one. So a change made on one server is seen by all within 5
  seconds (CON-14.4, CON-18.4, SGN-4.3), measured at the 99.9th percentile by STO-12, and never
  later than STO-5.10 allows. The server that made the change sees it at once.
- **STO-5.4.** **Never stale where it matters.** The index, up to 5 seconds old, may answer only:
  lists; search; "used in"; whether a person may open a published version; whether a public
  link is valid; whether a session is valid. Everything else reads from storage before its step
  is written (STO-3.5): every act of CON-16.9 and of CON-17, creating or changing a public link,
  and every other act of STO-5.1 read the item's state, the folder tree and the folder's grants.
- **STO-5.5.** **Snapshots.** A snapshot is the index as content plus the position it reflects
  in each feed and the announcements not yet settled. It is taken as work for one server at a
  time (STO-7.4) every 10 minutes, or every 5 000 feed records if sooner [Default]. When the
  index has not changed it names the earlier content again with the new positions. A server
  that starts loads the last snapshot and reads the feeds after it. Taking one never holds
  the rounds of STO-5.10 nor an answer, at any size of STO-5.7. Their forms are CON-54 and CON-55.
- **STO-5.6.** Draft edits are not announced and not indexed. After an edit is saved the server
  writes a notice (STO-5.11) with the draft and its last step, at most once per draft every 500
  ms. The index mark "has unpublished changes" is set at the first edit after a publication.
- **STO-5.7.** Designed for 100 000 items and 10 000 folders per installation. At that size the
  index uses at most 512 MiB with the reference items of PRF-2 and at most 2 GiB with every
  item at the largest indexed size (STO-5.12), measured by STO-12. Above that size Health
  shows a warning, and the installation guide says what to expect (ADM-9.1).
- **STO-5.8.** **An announcement is never dropped.** A server that reads one reads the item's
  sequence from storage (STO-3.5) and keeps the state with the highest step. Feeds can therefore
  be read in any order and more than once with the same result. While the announced step is
  absent the announcement is unsettled: the server reads again at every round, and answers
  every check about that item from storage, not from the index. It is settled when the step
  exists, or when "done" says `abandoned`. An announcement still unsettled 30 seconds after the
  server first read it is settled by a void step (STO-3.11) that the server creates at the
  announced number.
- **STO-5.9.** **The registry** is one sequence. A server creates a step in it with its feed
  identity before it serves; every server follows it (STO-5.3), so a new feed is followed from
  its first object and no list is needed. A feed ends with the record "leaving" (STO-7.8). A feed
  whose last sign of life a server saw more than 90 seconds ago is closed by that server: it
  creates the feed's next object with the record "closed". A server that finds its own feed
  closed has written nothing since: it takes a new identity, registers again and goes on. It looks
  for that each time it does not know the end of its feed, also after a write that failed, so that
  no step ever follows "closed" or "leaving". A feed
  that ended or was closed is no longer followed once read to its end.
- **STO-5.10.** **Fail closed.** A server whose last complete round started more than 10 seconds
  ago [Default] answers `CYX_STO_INDEX_BEHIND` to everything STO-5.4 lets the index decide, and
  reports not ready (ADM-6.1), until a round completes. So no server honors a session, a link
  or a grant more than that time after it ended.
- **STO-5.11.** **Notices.** A feed also carries records that announce nothing: the last step of
  a draft (STO-5.6) or of a session (STO-7.1); presence (STO-7.3); a proposal ready; an export
  ready; a step of a work sequence (STO-7.4); a sign of life (STO-7.5); the uses of a public link
  counted since the last such record, at most once per link every 10 minutes (CON-18.6). They
  hold identifiers and numbers only. They are the carrier of the events of CON-14 between
  servers. A server uses a notice only when it holds the thing named.
- **STO-5.12.** **Search.** The texts indexed per item are its name, description, tags, tab
  names and panel titles, at most 4 KiB in all; the rest of a dashboard is not searchable. The
  index answers search from trigrams of the text as CNV-4 normalizes it, and a page of results
  holds at most 200 entries (CON-16.4).
- **STO-5.13.** **Cost at rest.** With N servers alive and nobody using Ceyx, a server makes at
  most N + 2 reads per round (the next object of the registry, of the layout sequence and of
  each of the N feeds, STO-5.3), plus two reads for each object found (at rest, the signs of life
  of STO-7.5): one reads the object, and reading ahead (STO-5.3) reads past the end of a feed at
  most once more per object found. Besides: 3 writes per minute and no list, and the hourly
  proof. STO-12 counts the requests of an idle hour and fails above it.
- **STO-5.14.** **Writing in groups.** A feed object carries every record the server had waiting,
  at most 1 000 records and 1 MiB, and a server writes at most one feed object every 50 ms.
  A record is written when its object's "create" has answered.
  The records of a write that failed are kept, but for the sign of life, and written before the
  next ones, at the next round at the latest, in the feed that is open then: a record that arrives
  twice changes nothing (STO-5.8), and one that is lost leaves an ended session or an access taken
  away alive on the other servers.
- **STO-5.15.** Each feed record holds a kind of a closed list (`announcement`, `done`, `notice`,
  `alive`, `leaving`, `closed`), identifiers and numbers. It never holds a name, a title or a
  text (STO-10.3).
- **STO-5.16.** **Start without a snapshot.** A server with no snapshot it can verify first
  registers and notes the end of every feed, then lists and reads every sequence, then reads
  the feeds from the ends it noted. It is not ready until then (ADM-6.1); Health says
  "rebuilding the index". STO-12 bounds the time.
- **STO-5.17.** **A feed that cannot be followed.** A round that stops at a step it cannot read
  (damaged, or of a form the server does not know) is complete for the other feeds and not for
  that one; the registry counts as a feed. While a feed has stood at such a step for more than the
  time of STO-5.10, counted from the start of the last round that read it to its end, the server
  no longer trusts its index for what must fail closed: whether a session, a public link or a
  grant is valid is read from storage at each request (the folder tree and its grants too; the
  folder an entry is in still comes from the index in a list or a search), and Health and the
  technical log name the feed and the step: one record for each step, `warn`, `message`
  `feed_not_followed`, `code` `CYX_STO_CORRUPT` and, in `place`, the name of its object. So one damaged object neither stops the servers nor keeps alive a session
  that ended.

## STO-6 Drafts

- **STO-6.1.** A draft is a sequence of edits (CON-5.12): one step per applied edit, of kind
  `change`, whose body is the edit as stored (CON-5.22). The version before step n is also
  stored as content, named in `stored.snapshot` of step n, when n is 1, 51, 101 and so on (every
  50 edits [Default]), when the edit of step n − 1 has `restore_point`, and when step n has
  `restore_point_before`. The version before step 1 is the first version (CON-5.14).
- **STO-6.2.** The current draft is the version of the last `snapshot` named at or before the
  last step, followed by the edits of that step and of every later step, applied again in order
  (applying is a pure function). A draft with no step is its first version. After a restore it is
  the version restored, followed by the edits of the steps after the one CON-48.6 names. A server
  keeps it in memory while someone edits.
- **STO-6.3.** When a version is published, the draft's history is kept 90 days [Default],
  then reduced to its restore points. Published versions are never reduced.
- **STO-6.4.** The `key` of an edit (CON-5) is stored in its step. When an edit arrives on a
  `base` that has moved, the server looks for the key in the steps after `base`: when found,
  it returns the answer of that step again, computed by applying its edit to the version
  before it, and writes nothing. A key is kept as long as its step. After a restore the version
  before a step is counted from the draft restored, never from the first version.
- **STO-6.5.** A draft kept in memory is used to answer only when its last step is still the
  last in storage (one read, STO-3.5), or when the "create" of the next step succeeds. Otherwise
  the server reads the missing steps first.
- **STO-6.6.** Saving an edit costs one "create", plus one content object every 50 edits and at each restore point. It is
  never announced (STO-5.6) and writes no activity record.

## STO-7 Sessions, presence and one-at-a-time work

- **STO-7.1.** A session is a sequence, sealed (STO-7.6). "Last used" is written at most
  once every 5 minutes, and only for use as SGN-4.8 defines it; the use that answers a
  warning (SGN-4.7) is written at once. The idle end is the recorded "last used" plus the idle
  time, so every server computes the same end and the warning of CON-14.8 is never early. Each step after the first is followed by a notice (STO-5.11).
- **STO-7.2.** One renewal at a time (SGN-5.4). The tokens a sign-in obtains are generation 1
  of the session; each renewal writes, in the session's step, the generation one higher, up to
  999 999 999 999. A renewal claim is a sequence per session and token generation, the
  generation of the tokens it renews (STO-2.3). The server that creates its first step renews
  and writes the session's step with the next generation. The others read the session at every round for 30 seconds. If the
  new generation has not come, one of them creates the next step of the claim and renews
  itself. This is the only case where Ceyx may use a refresh token twice; if the provider then
  refuses, the session ends (SGN-5.5).
- **STO-7.3.** Who has a draft open (10.8) is a notice in the server's feed, with the draft, the
  session's name (STO-7.6) and the instant, written again every 30 seconds while the draft is
  open. A person is present while their last such record is younger than 90 seconds. Nothing is
  overwritten and nothing expires by itself: the records go with the feed (STO-2.1).
- **STO-7.4.** Work that only one server does at a time (snapshots, cleaning, closing a day of
  the activity log, the monthly verification) is taken by creating the next step of that work's
  sequence; whoever creates it does the work, or has done it when the step names what the work
  wrote (CON-53.3), and writes a notice. The next step is due when the time of the work has
  passed since the last step, on the taker's clock (CON-53.4). A server that stops in
  the middle is followed by the next step. Never a clock slot, and no lock is held or released.
  All such work gives a correct result when two servers do it at once.
- **STO-7.5.** Each server writes a sign of life in its feed every 30 seconds [Default]: its
  version, the layouts it writes, the contract versions it reads and a hash of its configuration:
  the SHA-256 of the canonical form (CON-1) of the effective configuration that
  `ceyx check --print` prints (CFG-1.6), without `server.name`, with each item of `keys.*` given
  by its identifier (SGN-4.12, SGN-11.1) and each other secret by where it is read, lists kept
  in their order. A server is alive for another one while the other has read a sign of life
  from it in the last 90 seconds of its own clock. From them every server knows how many are
  alive (ADM-5.3), whether all run the same version (STO-11.5, STO-11.7) and whether their
  configurations differ (ADM-2.4). Its `contracts` names only contracts the last release knows
  (the closed list of its own `ceyx.feed_records`), and one it reads and does not name is read at
  1.0.0: a name the older server does not know would stop it at that step (STO-11.7, ADM-11.4).
- **STO-7.6.** **Sealed steps.** The steps of a session, a sign-in attempt and a renewal claim
  are sealed as SGN-4.2 says, bound to their sequence name, their number and their key. Their
  sequences are named as STO-2.3 says, never by an identifier: the identifier of a session is
  its 32 bytes (SGN-4.1), not a text that carries them; that of an attempt is the bytes of its
  `state` as sent to the provider (SGN-3.2).
  1. **The plaintext** is the canonical bytes of the step's `ceyx.step` (CON-37.1, CON-37.4),
     at most 5 000 000 bytes (CON-37.6).
  2. **The key** is the first of `keys.sessions` and its identifier is that of SGN-4.12. **The
     nonce** is 12 bytes of the randomness port.
  3. **The associated data** is, in this order and with nothing between: the length of the
     sequence name in bytes, 2 bytes, big-endian; the sequence name, one byte per character
     (STO-4.11); the step number, 8 bytes, big-endian; the 8 bytes of the key identifier.
  4. **The object** holds the 8 bytes of the key identifier, the 12 bytes of the nonce, the
     ciphertext of AES-256-GCM (as long as the plaintext), then its 16-byte tag, and nothing
     else: from 37 to 5 000 036 bytes. A step is sealed once: the bytes sent again after an
     unclear create (STO-3.8) are the same bytes, never sealed again.
  5. **Opening.** The reader takes the sequence name and the number from the name of the
     object it read (STO-3.5), never from its bytes; takes the configured key whose identifier
     is the first 8 bytes; computes the associated data with them, and opens. A step does not
     open when it is shorter than 37 or longer than 5 000 036 bytes (it is read no further),
     when no configured key has its identifier, or when the tag fails. What opens is a
     `ceyx.step`, read as CON-37.3 says.

  A session step that does not open ends the session (SGN-4.3); an attempt step that does not
  open ends the attempt as an unknown `state` (`CYX_SIGN_FAILED`, SGN-3.5); a renewal claim
  step that does not open ends its session.
- **STO-7.7.** **Sessions from memory.** A request on a session the server holds makes no
  storage request. The first request on a session a server does not hold costs at most 3 reads.
  A held session is read again when a feed record names it, and at least every 5 minutes. A
  server that holds tokens about to expire reads the session again before it renews.
- **STO-7.8.** On the signal to stop (ADM-8.6) a server writes the record "leaving" as the last
  of its feed. The others stop counting it at once.
- **STO-7.9.** A server that does not know an `open` of CON-9 reads the session again before it
  answers `not_found` (STO-7.7).

## Errors

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_STO_UNAVAILABLE` | The store cannot be reached, gives no credentials, or an act was abandoned twice | `unavailable` | Storage is not available now. | STO-3.16, STO-4.7, STO-11.3 |
| `CYX_STO_NOT_SUPPORTED` | The store fails the proof | `unavailable` | This store does not do what Ceyx needs. | STO-4.2 |
| `CYX_STO_CONFLICT` | Another writer took the step | `conflict` | Someone changed this first. | STO-3.3 |
| `CYX_STO_CORRUPT` | A content object does not match its name, or a step its checksum | `internal` | A stored object is damaged. | STO-3.1, STO-3.7 |
| `CYX_STO_FOLDER_IN_USE` | A second server on a local folder | `unavailable` | Another Ceyx server is using this folder. | STO-4.3 |
| `CYX_STO_FOLDER_UNSUPPORTED` | A folder without hard links or on a network share | `unavailable` | This folder cannot be used for storage. | STO-4.10 |
| `CYX_STO_CLOCK_SKEW` | The clock differs from the store's by more than 5 seconds | `unavailable` | The clock of this server is wrong. | STO-4.5 |
| `CYX_STO_INDEX_BEHIND` | The server has not followed the feeds in time | `unavailable` | This server is catching up. Try again. | STO-5.10 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | The same content saved twice | One object | STO-3.1 |
| 1a | Content of SHA-256 `ab…` written, then the same bytes again | The object `content/ab…/0`; the second "create" answered "exists" is a success | STO-3.1 |
| 2 | Two servers publish the same draft at once | One succeeds, one `CYX_STO_CONFLICT` | STO-3.3 |
| 3 | A server stops between content and step | The content is unused and later removed; nothing visible | STO-3.4, STO-9.1 |
| 4 | A sequence of 5 000 steps, known at step 4 998 and not known at all | Three reads; one list and two reads | STO-3.5 |
| 4a | Beside the steps of `items/a`: the objects `items/a/000000000/1`, `items/a/notes` and a sequence `items/a2`; a sequence name of 490 characters, and one named `content/x` | The three objects are not steps of `items/a`; each of the two names is `CYX_INTERNAL` | STO-3.5 |
| 4b | A sequence whose steps 1 to 3 are void; one whose step 4 holds a state and steps 5 and 6 are void; the same with step 5 deleted | No state; step 4; `CYX_STO_CORRUPT` | STO-3.2 |
| 5 | A store that lists in any order, and one whose lists are 60 seconds late | Same results | STO-3.6, STO-4.1 |
| 6 | A store where the second "create" succeeds | Ceyx does not start: `CYX_STO_NOT_SUPPORTED` | STO-4.2 |
| 6a | A store that answers 503, or nothing, to the "create" of the proof at start | Ceyx does not start: `CYX_STO_UNAVAILABLE` | STO-4.2 |
| 6b | The same in the hourly proof of a server that writes; in the proof of a server in read-only mode | It stays able to write; it stays read-only; each makes the proof again after one minute | STO-4.2, ADM-6.7 |
| 7 | A rename on server A | Listed on B within 5 seconds; on A at once | STO-5.3 |
| 8 | A link revoked on A, opened on B after 5 seconds | Refused | STO-5.3 |
| 9 | A new server with a snapshot and 5 000 later feed records | Same index as the others | STO-5.5 |
| 10 | A draft of 120 edits read by a new server | Same identity as on the editing server | STO-6.2 |
| 11 | A content object altered in the store; a step with one byte changed | `CYX_STO_CORRUPT`; not served | STO-3.1, STO-3.7 |
| 12 | A "create" that succeeds and times out, sent again | The act succeeds once; no `conflict` | STO-3.8 |
| 12a | Three "create" answers in a row "unclear", each read after them absent | The same bytes sent three times; the act ends with `CYX_STO_UNAVAILABLE` | STO-3.8 |
| 13 | A "create" answered 409 | Sent again; decided as case 12 | STO-4.6 |
| 14 | Step 9 of a feed readable before step 8 | No reader uses 9 before 8 | STO-3.9 |
| 15 | A writer held 30 seconds between announcement and step | It abandons; the others write a void step; its late "create" fails | STO-3.16, STO-5.8, STO-3.11 |
| 16 | A writer stops for good after its announcement | Settled by a void step within 60 seconds on every server; checks about the item read storage meanwhile | STO-5.8 |
| 17 | Two servers create "Sales" in one folder at once, 1 000 times | One succeeds, one `CYX_LIB_NAME_TAKEN`, each time | STO-3.12 |
| 18 | A server stops between claim and item step; the name is asked 11 seconds later | Given, after a void step | STO-3.12 |
| 19 | Two folder moves that would form a cycle, at once | One is written; the other, checked again on the tree it finds, is not written and answers `CYX_LIB_FOLDER_CYCLE` (CON-17.9) | STO-3.13 |
| 20 | An item moved into a folder deleted at the same moment | The item is in the Trash bin | STO-3.14 |
| 21 | A second `ceyx serve` on a local folder; `ceyx backup` beside the first | `CYX_STO_FOLDER_IN_USE`; the backup runs | STO-4.3 |
| 22 | A clock 6 seconds from the store's | Does not start: `CYX_STO_CLOCK_SKEW` | STO-4.5 |
| 23 | Each of the three credential sources; an expired temporary credential | Works; renewed before use | STO-4.7 |
| 23a | Web identity: the token file replaced between two attempts | The second attempt sends the new token | STO-4.20 |
| 23b | A set that expires in 4 minutes; the token service down | Requests go on with the set; one attempt every 10 seconds; after the expiry, `CYX_STO_UNAVAILABLE` | STO-4.19 |
| 23c | Ten requests at once with no set held | One attempt; the ten wait for it | STO-4.19 |
| 23d | `AWS_CONTAINER_CREDENTIALS_FULL_URI` at `http://192.0.2.1/creds` | A failed attempt, no call made | STO-4.21 |
| 23e | The instance metadata service answers the token `PUT` with 403 | A failed attempt; no `GET` made | STO-4.21 |
| 23f | A token service answer of 70 KiB, or without `SessionToken` | A failed attempt | STO-4.19, STO-4.20 |
| 24 | A list of 2 500 names; a second page that fails | All names; an error | STO-4.8 |
| 25 | The process killed at each point of a local "create" | The final name holds the whole file or nothing | STO-4.9 |
| 26 | A folder on a network share | `CYX_STO_FOLDER_UNSUPPORTED` | STO-4.10 |
| 27 | A publication with grants removed on another server 1 second before | Refused: the grants are read from storage | STO-5.4 |
| 28 | A server cut from the store for 11 seconds | `CYX_STO_INDEX_BEHIND` for lists, links and sessions; not ready | STO-5.10 |
| 29 | A server that stops without "leaving" | Its feed is closed after 90 seconds; if it comes back it takes a new identity | STO-5.9 |
| 30 | A search for a word in the body of a text block; 300 matches | Not found; pages of 200 | STO-5.12 |
| 31 | An idle hour with three servers | At most 5 reads per round and server, plus two for each object found; at most 3 writes per minute; no list | STO-5.13 |
| 32 | 100 announcements in 50 ms on one server | At most two feed objects | STO-5.14 |
| 33 | An edit sent again with its key after `base` moved | The first answer again; one step | STO-6.4 |
| 34 | A draft held in memory on A, edited on B | A reads the new steps before it answers | STO-6.5 |
| 35 | Two servers renew one session; the first stops | One renewal; another server renews after 30 seconds | STO-7.2 |
| 36 | An author closes the editor without a word | Not present after 90 seconds; no object rewritten | STO-7.3 |
| 37 | Two servers take the same work step | One does the work; with both doing it, the result is correct | STO-7.4 |
| 38 | The names of session objects; a session step copied under another name | No identifier in a name; the copy does not open | STO-7.6 |
| 38a | The session identifier of the bytes 0x00 to 0x1f; step 1 of its sequence sealed under the key of the bytes 0x20 to 0x3f | The sequence `sessions/630dcd2966c4336691125448bbb25b4ff412a49c732db2c8abc1b8581bd710dd`; the key identifier `212112aa83f9d24b`; the associated data of 91 bytes `004973657373696f6e732f363330646364323936366334333336363931313235343438626262323562346666343132613439633733326462326338616263316238353831626437313064640000000000000001212112aa83f9d24b` | STO-2.3, STO-7.6, SGN-4.12 |
| 38b | The 2 bytes `{}` sealed as step 1 of 38a with the nonce of the bytes 0x00 to 0x0b | The object of 38 bytes `212112aa83f9d24b000102030405060708090a0b272fd2b3ffaa78bff484c91db4657f02d90b`; it opens to `{}`, which is a damaged step (CON-37.3) | STO-7.6 |
| 38c | The attempt of `state` `state-example-1`, step 2, under the key of 38a | The sequence `sign_in_attempts/8f95ce9d8a8c85faab7b75ea5055c33f356652616943c3073162a6036c2615f1`; associated data of 99 bytes whose SHA-256 is `27ede2792e0da78acad668801dde0fddc3f4be806d52e45b3ef73332dc163613` | STO-2.3, STO-7.6 |
| 38d | The claim of generation 3 of the session of 38a, step 2, under the key of the bytes 0x40 to 0x5f | The sequence `renewal_claims/630dcd2966c4336691125448bbb25b4ff412a49c732db2c8abc1b8581bd710dd/3`; the key identifier `a63219ee96588a82`; associated data of 99 bytes whose SHA-256 is `254db62eac589d8db2fa91c01e577117b1f35908b6b07920fca0471526e84bec` | STO-2.3, STO-7.2, STO-7.6 |
| 38e | The object of 38b read as step 2 of its sequence; with its first byte changed; with one byte of its tag changed; cut to 36 bytes | Does not open, each; the session ends | STO-7.6 |
| 38f | A renewal claim step that does not open | Its session ends | STO-7.6 |
| 38g | A sealed step sent again after an unclear create | The same bytes, the same nonce | STO-7.6, STO-3.8 |
| 39 | 1 000 requests on a held session | No storage request | STO-7.7 |
| 40 | Every feed record | Identifiers and numbers only | STO-5.15 |
| 41 | The step of a feed that tells of a sign-out is damaged; the session is used on another server 11 seconds later; a folder is opened there | 401; the folder answers; Health names the feed and the step; the server stays ready | STO-5.17 |
| 42 | The store takes 5 seconds to create a step; the person closes the connection meanwhile, during the record, the announcement and the step in turn | The act is done, its record says so, another server shows it; the next act on that server is done | STO-3.17 |
| 43 | One connection that asks for 300 acts and leaves each at once; then the connection closes | Never more than 100 at once; its place is free when the last one ends | STO-3.17, CON-29.13 |
| 44 | A tree of 10 000 folders held by a server; one folder is renamed | The act reads the last step and no part it holds; it writes one part | STO-3.13 |
| 45 | An index of 100 000 items whose snapshot is due | The rounds go on and a person is answered while it is read out, built and written; the snapshot is written; its bytes are those of CON-54.1 | STO-5.5, STO-5.10 |

## To verify

- Which object stores honor `If-None-Match: *` and answer a read by name with the last write:
  each one in CI before it is named in the installation guide (STO-4.4).
- How long after a client's time-out a store may still complete a "create". The design holds
  for any delay (STO-3.11); the 10 seconds of STO-3.16 only keep void steps rare.

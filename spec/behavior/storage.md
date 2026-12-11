# 13. Storage

How Ceyx keeps what it stores (8.1, PRI-14) on object storage or a local folder, with several
servers and no database, and how lists and search answer within the times of STO-12. It answers
8.10. This file holds the model (STO-1 to STO-7); [`storage-upkeep.md`](storage-upkeep.md) holds
the activity log, removing, protection, copies and the measurement (STO-8 to STO-12).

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
  kept. After that time it is removed as STO-9 says. "Old steps" are the steps before the last
  one of a sequence whose steps hold the whole state (STO-3.10).

| What | Form | Kept until |
|---|---|---|
| Content: dashboards, panels, view states | `ceyx.dashboard`, `ceyx.panel`, `ceyx.view_state` | No step that is kept names it |
| State of each item | `ceyx.entry`, a sequence | The item leaves the Trash bin (CON-16.8) |
| Draft history, with the key of each edit | `ceyx.edit`, a sequence | STO-6.3 |
| Proposals | `ceyx.edit` beside the draft (CON-5.10) | Accepted, rejected or 30 days old [Default] |
| Folder tree | One sequence (STO-3.13) | Never; steps before the last whole tree, after 400 days |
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
| Renewal claims | A sequence per session and token generation (STO-7.2) | With their session |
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

## STO-3 Objects, steps and how an act is decided

- **STO-3.1.** **Content** is named by its identity: the SHA-256 of its canonical bytes
  (CON-1.5), followed by a generation number, 0 unless STO-9.6 raised it. Writing the same
  content twice is one object. A content object is verified against its name when read; a
  mismatch is `CYX_STO_CORRUPT`, never served.
- **STO-3.2.** **A sequence** is what changes: the state of an entry, the edits of a draft,
  a folder's grants, a session. Each step is an object whose name ends in its number,
  written with "create". The state is the step with the highest number that is not void
  (STO-3.11).
- **STO-3.3.** Two servers that write the same step at once: one "create" succeeds. The other
  reads the step, finds another writer (STO-3.8), and its act answers `conflict` (CON-16.9,
  CON-5.6) or is tried again on the new state when the act allows it. This is the only way
  concurrency is decided.
- **STO-3.4.** Content is always written before the step that names it, so a step never
  names something missing.
- **STO-3.5.** A step is named `<sequence>/<block>/<number>`: the number in 12 digits, the block
  the number divided by 1 000 in 9 digits. The first step of a sequence is 1. A server that knows step n of a sequence finds its
  end by reading n+1, n+2 and so on until one is absent. A server that knows no step lists the
  blocks and the last block, then reads forward the same way. So the answer never rests on a
  list, and a known sequence costs one read to confirm.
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
  STO-3.3. A time-out is never answered as `conflict`.
- **STO-3.9.** **No gaps.** A writer creates step n+1 only after it has read step n. A reader
  advances only through contiguous numbers: it never uses step n+1 before it holds step n.
- **STO-3.10.** A step holds the whole state of its sequence, except in three sequences of
  changes: a draft (STO-6.1), the folder tree (STO-3.13) and a feed (STO-5.1).
- **STO-3.11.** **A void step** changes nothing. A server writes it in the sequence of another
  server's act to settle an act that was promised and not seen (STO-5.8, STO-3.12). It names
  what it settles. "Create" decides between the void step and the late step of the act: the
  loser's act is not done.
- **STO-3.12.** **Name claims** decide CON-16.3. A claim sequence is named by the SHA-256 of
  the folder identifier, the kind and the name as CNV-4 normalizes it. To give an item a name
  in a folder (create, rename, move, recover), the server:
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
  the same name (CNV-4), make a cycle or pass the depth of CON-17. Every 100 steps the step
  also names the whole tree as content.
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

## STO-4 What Ceyx needs from the store

- **STO-4.1.** A "create" that fails when the object exists, and a read by name that shows a
  write as soon as it has answered and answers "absent" for a name never written. Object stores
  without both are not supported. A list need not be current: Ceyx lists only to start without
  a snapshot (STO-5.16), to clean (STO-9), to check and to copy (STO-11), and each of those
  confirms by reading (STO-3.5).
- **STO-4.2.** At start, and every hour, Ceyx proves it: it creates a test object twice (the
  second must answer "exists"), reads it, reads a name never written (must be absent), and
  measures the clock (STO-4.5). If the proof fails at start, Ceyx does not start
  (`CYX_STO_NOT_SUPPORTED`). If it fails later, the server goes read-only (ADM-6.6).
- **STO-4.3.** A local folder serves one `ceyx serve` (8.9). It takes a lock on the folder and a
  second one is refused with `CYX_STO_FOLDER_IN_USE`. The other commands (ADM-7.1) may run
  beside it: they read, and write, as any server does.
- **STO-4.4.** The stores tested in CI are named in the installation guide (ADM-9.1); another
  store is the installer's risk until it passes STO-4.2 and STO-12.
- **STO-4.5.** **Clocks.** Ceyx compares its clock with the `Date` header of the store's answers
  at start, in every proof and in `ceyx check`. Above 5 seconds of difference it does not start,
  or goes read-only, with `CYX_STO_CLOCK_SKEW`. Health shows the difference. A local folder
  needs no such check.
- **STO-4.6.** On object storage, "create" is a PUT with the header `If-None-Match: *`. Status
  412 means "exists". Status 409, a 5xx and a time-out have no clear answer (STO-3.8). Time-outs
  are those of PRF-4; repeats follow PRF-5, with a growing pause and a random part taken from
  the ports.
- **STO-4.7.** The storage client reads its credentials from one of three sources, named in the
  configuration (ADM-2.2): static keys from a file or the environment; a web identity token
  file; the role endpoint of the instance or the container. Temporary credentials are renewed
  before they expire. The configuration also names the endpoint, the region, and path-style or
  virtual-host addressing. A credential that cannot be obtained is `CYX_STO_UNAVAILABLE`.
- **STO-4.8.** Lists use `ListObjectsV2` only, read page by page to the end with a reader for
  that one XML answer written inside the storage module. A list cut short is an error, never a
  shorter answer.
- **STO-4.9.** On a local folder, "create" is: make the directories of the name that are
  missing, each flushed with its parent; write the bytes under a temporary name, flush them to
  disk, hard-link the temporary name to the final name (which fails if it exists), flush the
  directory, remove the temporary name. Temporary names left by a stop are removed at start. A
  file under a final name is therefore always whole. When the link succeeded and a later step
  fails, the create has no clear answer (STO-3.8); a failure before the link answers
  `CYX_STO_UNAVAILABLE`. When `/proc/self/mountinfo` cannot be read, or the operating system
  refuses the lock for a reason other than another holder, the folder is refused with
  `CYX_STO_FOLDER_UNSUPPORTED`.
- **STO-4.10.** A folder on a file system without hard links, or on a network share, is refused
  at start with `CYX_STO_FOLDER_UNSUPPORTED`. Before the lock, the folder is tried: a test object
  is created by the steps of STO-4.9 and linked once more under a second name; a failure refuses
  the folder. A network share is told by what the platform gives without a library beyond the
  standard one: on Linux, the type of the mount that holds the folder, read from
  `/proc/self/mountinfo`, is one of `nfs`, `nfs4`, `cifs`, `smb3`, `smbfs`, `9p`, `afs`, `ceph`,
  `glusterfs`, `lustre` or `fuse.sshfs`; on Windows, the canonical path of the folder is a UNC
  path (`\\?\UNC\`). macOS gives no such answer without a library: there the installation guide
  (ADM-9.1) asks for a local disk, and only the trial applies.
- **STO-4.11.** **Names.** An object name is 1 to 512 characters of `a`–`z`, `0`–`9`, `-`, `_`,
  `.` and `/`, in segments separated by `/`: no segment is empty, and none starts with `.`. A
  name outside that form is a defect of the caller (`CYX_INTERNAL`). On a local folder, the
  object `a/b/c` is the file `c` in the directories `a/b` under the folder, made when needed;
  the temporary name of STO-4.9 is, in the same directory, `.` followed by the last segment,
  `.`, 32 lowercase hexadecimal characters of the randomness port, and `.tmp`; the lock of STO-4.3
  is an exclusive lock of the operating system on the file `.ceyx-lock` at the folder's root,
  held for the life of `ceyx serve`. Because no segment of a name starts with `.`, neither
  collides with an object, and a list never shows them. No object name is another name followed
  by `/` and more: a name is never the directory of another. On a local folder, a create or a
  read whose name is a directory, or whose directories hold a file, is a defect of the caller
  (`CYX_INTERNAL`). On Windows the directory is not
  flushed (step 4 of STO-4.9): the standard library cannot open a directory there, and NTFS
  journals the link.
- **STO-4.12.** **Answers of the store.** On object storage: a read answered 404 is "absent"; a
  create answered 412 is "exists"; 409, a 5xx, a failure or an expired limit of a create is
  "unclear" (STO-3.8); any other status outside `2xx` of any call is `CYX_STO_UNAVAILABLE`. A
  read accepts at most the size its caller states; a larger object is `CYX_STO_CORRUPT`. That
  maximum bounds an object found (`2xx`); the body of any other answer is read up to the larger
  of that maximum and 64 KiB and never kept, and an answer whose body passes that larger bound,
  whatever its status, is `CYX_STO_CORRUPT`. A create or a delete reads the body of its answer
  up to 64 KiB; a larger one is a failure of the call: "unclear" for a create,
  `CYX_STO_UNAVAILABLE` for a delete. Each object is sent with `Content-Type: application/octet-stream`, and nothing of its body is
  logged (ADM-6.3).
- **STO-4.13.** **Signature.** Every request is signed with Signature Version 4 for the service
  `s3` and the configured region (CFG-5.3), as the AWS documentation states it. The signed
  headers are `host`, `x-amz-content-sha256` (the SHA-256 of the body in lowercase
  hexadecimal; that of no bytes for a request without a body), `x-amz-date`, and, when present,
  `if-none-match`, `range` and `x-amz-security-token`. The time of `x-amz-date` comes from the
  clock port. HMAC-SHA256 and SHA-256 come from the door Crypto.
- **STO-4.14.** **The clock of the store.** The `Date` header of an answer is read in the form
  IMF-fixdate of RFC 9110 (`Sun, 06 Nov 1994 08:49:37 GMT`), and only in it. The difference of
  STO-4.5 is the absolute difference between that instant and the clock port's at the end of
  the call, less the duration of the call on the monotonic clock. An answer of the proof
  without a readable `Date` fails the proof (`CYX_STO_NOT_SUPPORTED`).
- **STO-4.15.** **The proof object** of STO-4.2 is named `proof/` followed by the 32 lowercase
  hexadecimal characters of a new identifier of the port; the name never written is the same
  followed by `-absent`. Its body is the 16 bytes of the identifier.
- **STO-4.16.** **The wait of the storage codes** (ERR-2.2): `retry_after_seconds` is 5 for
  `CYX_STO_UNAVAILABLE`, 2 for `CYX_STO_INDEX_BEHIND`, and 60 for the codes that stop a start:
  `CYX_STO_NOT_SUPPORTED`, `CYX_STO_FOLDER_IN_USE`, `CYX_STO_FOLDER_UNSUPPORTED` and
  `CYX_STO_CLOCK_SKEW`.
- **STO-4.17.** **Addresses and static keys.** The key of an object is the prefix of CFG-5.2
  followed by `/` and its name, or its name alone without a prefix. Path style addresses it as
  `<endpoint>/<bucket>/<key>`, virtual-host style as `<scheme>://<bucket>.<host of the
  endpoint>/<key>`. The source `environment` of CFG-5.5 reads `AWS_ACCESS_KEY_ID`,
  `AWS_SECRET_ACCESS_KEY` and, when it is set, `AWS_SESSION_TOKEN`; the source `{ file = … }`
  reads a file of two lines, the key identifier and then the secret key, each without spaces,
  one final line end allowed. A key missing or empty is `CYX_STO_UNAVAILABLE` at start. The keys
  are read once, at start, and never logged (ADM-6.3).
- **STO-4.18.** **The answer of a list.** A page is asked with `list-type=2`, `prefix` (the key
  of the prefix asked) and, after the first, `continuation-token`. Its answer is read by the XML
  reader of technology 9.3.2: at most 4 MiB, at most 8 levels deep, no document type
  declaration, no entity but the five predefined ones and numeric character references; any
  other is `CYX_STO_UNAVAILABLE`. It reads `IsTruncated`, `NextContinuationToken` and the `Key`
  of each `Contents`; every other element is skipped with what it holds. A key outside the
  prefix, or whose rest is not a name of STO-4.11, is left out of the list. A page that says it
  is truncated and gives no token, or gives a token already given in the same list, is
  `CYX_STO_UNAVAILABLE`.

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
  that starts loads the last snapshot and reads the feeds after it.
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
  closed has written nothing since: it takes a new identity, registers again and goes on. A feed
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
  most N + 1 reads per round, 3 writes per minute and no list, besides the hourly proof. STO-12
  counts the requests of an idle hour and fails above it.
- **STO-5.14.** **Writing in groups.** A feed object carries every record the server had waiting,
  at most 1 000 records and 1 MiB, and a server writes at most one feed object every 50 ms.
  A record is written when its object's "create" has answered.
- **STO-5.15.** Each feed record holds a kind of a closed list (`announcement`, `done`, `notice`,
  `alive`, `leaving`, `closed`), identifiers and numbers. It never holds a name, a title or a
  text (STO-10.3).
- **STO-5.16.** **Start without a snapshot.** A server with no snapshot it can verify first
  registers and notes the end of every feed, then lists and reads every sequence, then reads
  the feeds from the ends it noted. It is not ready until then (ADM-6.1); Health says
  "rebuilding the index". STO-12 bounds the time.

## STO-6 Drafts

- **STO-6.1.** A draft is a sequence of edits (CON-5.12). Every 50 edits [Default], and at
  each restore point of the draft (CON-5.18), the whole document is also stored as content.
- **STO-6.2.** The current draft is the last stored document plus the edits after it,
  applied again (applying is a pure function). A server keeps it in memory while someone
  edits.
- **STO-6.3.** When a version is published, the draft's history is kept 90 days [Default],
  then reduced to its restore points. Published versions are never reduced.
- **STO-6.4.** The `key` of an edit (CON-5) is stored in its step. When an edit arrives on a
  `base` that has moved, the server looks for the key in the steps after `base`: when found,
  it returns the answer of that step again and writes nothing. A key is kept as long as its step.
- **STO-6.5.** A draft kept in memory is used to answer only when its last step is still the
  last in storage (one read, STO-3.5), or when the "create" of the next step succeeds. Otherwise
  the server reads the missing steps first.
- **STO-6.6.** Saving an edit costs one "create", plus one content object every 50 edits. It is
  never announced (STO-5.6) and writes no activity record.

## STO-7 Sessions, presence and one-at-a-time work

- **STO-7.1.** A session is a sequence, sealed (STO-7.6). "Last used" is written at most
  once every 5 minutes, and only for use as SGN-4.8 defines it; the use that answers a
  warning (SGN-4.7) is written at once. The idle end is the recorded "last used" plus the idle
  time, so every server computes the same end and the warning of CON-14.8 is never early. Each step after the first is followed by a notice (STO-5.11).
- **STO-7.2.** One renewal at a time (SGN-5.4). A renewal claim is a sequence per session and
  token generation. The server that creates its first step renews and writes the session's step
  with the next generation. The others read the session at every round for 30 seconds. If the
  new generation has not come, one of them creates the next step of the claim and renews
  itself. This is the only case where Ceyx may use a refresh token twice; if the provider then
  refuses, the session ends (SGN-5.5).
- **STO-7.3.** Who has a draft open (10.8) is a notice in the server's feed, with the draft, the
  session's name (STO-7.6) and the instant, written again every 30 seconds while the draft is
  open. A person is present while their last such record is younger than 90 seconds. Nothing is
  overwritten and nothing expires by itself: the records go with the feed (STO-2.1).
- **STO-7.4.** Work that only one server does at a time (snapshots, cleaning, closing a day of
  the activity log, the monthly verification) is taken by creating the next step of that work's
  sequence; whoever creates it does the work and writes a notice. The next step is due when the
  time of the work has passed since the last step, on the taker's clock. A server that stops in
  the middle is followed by the next step. Never a clock slot, and no lock is held or released.
  All such work gives a correct result when two servers do it at once.
- **STO-7.5.** Each server writes a sign of life in its feed every 30 seconds [Default]: its
  version, the layouts it writes, the contract versions it reads and a hash of its configuration
  of roles and keys. A server is alive for another one while the other has read a sign of life
  from it in the last 90 seconds of its own clock. From them every server knows how many are
  alive (ADM-5.3), whether all run the same version (STO-11.5, STO-11.7) and whether their
  configurations differ (ADM-2.4).
- **STO-7.6.** A session and a sign-in attempt are named by the SHA-256 of their identifier,
  never by the identifier, and each step is sealed as SGN-4.2 says, bound to its name, its
  number and its key. A sealed step is the 12 bytes of its nonce, then the ciphertext, then the
  16-byte tag. A step that does not open, or shorter than 28 bytes, ends the session.
- **STO-7.7.** **Sessions from memory.** A request on a session the server holds makes no
  storage request. The first request on a session a server does not hold costs at most 3 reads.
  A held session is read again when a feed record names it, and at least every 5 minutes. A
  server that does not know an `open` of CON-9, or holds tokens about to expire, reads the
  session again before it answers `not_found` or renews.
- **STO-7.8.** On the signal to stop (ADM-8.6) a server writes the record "leaving" as the last
  of its feed. The others stop counting it at once.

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
| 2 | Two servers publish the same draft at once | One succeeds, one `CYX_STO_CONFLICT` | STO-3.3 |
| 3 | A server stops between content and step | The content is unused and later removed; nothing visible | STO-3.4, STO-9.1 |
| 4 | A sequence of 5 000 steps, known at step 4 998 and not known at all | Three reads; two lists and two reads | STO-3.5 |
| 5 | A store that lists in any order, and one whose lists are 60 seconds late | Same results | STO-3.6, STO-4.1 |
| 6 | A store where the second "create" succeeds | Ceyx does not start: `CYX_STO_NOT_SUPPORTED` | STO-4.2 |
| 7 | A rename on server A | Listed on B within 5 seconds; on A at once | STO-5.3 |
| 8 | A link revoked on A, opened on B after 5 seconds | Refused | STO-5.3 |
| 9 | A new server with a snapshot and 5 000 later feed records | Same index as the others | STO-5.5 |
| 10 | A draft of 120 edits read by a new server | Same identity as on the editing server | STO-6.2 |
| 11 | A content object altered in the store; a step with one byte changed | `CYX_STO_CORRUPT`; not served | STO-3.1, STO-3.7 |
| 12 | A "create" that succeeds and times out, sent again | The act succeeds once; no `conflict` | STO-3.8 |
| 13 | A "create" answered 409 | Sent again; decided as case 12 | STO-4.6 |
| 14 | Step 9 of a feed readable before step 8 | No reader uses 9 before 8 | STO-3.9 |
| 15 | A writer held 30 seconds between announcement and step | It abandons; the others write a void step; its late "create" fails | STO-3.16, STO-5.8, STO-3.11 |
| 16 | A writer stops for good after its announcement | Settled by a void step within 60 seconds on every server; checks about the item read storage meanwhile | STO-5.8 |
| 17 | Two servers create "Sales" in one folder at once, 1 000 times | One succeeds, one `CYX_LIB_NAME_TAKEN`, each time | STO-3.12 |
| 18 | A server stops between claim and item step; the name is asked 11 seconds later | Given, after a void step | STO-3.12 |
| 19 | Two folder moves that would form a cycle, at once | One succeeds, one `CYX_STO_CONFLICT` | STO-3.13 |
| 20 | An item moved into a folder deleted at the same moment | The item is in the Trash bin | STO-3.14 |
| 21 | A second `ceyx serve` on a local folder; `ceyx backup` beside the first | `CYX_STO_FOLDER_IN_USE`; the backup runs | STO-4.3 |
| 22 | A clock 6 seconds from the store's | Does not start: `CYX_STO_CLOCK_SKEW` | STO-4.5 |
| 23 | Each of the three credential sources; an expired temporary credential | Works; renewed before use | STO-4.7 |
| 24 | A list of 2 500 names; a second page that fails | All names; an error | STO-4.8 |
| 25 | The process killed at each point of a local "create" | The final name holds the whole file or nothing | STO-4.9 |
| 26 | A folder on a network share | `CYX_STO_FOLDER_UNSUPPORTED` | STO-4.10 |
| 27 | A publication with grants removed on another server 1 second before | Refused: the grants are read from storage | STO-5.4 |
| 28 | A server cut from the store for 11 seconds | `CYX_STO_INDEX_BEHIND` for lists, links and sessions; not ready | STO-5.10 |
| 29 | A server that stops without "leaving" | Its feed is closed after 90 seconds; if it comes back it takes a new identity | STO-5.9 |
| 30 | A search for a word in the body of a text block; 300 matches | Not found; pages of 200 | STO-5.12 |
| 31 | An idle hour with three servers | At most 4 reads per round and server; no list | STO-5.13 |
| 32 | 100 announcements in 50 ms on one server | At most two feed objects | STO-5.14 |
| 33 | An edit sent again with its key after `base` moved | The first answer again; one step | STO-6.4 |
| 34 | A draft held in memory on A, edited on B | A reads the new steps before it answers | STO-6.5 |
| 35 | Two servers renew one session; the first stops | One renewal; another server renews after 30 seconds | STO-7.2 |
| 36 | An author closes the editor without a word | Not present after 90 seconds; no object rewritten | STO-7.3 |
| 37 | Two servers take the same work step | One does the work; with both doing it, the result is correct | STO-7.4 |
| 38 | The names of session objects; a session step copied under another name | No identifier in a name; the copy does not open | STO-7.6 |
| 39 | 1 000 requests on a held session | No storage request | STO-7.7 |
| 40 | Every feed record | Identifiers and numbers only | STO-5.15 |

## To verify

- Which object stores honor `If-None-Match: *` and answer a read by name with the last write:
  each one in CI before it is named in the installation guide (STO-4.4).
- How long after a client's time-out a store may still complete a "create". The design holds
  for any delay (STO-3.11); the 10 seconds of STO-3.16 only keep void steps rare.

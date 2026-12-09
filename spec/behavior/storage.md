# 13. Storage

How Ceyx keeps what it stores (8.1, PRI-14) on object storage or a local folder, with several
servers and no database, and how lists and search stay fast. It answers 8.10.

## STO-1 Principles

- **STO-1.1.** One module reads and writes storage (8.5). It uses three operations only: write
  an object that must not exist yet ("create"), read, and list. It never changes an object
  in place and never depends on "update if unchanged" (8.9). Only cleaning deletes (STO-9).
- **STO-1.2.** Every object is written once. What changes over time is a sequence of objects,
  never an object.
- **STO-1.3.** Storage is the only truth. A server keeps in memory only copies it can build
  again from storage; any server serves any request (8.9).
- **STO-1.4.** Nothing is half saved. An act either left a complete record or left nothing a
  reader can meet.
- **STO-1.5.** No business data: no result, no value of a row (PRI-14). What is stored is in
  the table of STO-2 and nothing else.
- **STO-1.6.** Same layout on object storage and on a local folder, so an installation moves
  from one to the other by copying.

## STO-2 What is stored

| What | Contract | Kept until |
|---|---|---|
| Content: dashboards, panels, view states | `ceyx.dashboard`, `ceyx.panel`, `ceyx.view_state` | No sequence names it any more |
| State of each item | `ceyx.entry` | The item leaves the trash |
| Draft history | `ceyx.edit` | STO-6 |
| Folders and grants | `ceyx.folder` | Deleted |
| Public links | `ceyx.public_link` | Removed by the administrator |
| People | `ceyx.person` | Forgotten (CON-19.3) |
| Sessions and sign-in attempts | — (encrypted, SGN-4.2) | Ended, plus one day |
| Activity log | `ceyx.activity_record` | Its keeping time (CON-15.5) |
| Map resources, images of dashboards, company typefaces | — | Replaced or unused |
| Module manifests accepted by the administrator | `ceyx.ui_manifest` | Removed |

## STO-3 The two kinds of object

- **STO-3.1.** **Content** is named by its identity: the SHA-256 of its canonical bytes
  (CON-1.5). Writing the same content twice is one object. A content object is verified
  against its name when read; a mismatch is an error, never served.
- **STO-3.2.** **A sequence** is what changes: the state of an entry, the edits of a draft,
  a folder's grants, a session. Each step is an object whose name ends in its number,
  written with "create". The state is the step with the highest number.
- **STO-3.3.** Two servers that write the same step at once: one "create" succeeds, the
  other fails and its act answers `conflict` (CON-16.9, CON-5.6) or is tried again on the
  new state when the act allows it. This is the only way concurrency is decided.
- **STO-3.4.** Content is always written before the step that names it, so a step never
  names something missing.
- **STO-3.5.** Steps are grouped in blocks of 1 000 under their sequence, so finding the
  last step lists the blocks and then one block, whatever the length of the sequence.
- **STO-3.6.** Ceyx never relies on the order in which storage lists names: it sorts what it
  receives.

## STO-4 What Ceyx needs from the store

- **STO-4.1.** A "create" that fails when the object exists; reads and lists that show a
  write as soon as it has answered (strong consistency). Object stores without both are not
  supported.
- **STO-4.2.** At start, and every hour, Ceyx proves it: it creates a test object twice (the
  second must fail), lists it and reads it. If the proof fails Ceyx does not start, or stops
  accepting writes, and says why (6.6).
- **STO-4.3.** A local folder serves one server (8.9). Ceyx takes a lock on the folder and
  refuses to start a second server on it.
- **STO-4.4.** The stores tested in CI are named in the installation guide; another store is
  the installer's risk until it passes STO-4.2 and STO-12.

## STO-5 Lists and search without a database

- **STO-5.1.** **The feed.** Every act that changes what a list or a permission check would
  answer (an entry created, renamed, moved, published, sent to the trash; a folder or its
  grants; a public link; a session ended; a manifest) is announced in a feed. Each server has
  its own feed, a sequence only it writes, named by an
  identity it takes from the randomness port at start, so servers never compete to write the
  feed. A feed step names the item and the number of the step the act is about to write in
  the item's own sequence. It is written first; the "create" of the item's step then decides
  the act (STO-3.3).
- **STO-5.2.** **The index.** Each server keeps in memory an index built from the feed: per
  item its name, folder, tags, state, the catalog items it uses and its texts for search;
  per folder its grants. Lists, search, "used in" and permission checks are answered from
  the index, never by walking storage.
- **STO-5.3.** A server follows the feed every 2 seconds [Default]. So a change made on one
  server is seen by all within 5 seconds (CON-14.4, CON-18.4, SGN-4.3). The server that made
  the change sees it at once.
- **STO-5.4.** **Never stale where it matters.** An act that changes something reads the
  state from storage, not from the index (STO-3.3 decides). The index may be up to 5 seconds
  old only for reading lists and for the checks the contracts allow that delay.
- **STO-5.5.** **Snapshots.** One server at a time writes a snapshot of the index with the
  position it reflects in each feed. A server that starts loads the last snapshot and the
  feeds after it.
- **STO-5.6.** Draft edits do not go to the feed, except a mark "has unpublished changes"
  at the first edit after a publication and at most once a minute after that.
- **STO-5.8.** **Order does not matter.** A server that reads a feed step reads the item's state
  from storage and keeps, per item, the state with the highest step number. Feeds can therefore
  be read in any order and more than once with the same result. When the step announced is not
  there yet, the server looks again at each round for 30 seconds [Default]; an act that never
  wrote its step changed nothing, and its announcement is ignored.
- **STO-5.9.** The feeds are listed at every round, so a new server is followed from its first
  step. The feed of a server that has stopped is removed by cleaning once a snapshot covers all
  of it and the server has written no sign of life for a day [Default].
- **STO-5.7.** Designed for 100 000 items and 10 000 folders per installation [Default
  target], measured by STO-12. Beyond that the installation guide says what to expect.

## STO-6 Drafts

- **STO-6.1.** A draft is a sequence of edits (CON-5.12). Every 50 edits [Default], and at
  each restore point, the whole document is also stored as content.
- **STO-6.2.** The current draft is the last stored document plus the edits after it,
  applied again (applying is a pure function). A server keeps it in memory while someone
  edits.
- **STO-6.3.** When a version is published, the draft's history is kept 90 days [Default],
  then reduced to its restore points. Published versions are never reduced.

## STO-7 Sessions, presence and one-at-a-time work

- **STO-7.1.** A session is a sequence, encrypted (SGN-4.2). "Last used" is written at most
  once every 5 minutes, so the idle time is exact to 5 minutes.
- **STO-7.2.** One renewal at a time (SGN-5.4): the server that creates the step "renewal
  number N" renews; the others wait for step N+1.
- **STO-7.3.** Who has a draft open (10.8) is a small object per session and draft, written
  again every 30 seconds and read only by servers with someone in that draft; it disappears
  by itself when not renewed.
- **STO-7.4.** Work only one server may do at a time (snapshots, cleaning) is taken by
  creating the object of the current time slot; whoever creates it does the work. No lock is
  ever held or released, so none can be left behind.
- **STO-7.5.** Each server writes a sign of life every 30 seconds [Default]: its identity, its
  version, the layout it writes and a hash of its configuration of roles. From them every
  server knows how many are alive (ADM-5.3), whether all run the same version (STO-11.5) and
  whether their configurations differ (ADM-2.4).

## STO-8 Activity log

- **STO-8.1.** Each server writes its own chain per day, one object per record, written
  before the act answers (CON-15.4). No two servers write to the same chain.
- **STO-8.2.** After a day closes, its records are joined into a few objects for reading;
  the chain and every record's identity stay verifiable. Reading by person, object, act or
  time reads those objects of the days asked.

## STO-9 Removing

- **STO-9.1.** Only the cleaning work removes objects, and only what STO-2 says may go:
  items past their time in the trash, reduced draft history, ended sessions, activity older
  than its keeping time, view states unused for 13 months (CON-8.6), content no sequence
  names any more.
- **STO-9.2.** "Used" for a view state is one mark per state per month.
- **STO-9.3.** Removing waits 24 hours [Default] after a thing became removable, so a slow
  server never needs something just removed.
- **STO-9.4.** Forgetting a person (CON-19.3) removes their record, views and sessions at
  once and writes the act in the activity log.

## STO-10 Protection

- **STO-10.1.** Sessions and sign-in attempts are encrypted and authenticated with a key of
  the configuration (SGN-2). Public links hold only hashes (CON-18). Everything else relies
  on the store's own encryption at rest and access rules, which the installation guide
  requires.
- **STO-10.2.** Ceyx needs read, create, list and delete on its own prefix and nothing
  else. It never needs to make an object public.
- **STO-10.3.** Names of objects hold only identifiers and numbers: never a person's name,
  an e-mail, a dashboard title or a value.

## STO-11 Copies, moving and repair

- **STO-11.1.** A copy of the bucket or folder taken at any moment can be restored. `ceyx
  storage check` reads a store, verifies every content object against its name and every
  sequence for gaps, and lists what a restore would drop (steps copied without their
  content); it changes nothing unless asked.
- **STO-11.2.** The layout has a version, written once in the store. A newer Ceyx reads an
  older layout (CON-1.4); it never rewrites it in place. An older Ceyx refuses a newer
  layout.
- **STO-11.4.** `ceyx backup` writes one archive of everything of STO-2 except sessions and
  sign-in attempts, consistent as of the moment it starts: it holds no secret and no key.
  `ceyx restore` verifies the whole archive first (every content against its name, every
  sequence without gaps, the layout version) and refuses a damaged one or one of a newer
  layout; it writes only into an empty store. Both are tested in CI on every release, a
  restore of the previous version's archive included.
- **STO-11.5.** A change of layout never stops the service. A newer Ceyx reads both layouts and
  keeps writing the old one while any server alive runs the older version (STO-7.5). When all
  run the newer one, it records a restore point (the position of every sequence) and starts
  writing the new layout. Objects of the old layout are never rewritten, so the store can be
  taken back to the restore point. Every Ceyx 1.x reads every earlier 1.x layout.
- **STO-11.6.** Besides the check at every read (STO-3.1), the cleaning work verifies every content
  object against its name once a month [Default] and reports damage in Health; a damaged
  object is never served and never deleted by Ceyx.
- **STO-11.3.** When storage cannot be reached, Ceyx refuses to save and says so; reading
  what is already open continues while it can (6.6).

## STO-12 The measurement that closes this chapter

Run in CI against an object store in a container, with three servers (8, Verification):

| Measure | Must be |
|---|---|
| 50 authors each saving an edit per second for 5 minutes, 5 of them on the same draft | No edit lost, none applied twice; conflicts only on the shared draft; saving adds under 150 ms at the 95th percentile |
| A list of a folder and a search, with 100 000 items | Under 100 ms and under 200 ms at the 95th percentile |
| A server starting with 100 000 items | Ready in under 30 seconds |
| A change on one server seen on the others | Within 5 seconds, always |
| A server stopped in the middle of every kind of write | Nothing half saved; the index of every server equals one built again from storage; `ceyx storage check` finds no error |
| 200 acts per second for 5 minutes over three servers | No write of the feed fails by competition; every server's index is the same within 5 seconds |
| Two servers renewing one session at once, 1 000 times | One renewal each time |

If a measure fails, this chapter is reopened before any work that depends on it starts.

## Errors

| Code | When | Class |
|---|---|---|
| `CYX_STO_UNAVAILABLE` | The store cannot be reached | `unavailable` |
| `CYX_STO_NOT_SUPPORTED` | The store fails the proof of STO-4.2 | `unavailable` |
| `CYX_STO_CONFLICT` | Another write took the step (STO-3.3) | `conflict` |
| `CYX_STO_CORRUPT` | A content object does not match its name | `internal` |
| `CYX_STO_LAYOUT_NEWER` | The store was written by a newer Ceyx | `unavailable` |
| `CYX_STO_FOLDER_IN_USE` | A second server on a local folder | `unavailable` |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | The same content saved twice | One object | STO-3.1 |
| 2 | Two servers publish the same draft at once | One succeeds, one `conflict` | STO-3.3 |
| 3 | A server stops between content and step | The content is unused and later removed; nothing visible | STO-3.4, STO-9.1 |
| 4 | A sequence of 5 000 steps | Its state found by listing blocks and one block | STO-3.5 |
| 5 | A store that lists in any order | Same results | STO-3.6 |
| 6 | A store where the second "create" succeeds | Ceyx does not start | STO-4.2 |
| 7 | A rename on server A | Listed on B within 5 seconds; on A at once | STO-5.3 |
| 8 | A link revoked on A, opened on B after 5 seconds | Refused | STO-5.3 |
| 9 | A new server with a snapshot and 500 later feed steps | Same index as the others | STO-5.5 |
| 10 | A draft of 120 edits read by a new server | Same identity as on the editing server | STO-6.2 |
| 11 | A content object altered in the store | `CYX_STO_CORRUPT`; not served | STO-3.1 |
| 12 | A copy taken during writes, restored | Works; the check lists what was dropped | STO-11.1 |
| 13 | Object names in the store | No name, e-mail, title or value | STO-10.3 |
| 14 | A person forgotten | Record, views and sessions gone; history shows "former member" | STO-9.4 |

## Verification

- "Create" is the conditional header "only if absent" of S3 on object storage, and the
  creation of a file that must not exist on a local folder (Technology, 9.3). This chapter
  needs no "update if unchanged".
- The design has not been measured yet: STO-12 is that measurement, and it comes first in
  the roadmap.

## To verify

- Which object stores answer lists with strong consistency and honor "create": each one in
  CI before it is named in the installation guide (STO-4.4).
- The cost of following the feed every 2 seconds on a paid object store, stated in the
  installation guide.

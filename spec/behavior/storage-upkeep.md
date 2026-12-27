# 13. Storage (continued): activity log, removing, copies and measurement

The second half of the storage chapter. The model (objects, steps, feeds, index, drafts,
sessions) is in [`storage.md`](storage.md) and the store in [`storage-store.md`](storage-store.md),
STO-1 to STO-7. This file says how the activity log
is stored, how anything is removed, how the store is protected, copied, upgraded and repaired,
and the measurement that proves the design.

## STO-8 Activity log

- **STO-8.1.** Each server writes its own chain per day (UTC), a sequence only it writes
  (CON-15.10). An object of the chain carries every record the server had waiting, as a feed
  object does (STO-5.14). A record of an act is written with outcome `attempted` before the
  act's step (STO-3.15), and the act goes on only when the "create" of its object has answered
  (CON-15.4). The step names the `record_id`; nothing is written to the chain afterwards.
- **STO-8.2.** After a day closes, its records are joined into a few objects for reading;
  the chain and every record's identity stay verifiable. The joined objects also hold, per
  `attempted` record, whether the step it names exists and names it: the delivered outcome
  `done` or `not_done` (CON-15.4). Before the join, a reader derives it by reading that step.
  The joined day is the sequence `activity/<day>/joined` (CON-57) and its parts (CON-58).
  Reading by person, object, act or time reads those objects of the days asked.
- **STO-8.3.** A chain opens and closes with the records of CON-15.11. A server closes its chain
  when the day ends and when it stops (ADM-8.6). A chain left open is closed by the day-close
  work, which creates the chain's next object with the closing record: "create" decides against
  a late write of its server. The records of that late write are not written, so their acts
  are not done (`CYX_ACT_UNAVAILABLE`, CON-15.4); the server reads the closing record and opens
  the chain of the current day, whose `chain_opened` names that closing record in `previous`.
- **STO-8.4.** **Day close** is one-at-a-time work (STO-7.4), due 10 minutes after each day
  ends. It closes the open chains of that day, joins them (STO-8.2), writes the use of public
  links of that day (STO-2.1) from the counts the servers sent in their feeds, and creates the
  next step of the digests sequence: the record `day_closed` of CON-15.12, signed, which also
  names the identity of the step before it. So a missing day shows as a gap.
- **STO-8.5.** Records older than their keeping time (CON-15.5) are removed as whole days, by
  STO-9. The digests sequence is never removed, and the removal is itself a record.
- **STO-8.6.** **The steps of a chain.** Each step of a chain is a `change` whose body is one
  `ceyx.activity_group`: the records the server had waiting, at most 1 000 and 1 MiB, in the
  order of the chain. The first record of the first step is `chain_opened`; each later record
  names in `previous` the identity (CON-1.5) of the record before it, in the same step or in
  the step before. The record `chain_closed` is the last of its chain: nothing is written to
  the chain after it. Each step of the digests sequence is a `change` whose body is one
  `day_closed` record; its `previous` is the `checksum` of the step before it in that
  sequence, absent only in step 1.

## STO-9 Removing

- **STO-9.1.** Only the cleaning work removes objects, and only what STO-2.1 says may go:
  items past their time in the Trash bin, reduced draft history, old steps, ended sessions,
  activity older than its keeping time, view states unused for 13 months (CON-8.6), feeds and
  snapshots past their time, content no kept step names any more, directly or through content
  it names (STO-11.13). What a step names is found by
  reading the sequences in storage, never from the index.
- **STO-9.2.** "Used" for a view state is one mark per state per month.
- **STO-9.3.** Removing has two phases, 24 hours apart [Default], so a slow server never needs
  something just removed: condemning (STO-9.5) and deleting (STO-9.7).
- **STO-9.4.** Forgetting a person (CON-19.3) creates the last step of their sequence,
  `forgotten` (CON-61), ends their sessions and writes the act in the activity log. From that
  step no server delivers their record or views. The objects are deleted by the next cleaning turn
  without the wait of STO-9.3: nothing can name them again.
- **STO-9.5.** **Condemning.** A cleaning turn lists the store, reads the sequences, and writes
  the names of everything removable as one content object (CON-56), named with the instant by a
  step of the cleaning sequence (CON-53) and by a notice (STO-5.11). Every server keeps the
  condemned names of content in its index.
- **STO-9.6.** A writer never names condemned content in a new step. To save content whose name
  is condemned it writes the same bytes under the next generation (STO-3.1). Content that is not
  condemned in the writer's index is named only in a step sent within 10 seconds of a complete
  round (STO-5.10).
- **STO-9.7.** **Deleting.** A later turn, at least 24 hours [Default] after the condemning
  step, reads the sequences again. It deletes what was condemned and is still removable, and
  spares the rest. It never deletes a name that was not condemned.
- **STO-9.8.** A whole sequence is removed by first creating its last step, `removed`
  (CON-61), so no act can add to it; then its other steps are deleted; the `removed` step goes
  at a later turn. An act that meets it answers as for something that does not exist (ERR-1.5).
- **STO-9.9.** Cleaning is one-at-a-time work (STO-7.4), once a day [Default] (CFG-5.15). The
  configuration says who does it: `server` [Default], where the servers take the turn; or
  `command`, where no server ever deletes and the operator runs `ceyx storage clean` (ADM-7.1)
  with credentials of its own. A damaged object is reported and never deleted (STO-11.6).

- **STO-9.10.** **What cleaning removes in 0.3.0.** Until the version of STO-9.1, a cleaning
  turn removes only these, each when STO-2.1 says, through the two phases of STO-9.3:
  1. **An item past its time in the trash bin** (CON-16.8, CON-17.7): its sequence ends with
     `removed` (STO-9.8), its name claim is released (CON-16.14), every server drops its place
     in the index when it reads that step (STO-5), and the content no kept step names any more
     is condemned. A folder deleted with its content goes with every item deleted with it, in
     the same turn.
  2. **Activity records past their keeping time**, as whole days (STO-8.5).
  3. **A forgotten person** (STO-9.4), without the wait of STO-9.3.
  4. **Feeds and the server registry covered by a snapshot**, plus 24 hours, and snapshots
     older than the last 3, after 24 hours (STO-5.5).
  5. **The browser application of a version**, from 1.0.0: 30 days after the last server of that
     version stopped (STO-11.7), its step of the bundles sequence and its files.
  6. **Sessions ended** more than one day ago with their renewal claims, and **sign-in
     attempts** older than 10 minutes plus one day (SGN-3.2).
  7. **Its own work**: work sequences and condemned lists older than 30 days, and proof
     objects older than 24 hours.

  The steps of one sequence are deleted in the order of their numbers, so a turn that stops
  halfway leaves no gap where the first listed step is the start (STO-11.13); any other sequence
  shows one until the next turn ends its removal. The last step of `registry` and of each
  sequence of `work/` is never deleted: the next writer goes on from its number, and a server
  that follows the sequence never misses a step.

  Everything else of STO-2.1 is kept until the version of STO-9.1: old steps, draft history,
  proposals, view states and their marks. A turn writes in its log what it removed, by kind and
  count.

## STO-10 Protection

- **STO-10.1.** Sessions and sign-in attempts are sealed with a key of the configuration
  (STO-7.6, SGN-2). Public links hold only hashes (CON-18). Everything else relies on the
  store's own encryption at rest and access rules, which the installation guide requires
  (ADM-9.1).
- **STO-10.2.** A server needs read, create and list on its own prefix, and delete only when it
  cleans (STO-9.9). It never needs to make an object public, to change one or to read another
  prefix.
- **STO-10.3.** Names of objects hold only identifiers, hashes and numbers: never a person's
  name, an e-mail, a dashboard title, a session identifier or a value.
- **STO-10.4.** Whoever can write to the store can give grants, create public links and accept
  manifests: write access to the store equals the rights of an administrator, and the
  installation guide says so. The activity log shows what such a writer removes from it only
  as CON-15.13 says.

## STO-11 Copies, moving and repair

- **STO-11.1.** A copy of the bucket or folder taken at any moment can be restored. `ceyx
  storage check` reads a store, verifies every content object against its name, every step
  against its checksum and every sequence for gaps, and lists what a restore would drop: the
  steps after a gap and the steps copied without their content. It changes nothing; with
  `--repair`, on a store no server uses, it removes what it listed.
- **STO-11.2.** **From 1.0.0** (RDM-8.15). The layout has a version, kept as the layout sequence, whose form never changes.
  Each step names the layout servers write from then on. A newer Ceyx reads an older layout
  (CON-1.4); it never rewrites it in place. Every server reads the sequence at every round
  (STO-5.3); a server that meets a layout it does not know stops serving at once with
  `CYX_STO_LAYOUT_NEWER` and reports not ready.
- **STO-11.3.** When storage cannot be reached, Ceyx refuses to save with `CYX_STO_UNAVAILABLE`
  and says so; reading what is already open continues while it can (6.6), within STO-5.10.
  A server in read-only mode (ADM-6.6) refuses every write with `CYX_STO_READ_ONLY`.
- **STO-11.4.** `ceyx backup` writes one archive that is a consistent cut (STO-11.9) of
  everything of STO-2.1 except sessions, sign-in attempts, renewal claims, passes of link
  passwords, feeds, the registry, snapshots, work sequences and proof objects. It holds no
  secret and no key. It may run while servers serve.
- **STO-11.5.** **From 1.0.0** (RDM-8.15). A change of layout never stops the service. A newer Ceyx reads both layouts and
  keeps writing the old one while any server alive writes only the older one (STO-7.5). When all
  write the newer one, one server creates the next step of the layout sequence, with a rollback
  point: the last step of every sequence at that moment. A sequence goes on in the layout it
  started in; only sequences that start later use the new layout. Objects of the old layout are
  never rewritten. Every Ceyx 1.x reads every earlier 1.x layout.
- **STO-11.6.** Besides the check at every read (STO-3.1), the cleaning work verifies every
  content object against its name once a month [Default] and reports damage in Health: every
  server shows the number of damaged objects of the last finished verification (CON-53.3); a
  damaged object is never served and never deleted by Ceyx.
- **STO-11.7.** **From 1.0.0** (RDM-8.15). **Two versions at once.** A server writes each document in the oldest contract
  version that every server alive reads (STO-7.5, CON-1.4). At start a server stores the files
  of its browser application as content and names them in a step of the bundles sequence
  (CON-59, CON-60); any
  server serves any hashed file of any stored version from storage (ADM-8.7).
- **STO-11.8.** **From 1.0.0** (RDM-8.15). `ceyx storage rollback` takes the store back to the layout before the last
  change. It runs only when no server is alive (`CYX_STO_ROLLBACK_REFUSED` otherwise). It lists
  the sequences started after the rollback point (the last step of the older layout), which
  the older Ceyx will not read, and, once confirmed, creates a layout step that names the older
  layout and the rollback point. It deletes nothing.
- **STO-11.9.** **A consistent cut** is a set of objects in which every sequence is a prefix
  without gaps, every content a kept step names is present and verified, and every item's step
  that names an activity record has it. `ceyx backup` makes one this way: it notes the last
  step of every sequence at its start, copies each sequence up to that step, then copies what
  those steps name, and verifies the archive before it ends with success.
- **STO-11.10.** `ceyx restore` verifies the whole archive first (every content against its
  name, every step against its checksum, every sequence without gaps, every document against its contract) and
  refuses any other with `CYX_STO_ARCHIVE_INVALID`. It writes only
  into an empty store (`CYX_STO_NOT_EMPTY` otherwise). The first server then starts as
  STO-5.16 says.
- **STO-11.11.** Backup and restore are tested in CI on every release: an archive the version writes is
  restored by it. From 1.0.0 an archive of the previous version too (RDM-8.15).
- **STO-11.12.** A command that writes (ADM-7.1) registers a feed identity of its own
  (STO-5.9), announces as a server does, leaves when it ends, and records its acts with the
  actor `operator` (ADM-7.3).
- **STO-11.13.** **What `ceyx storage check` reads.** It lists every name of the store, sorted
  (STO-3.6), and sorts each into one of four: a content object (STO-3.1), a step of a sequence
  (the form `<sequence>/<block>/<number>` of STO-3.5), a proof object (under `proof/`, never
  checked), or another name (ignored). Then:
  1. **Contents.** Each content object is read and verified against its name; one that does
     not match is damaged.
  2. **Sequences.** The steps of each sequence are read in the order of their numbers from 1.
     A step is unusable when it is absent while a higher one is listed (a gap), when it is
     damaged (CON-37.3), or when it names a content object that is absent or damaged. The
     first unusable step of a sequence and every step after it are what a restore would drop
     (STO-11.9): each is listed, and what is before it is kept.
     Cleaning removes the first steps of some sequences (STO-9.10), so their first listed step
     is their start, and only an absent step after it is a gap: `registry`, `feeds/…`,
     `work/…` and a sequence whose last step is a `ceyx.end` (CON-61). From 1.0.0, in `bundles`,
     whose steps go one by one, an absent step is never a gap. Everywhere else an absent step 1 is a
     gap. Backup and restore (STO-11.10, STO-11.18) judge gaps by this same rule, and one
     function gives what a step names to the check, the repair, the backup and the restore.
     Servers may write and clean while the check reads: a content a step names and the list
     did not hold is read before the step is judged, and before a step is dropped its sequence
     is listed again and judged as it is then. When the first steps listed of a sequence of
     `activity/`, `sessions/`, `renewal_claims/` or `sign_in_attempts/`, which cleaning removes
     whole, are gone in that second list, the first step left is its start.

  A step names content only where its contract says so; in 0.1.0 that is `stored.snapshot` of
  a `ceyx.edit` (`identity` and `generation`, STO-6.1, CON-5.22), and each later version that
  adds a field naming content adds it here. In 0.3.0: `first_version` and `published.content`
  of `ceyx.entry_state`, `parts` of `ceyx.folder_tree`, `snapshot` and `condemned` of
  `ceyx.work_step`, and `parts` of `ceyx.activity_joined`; a step
  names as well what the content it names names in turn: `parts` of `ceyx.snapshot`
  (CON-48 to CON-58). Such content is verified, and its absence
  makes the step unusable, as for content the step names itself. Nothing is written: no proof,
  no sign of life.
- **STO-11.14.** **Repair.** With `--repair` and `--confirm` (ADM-7.4), it first refuses when a
  server is alive (a sign of life of the last 90 seconds of its own clock in any feed,
  STO-7.5): `CYX_STO_STORE_IN_USE`, and nothing is deleted. Otherwise it deletes every step
  listed by STO-11.13, then every damaged content object, in the order of their names. A
  content object that a kept step names is never deleted. A delete that fails stops the
  repair with its failure; what is deleted stays deleted, and running it again goes on.

- **STO-11.15.** **From 1.0.0** (RDM-8.15). **The layout sequence.** It is the sequence `layout`; each step holds
  a `ceyx.layout` (CON-42) of kind `state`. This version knows and writes layout 1 only.
  `ceyx serve` (ADM-7.1), at start and before it serves, reads the sequence: when it has no step, it
  creates step 1 with layout 1 (two servers at once: one create succeeds and the other reads
  it, STO-3.3); when its state names a layout this version does not know, it does not start
  (`CYX_STO_LAYOUT_NEWER`). The step `storage.layout` of `ceyx check` reads it the same way and
  writes nothing: no step passes (a new store); layout 1 passes; another is
  `CYX_STO_LAYOUT_NEWER`. `ceyx storage rollback` has no earlier layout to go back to in this
  version: it answers `CYX_STO_ROLLBACK_REFUSED` (STO-11.8), and, first, the same code when a
  server is alive (STO-7.5).
- **STO-11.16.** **The archive.** An archive is one ZIP file (the library `zip`, door `archive/`).
  It holds one entry per object, named with the object's name and holding its bytes, stored
  without compression, in the order of the names (STO-3.6). Every entry has the modification
  time 1980-01-01 00:00:00, no extra field and no comment, and the archive has no comment
  and no entry for a directory: the same objects give the same bytes on every platform
  (ENG-4.1). It holds the content objects and the steps of the sequences that STO-11.4 keeps.
  In 0.1.0 these are the drafts (STO-6) and the activity log (`activity/`,
  STO-8); the sequences `registry` and `feeds/…` and the names under `proof/` are left out.
  In 0.2.0 the sealed sequences (`sessions/…`, `sign_in_attempts/…` and `renewal_claims/…`,
  STO-2.3) are left out too, so an archive holds no sealed step, and `ceyx restore` refuses an
  entry under them (STO-11.18). Each version that adds a sequence to STO-2.3 says here whether
  it is kept. In 0.3.0 `entries/…`, `folders`, `grants/…`, `names/…` and
  `activity/<day>/joined` are kept; `work/…` is left out (STO-11.4), and with it the snapshots
  and condemned lists only its steps name.
- **STO-11.17.** **`ceyx backup`** writes the archive to the path of `--archive`. It refuses a
  path where a file exists with `CYX_STO_ARCHIVE_EXISTS` and writes nothing. It makes the cut
  of STO-11.9 from a local folder opened without the lock (STO-4.3) or from object storage,
  writes the archive to a file beside the path whose name is the path followed by `.partial`,
  reads it back and verifies it as `ceyx restore` does, then renames it to the path. A
  failure leaves no file at the path. A command that only reads registers no feed identity.
  From 0.4.0 `ceyx backup`, `ceyx restore` and `ceyx backup verify` hold in memory the names of the
  objects and at most 16 objects at a time, never the archive nor the store: a store larger than
  the memory of the machine is backed up, verified and restored.
- **STO-11.18.** **`ceyx restore`** reads the archive of `--archive` whole before it writes. It
  refuses with `CYX_STO_ARCHIVE_INVALID` a file that is not a ZIP file, an entry that is
  compressed, encrypted or a directory, two entries of one name, a name that is not a content
  object or a step of a kept sequence (STO-11.16), an entry larger than the largest object of
  its kind (CON-37.6 for a step), and then what STO-11.10 refuses. With `--confirm`, on an
  empty store (`CYX_STO_NOT_EMPTY` otherwise, nothing written), it creates every content object,
  then the steps of each sequence in the order of their numbers, with "create". It registers no
  feed identity: no server can be alive on an empty store. A create that fails stops the
  restore with its failure; `ceyx storage check` then lists what is missing, and a restore
  into an emptied store runs again.
- **STO-11.19.** **Sealed steps in `ceyx storage check`.** The steps of the sequences under
  `sessions/`, `sign_in_attempts/` and `renewal_claims/` (STO-2.3) are sealed (STO-7.6). The
  check holds no key: it never reads `keys.sessions` and never opens a sealed step, even when
  its configuration gives the keys. A sealed step is sorted as a step by its name (STO-11.13);
  it is damaged only when it is shorter than 37 or longer than 5 000 036 bytes, and it names no
  content. The rule of gaps applies to it as to any step. So `--repair` (STO-11.14) deletes, in
  a sealed sequence, the steps from a gap or a step of the wrong length on, and nothing else.

## STO-12 The measurement that closes this chapter

- **STO-12.1.** The measurement runs in CI with three servers (before `ceyx serve`, ADM-7.1:
  three users of the storage of a server in one test program) against the object store of
  TST-3.3 in a container, with a delay added to every storage request (median 30 ms, 99th
  percentile 150 ms) and synthetic documents of the reference sizes of PRF-2. It needs no
  Accipiter. Each row gates the version that brings what it measures (`spec/coverage/sections.md`):
  in 0.1.0, STO-12.3, STO-12.4, STO-12.8, STO-12.11 and STO-12.13. The 100 000 items in
  10 000 folders and the test identity provider enter with the rows that need them.
- **STO-12.2.** These are the rows; each fails the gate when its "must be" does not hold:

| ID | Measure | Must be |
|---|---|---|
| STO-12.3 | 50 authors each saving an edit every 500 ms for 5 minutes, 5 of them on one draft, with 1 % of "create" answers lost after success | No edit lost, none applied twice; `conflict` only on the shared draft and never from a lost answer; saving takes under 200 ms at the 95th percentile |
| STO-12.4 | The storage requests and bytes of STO-12.3 per author and hour | At most 1.2 requests per saved edit for the authors alone on their draft; for the five on the shared draft, requests and bytes reported; bytes reported for all |
| STO-12.5 | A list of a folder and a search | Under 100 ms and under 200 ms at the 95th percentile, with no storage request |
| STO-12.6 | Memory of the index | At most 512 MiB with reference items; at most 2 GiB with items of the largest indexed size (STO-5.7) |
| STO-12.7 | A server starting with a snapshot and 5 000 feed records after it; with no snapshot | Ready in under 30 seconds; in under 10 minutes, not ready meanwhile (STO-5.16) |
| STO-12.8 | 10 000 changes on one server seen on the others | Within 5 seconds at the 99.9th percentile; none honored against STO-5.10 |
| STO-12.9 | A server cut from the store for 60 seconds | `CYX_STO_INDEX_BEHIND` from second 10 to its next complete round; then the same index as the others |
| STO-12.10 | A server stopped at every point of every kind of write (STO-3.15, STO-3.12, STO-9) | Nothing half saved; every announcement settled within 60 seconds; every server's index equals one built again from storage (the last step it holds of a sequence may be lower when only void steps follow it, STO-3.11); `ceyx storage check` finds no error |
| STO-12.11 | 200 announced acts per second for 5 minutes over three servers | No feed write fails by competition; every index the same within 5 seconds; an act takes under 500 ms at the 95th percentile; at most 20 feed objects and 20 chain objects per second and server |
| STO-12.12 | Two servers renewing one session at once, 1 000 times; the claimant stopped, 100 times | One renewal each time; one renewal by another server after 30 seconds |
| STO-12.13 | One idle hour | Requests within STO-5.13 |
| STO-12.14 | 10 000 requests on held sessions; 1 000 first requests | No storage request; at most 3 reads each (STO-7.7) |
| STO-12.15 | Content saved again 1 000 times while condemned or being deleted | No step ever names missing content (STO-9.6) |
| STO-12.16 | Two servers taking one name at once, 1 000 times; two folder moves forming a cycle, 1 000 times | One wins each time |
| STO-12.17 | A synthetic second layout: the change with an older server alive, then without; a rollback | No change while the older one lives; the older one stops with `CYX_STO_LAYOUT_NEWER` after it; the rollback is read by the older Ceyx |

- **STO-12.18.** If a row fails, this chapter is reopened before any work that depends on it
  starts. The rows run again, without the added delay, against each store before it is named in
  the installation guide (STO-4.4), and at every release.

- **STO-12.19.** **The rows of 0.3.0**: STO-12.5, STO-12.6, STO-12.7, STO-12.9, STO-12.10,
  STO-12.15 and STO-12.16, run by the program `crates/maintenance/examples/library_load/` in the
  job `library-load` of `.github/workflows/storage-load.yml`, with its own store, on the
  reference server (PRF-2.5) and on the schedule and paths of that workflow. It prints one line
  per row as ADM-7.6 does (`ok <row>` or `FAIL <row>`, with the measured values after it) and
  the measured values of every row, so a run that passes still shows how close it came.
- **STO-12.20.** **The reference item.** A `ceyx.entry` of kind `dashboard` with a name of 40
  characters, a description of 200, 5 tags of 10 characters, `published` and `draft` present,
  and a draft whose indexed texts (CON-16.5) are those of Dashboard A (PRF-2.7): one tab name
  and 12 panel titles of 30 characters. The largest indexed item of STO-5.7 is the same item
  with its indexed texts at the 4 KiB of STO-5.12: a name of 200 bytes, a description of 2 000,
  20 tags of 50, then tab names and panel titles up to the limit.
- **STO-12.21.** **The data.** The program writes, before it measures, 10 000 folders and
  100 000 entries, without the added delay, then takes a snapshot (STO-5.5). The folders, their
  grants and 1 000 of the entries go through the acts of the library (CON-16.11, CON-17.10).
  Each other entry is the first step of its sequence, written by the step writer of Storage
  with the state those acts give and with `published`, which no act of 0.3.0 writes; the index
  reads the same state from both. 100 are personal folders of 100 invented
  people, at the top (ROL-9.4). The other 9 900 are shared: 10 at the top, then each folder of
  a level holds 10 until all are written, breadth first, so the tree is 4 levels deep and its
  last level is not full. Every folder holds 10 entries. Each top folder has grants for 3 groups,
  and one folder in 10 of the second level adds one. Names, texts and groups are invented
  (TST-1.5), drawn from a fixed seed through Clock and randomness (ENG-4.2), so every run
  writes the same items. The rows STO-12.5 and STO-12.6 run on this data, once with reference
  items and once with every item at the largest indexed size.
- **STO-12.22.** **How memory is measured.** The gate of STO-12.6 is the index's own count of
  its bytes, the value of `ceyx_index_memory_bytes` (ADM-6.11): the sum of the sizes of the
  structures the index holds, including their reserved capacity. The program also reports the
  peak resident memory of its process, read from the operating system before the data is
  loaded and after, so a count that drifts from the process shows in the report; that value
  reports and never gates.
- **STO-12.23.** **The stop points of STO-12.10.** The program runs each kind of write of
  0.3.0 (an act of an entry, an act of a folder with its step of the folder tree, a name claim,
  a step of the activity log, a cleaning turn in each of its two phases) through a store that
  stops the server, without the stop of ADM-8.6, at each of these points: before each storage
  request the write makes, after each of them, and after the last with its answer lost. Every
  point of every kind runs once per run; after each, another server finishes or settles the
  write, and the checks of the row run.

## Errors

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_STO_LAYOUT_NEWER` | The store uses a layout this Ceyx does not know | `unavailable` | The store was written by a newer Ceyx. | STO-11.2 |
| `CYX_STO_READ_ONLY` | A write on a server in read-only mode | `unavailable` | Ceyx is read-only now. Nothing can be saved. | STO-11.3, ADM-6.6 |
| `CYX_STO_ARCHIVE_INVALID` | An archive is damaged or not in the current form | `invalid_document` | The archive cannot be restored. | STO-11.10 |
| `CYX_STO_NOT_EMPTY` | A restore into a store that holds objects | `conflict` | The store is not empty. | STO-11.10 |
| `CYX_STO_ARCHIVE_EXISTS` | `ceyx backup` to a path where a file exists | `conflict` | The archive file already exists. | STO-11.17 |
| `CYX_STO_STORE_IN_USE` | A repair while a server is alive | `conflict` | A server is using the store. | STO-11.14 |
| `CYX_STO_ROLLBACK_REFUSED` | A rollback while a server is alive, or with no earlier layout | `conflict` | The rollback cannot run now. | STO-11.8 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | The store fails while an activity record is written | The act is not done; it answers `CYX_ACT_UNAVAILABLE` with `retry_after_seconds` 5 | STO-8.1, CON-15.4 |
| 2 | Two servers rename one entry at once | Two records `attempted`; read as one `done` and one `not_done`, before and after the join | STO-8.2 |
| 3 | A server stops without closing its chain, then writes to it after the day closed | The chain is closed by the day-close work; the late write fails and opens a new chain | STO-8.3 |
| 4 | A digest step removed from the store | `ceyx activity verify` fails on that day | STO-8.4 |
| 5 | A day older than the keeping time | Removed whole; its digest stays; the removal is recorded | STO-8.5 |
| 6 | Every kind of thing of STO-2.1 past its time | Condemned, then deleted 24 hours later; nothing else deleted | STO-9.1, STO-9.3, STO-9.7 |
| 7 | An item recovered from the Trash bin after it was condemned | Spared | STO-9.7 |
| 8 | Content saved again one minute before its deletion | Written under generation 1; the step names it | STO-9.6 |
| 9 | An act on a sequence being removed | One of the two "create" wins; no step is left without its sequence | STO-9.8 |
| 10 | Cleaning set to `command` | No server sends a delete; `ceyx storage clean` does | STO-9.9, STO-10.2 |
| 11 | A person forgotten | Not delivered from the step on; record, views and sessions deleted at the next turn; history shows "former member" | STO-9.4 |
| 12 | Object names in the store | No name, e-mail, title, session identifier or value | STO-10.3 |
| 13 | A copy taken during writes, checked and repaired | The check lists the steps after a gap and without content; after `--repair` no error | STO-11.1 |
| 14 | From 1.0.0: A server meets a layout step it does not know | Stops serving: `CYX_STO_LAYOUT_NEWER`; not ready | STO-11.2 |
| 15 | The store unreachable while a dashboard is open | Saving answers `CYX_STO_UNAVAILABLE`; a write in read-only mode answers `CYX_STO_READ_ONLY` | STO-11.3 |
| 16 | `ceyx backup` during 50 acts per second | A consistent cut; no session, feed or key in it | STO-11.4, STO-11.9 |
| 17 | From 1.0.0: Two versions alive, with the synthetic second layout | The old layout is written until the older server leaves; then one layout step with a rollback point | STO-11.5 |
| 18 | The monthly verification meets a damaged object | Reported in Health; not served; not deleted | STO-11.6 |
| 19 | From 1.0.0: A browser asks an older server for a hashed file of the newer version | Served from storage | STO-11.7 |
| 20 | From 1.0.0: `ceyx storage rollback` with a server alive; with none | `CYX_STO_ROLLBACK_REFUSED`; the older Ceyx starts and lists what it does not read | STO-11.8 |
| 21 | An archive with one byte changed; a restore into a store with one object | `CYX_STO_ARCHIVE_INVALID`; `CYX_STO_NOT_EMPTY` | STO-11.10 |
| 22 | An archive restored by the version that wrote it; from 1.0.0, that of the previous release | Works, each | STO-11.11 |
| 23 | `ceyx install` beside two servers | Both list the resource within 5 seconds; the record's actor is `operator` | STO-11.12 |
| 24 | Each row of STO-12.2 | Its "must be" | STO-12.3 to STO-12.17 |
| 25 | A server writes 2 500 records in one burst on 2026-06-30 | Steps 1 to 3 of `activity/2026-06-30/<server>`, of 1 000, 1 000 and 501 records: `chain_opened`, then the 2 500; every `previous` names the record before | STO-2.3, STO-8.6 |
| 26 | A record written after `chain_closed` of its chain; a chain whose first record is `publish` | `ceyx activity verify` fails, each | STO-8.6, CON-15.12 |
| 27 | A chain of `chain_opened` and two records, then closed | `chain_closed` with `count` 3; the day's `day_closed` lists it with that `count` and the identity of `chain_closed` as `head` | CON-15.11, CON-15.12 |
| 28 | A server writes to its chain of 2026-06-30 after the day-close work closed it | The write fails, its acts answer `CYX_ACT_UNAVAILABLE`; the next write opens the chain of 2026-07-01, whose `chain_opened` names the closing record | STO-8.3, CON-15.4 |
| 29 | A store with a draft of 5 steps whose step 3 is absent; a draft whose step 2 names a snapshot that is absent; a content object with one byte changed | Steps 4 and 5 listed; steps 2 to its last listed; the content listed; nothing written | STO-11.13 |
| 30 | The store of 29 repaired with a server alive; then with none alive | `CYX_STO_STORE_IN_USE`, nothing deleted; then the listed steps and the damaged content deleted, and a second check passes | STO-11.14 |
| 31 | A damaged content object that a kept step names | Listed; never deleted by the repair | STO-11.13, STO-11.14 |
| 32 | From 1.0.0: `ceyx check` on an empty store; on a store whose layout step names 1; names 2 | Passes, nothing written; passes; `CYX_STO_LAYOUT_NEWER` | STO-11.15 |
| 33 | From 1.0.0: Two servers start at once on an empty store | One layout step 1, layout 1; both serve | STO-11.15, STO-3.3 |
| 34 | A store with a session of 3 steps whose step 2 is 36 bytes, an attempt whose step 1 is absent and step 2 present, and a claim of one step of 37 bytes of noise; `keys.sessions` configured | Steps 2 and 3 of the session and step 2 of the attempt listed; the claim kept; no step opened, no key read, nothing written | STO-11.19, STO-11.13 |
| 35 | `ceyx backup` of a store with sessions, attempts and claims; `ceyx restore` of an archive with the entry `sessions/630dcd2966c4336691125448bbb25b4ff412a49c732db2c8abc1b8581bd710dd/000000000/000000000001` | No entry under `sessions/`, `sign_in_attempts/` or `renewal_claims/`; `CYX_STO_ARCHIVE_INVALID`, nothing written | STO-11.4, STO-11.16, STO-11.18 |
| 36 | `ceyx backup` to a path where a file exists; a backup whose store fails during the copy | `CYX_STO_ARCHIVE_EXISTS`, the file unchanged; no file at the path | STO-11.17 |
| 37 | Archives with a compressed entry; two entries of one name; an entry `feeds/<server>/000000000/000000000001`; a step of 5 000 001 bytes | `CYX_STO_ARCHIVE_INVALID`, nothing written, each | STO-11.18 |
| 38 | The archive of 35 restored with `--confirm` into an empty folder | Every object written; `ceyx storage check` passes; a second `ceyx backup` gives the same bytes | STO-11.18, STO-11.10 |
| 39 | From 1.0.0: `ceyx storage rollback --confirm` with no server alive; with one alive | `CYX_STO_ROLLBACK_REFUSED`, nothing written, each | STO-11.15, STO-11.8 |
| 40 | `ceyx backup` twice of one store, on two platforms | The same bytes; entries in name order, stored, dated 1980-01-01; no `feeds/`, `registry` or `proof/` entry | STO-11.16 |
| 41 | From 0.5.0: two servers publish one draft at once | Two records `attempted`; read as one `done` and one `not_done`, before and after the join | STO-8.2 |
| 42 | An entry 30 days and 1 minute in the trash bin; two cleaning turns 24 hours apart | The first condemns it; the second ends its sequence with `removed`, releases its name, and the index of every server drops it | STO-9.10, STO-9.3 |
| 43 | A folder deleted with 3 entries, past its time | The folder and the 3 entries removed in the same turn | STO-9.10 |
| 44 | A session ended 3 days ago; a draft with 500 edits and an old step of a folder | The session and its renewal claims removed; the draft history and the old step kept | STO-9.10 |
| 45 | From 1.0.0: The last server of a version stopped 31 days ago | Its bundles step and its files removed; those of a version still alive kept | STO-9.10, STO-11.7 |
| 46 | A forgotten person | Removed at the next turn, without the 24 hours | STO-9.10, STO-9.4 |
| 47 | `ceyx storage check` and `ceyx backup` after a cleaning turn removed the first steps of `registry`, of a feed and of `work/snapshots`, and a removed entry has only its last step | No error; the backup restores into an empty store | STO-11.13, STO-9.10 |
| 48 | An entry whose published content is deleted; an archive of a store with entries | `ceyx storage check` lists the step that names it; the archive holds the content of every entry | STO-11.13, STO-11.16 |
| 49 | Every step of `registry` covered by a snapshot; a cleaning turn; a new server registers | Its last step kept; the new server at the next number, and every server alive follows its feed | STO-9.10, STO-5.9 |
| 50 | A store of 2 GiB backed up, checked and restored by a process that may take 512 MiB | All three succeed; the restored store gives the same archive | STO-11.17 |

## To verify

- The bound of STO-12.4 was measured on 2026-12-12: about 1.03 requests per saved edit for an author
  alone on a draft, and 1.48 over all 50 authors: the five of the shared draft read again after
  each conflict. A bound for the
  shared draft is set once a measurement shows what a conflict costs at least.
- The bounds of STO-12.6 and STO-12.7 are designed, not yet measured: the first run of the job
  `library-load` (STO-12.19) confirms or corrects them before 0.3.0 closes, and its values are
  written here.
- The price of the requests of STO-5.13 on each store named, for the installation guide
  (ADM-9.1).

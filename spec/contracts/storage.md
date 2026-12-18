# 11.11 Storage: the step

The bytes of one step of a sequence (STO-3.2). How steps are named, written and decided is
STO-3; this file fixes what a step holds, so that every server, every version and every command
reads the same bytes the same way.

## CON-37 `ceyx.step`

- **CON-37.1.** A step is a `ceyx.step` document in the canonical form of CON-1.5. The object
  of the step (STO-3.5) holds exactly those bytes; in a sealed sequence (STO-7.6) it holds those
  bytes sealed. Nothing else is written in a step object.
- **CON-37.2.** The fields:

| Field | Type | Required | Detail |
|---|---|---|---|
| `contract` | enum | Yes | `ceyx.step` |
| `contract_version` | text(32) | Yes | `1.0.0` |
| `sequence` | text(489) | Yes | The name of the sequence: the name of the step's object without its last two segments (STO-3.5). It has the form of an object name (STO-4.11); 489 is 512 less the 23 characters of `/<block>/<number>` |
| `number` | integer 1..999999999999 | Yes | The number of the step. The first step of a sequence is 1 |
| `kind` | enum | Yes | `state` (the body is the whole state of the sequence, STO-3.10), `change` (the body is one change, only in the sequences STO-3.10 lists) or `void` (STO-3.11) |
| `write_id` | uuid | Yes | New for each act, from the clock and randomness ports (STO-3.7, STO-3.8) |
| `server` | uuid | Yes | The feed identity of the server or command that wrote the step (STO-5.1, STO-11.12) |
| `at` | instant | Yes | The instant of the write, from the clock port |
| `body` | object | No | Present exactly when `kind` is `state` or `change`: a document of a contract of "Contracts Ceyx owns" (CON-1.21) whose column "Stored" is not "No", with its own `contract` and `contract_version`. The step reader checks only that it is an object with those two fields; the owner of the sequence reads it with that contract's reader (CON-1.2) |
| `settles` | object | No | Present exactly when `kind` is `void`: `sequence` (text(489)) and `number` (integer 1..999999999999), both required, naming the step the void step settles: the step an announcement promised (STO-5.8) or a step of a name claim (STO-3.12) |
| `record_id` | text(64) | No | The `record_id` of the activity record of the act (STO-3.15, CON-15.4) |
| `claim` | object | No | `sequence` (text(489)) and `number` (integer 1..999999999999), both required: the step of the name claim this step commits (STO-3.12) |
| `checksum` | identity | Yes | `sha256:` and the SHA-256 of the canonical bytes (CON-1.5) of the same document without `checksum` (STO-3.7) |

- **CON-37.3.** Reading a step. Its bytes are read strictly (CON-1.2), its `body` only as
  CON-37.2 says. A step is damaged, `CYX_STO_CORRUPT`, when any of these holds: it fails strict
  reading or a limit of CON-37.6; its `checksum` differs from the one computed from its bytes;
  its `sequence` and `number` differ from the name of its object; `body` or `settles` is present
  or absent against its `kind`. A damaged step is never used and never skipped (STO-3.7): the
  reader of the sequence stops there.
- **CON-37.4.** Writing a step. The writer fills every field but `checksum`, computes the
  canonical bytes, then `checksum` from them, and writes the canonical bytes of the whole
  document. The bytes it sends again after an unclear create (STO-3.8) are the same bytes.
- **CON-37.5.** The test kit of `ceyx.step` (CON-1.16) gives `CYX_STO_CORRUPT` for every
  invalid step, with the place of the first finding of strict reading.
- **CON-37.6.** Limits (constants): a step is at most 5 MB before it is sealed, which holds an
  edit of CON-5.20 with its fields; depth 32; the texts as CON-37.2 gives them.

## CON-39 `ceyx.feed_records`

- **CON-39.1.** The body of a step of a feed (STO-5.1, STO-2.3): the records the server had
  waiting, in the order written, at most 1 000 and 1 MiB (STO-5.14). A record holds a kind of
  the closed list of STO-5.15, identifiers and numbers, and never a name, a title or a text.
- **CON-39.2.** The fields: `contract` (`ceyx.feed_records`), `contract_version` and
  `records`, a list of 1 to 1 000 records. A record has `kind` and the fields of its kind, and
  no other:

| `kind` | Fields, all required | Detail |
|---|---|---|
| `announcement` | `sequence` (text(489)), `number` (integer 1..999999999999) | The act about to create step `number` of `sequence` (STO-5.1) |
| `done` | `sequence`, `number`, `outcome` (`done` or `abandoned`) | How the announced act ended (STO-5.8, STO-3.16) |
| `notice` | `topic`, then by topic: `draft_step`, `session_step` and `work_step`: `sequence`, `number`; `presence`: `sequence` (the draft), `session` (identity: the session's name, STO-7.6), `at` (instant) | STO-5.11, STO-7.1, STO-7.3, STO-7.4. `session_step` names a step of a session after its first, the step that ends it included (CON-14.12). The other notices of STO-5.11 enter as topics with the versions that write them |
| `alive` | `version` (the Ceyx version, `MAJOR.MINOR.PATCH`), `layouts` (1 to 16 integers 1..999), `contracts` (1 to 64 objects of `contract`, a name of "Contracts Ceyx owns", and `version`, a contract version), `configuration` (identity: the hash of the configuration of roles and keys) | STO-7.5 |
| `leaving` | None | STO-7.8 |
| `closed` | None | Written by another server, named by the step's `server` (STO-5.9) |

- **CON-39.3.** A body that fails this contract is a damaged step, `CYX_STO_CORRUPT`
  (CON-37.3): the reader of the feed stops there (STO-3.7).

## CON-40 `ceyx.server_registration`

- **CON-40.1.** The body of a step of the registry (STO-5.9, STO-2.3): `contract`
  (`ceyx.server_registration`), `contract_version`, `server` (uuid: the feed identity that
  registers, equal to the step's `server`) and `version` (the Ceyx version,
  `MAJOR.MINOR.PATCH`). All are required. A step whose body names another `server` than the
  step's is `CYX_STO_CORRUPT`.

## CON-41 `ceyx.activity_group`

- **CON-41.1.** The body of a step of a chain of the activity log (STO-8.6, STO-2.3):
  `contract` (`ceyx.activity_group`), `contract_version` and `records`, a list of 1 to 1 000
  `ceyx.activity_record` documents (CON-15), each whole, in the order of the chain. A body
  that fails this contract, or a record that fails its own, is `CYX_STO_CORRUPT`.

## CON-42 `ceyx.layout`

- **CON-42.1.** The body of a step of the layout sequence (STO-11.2, STO-11.15): `contract`
  (`ceyx.layout`), `contract_version` and `layout`, an integer 1..999: the layout servers write
  from that step on. All are required. A body that fails this contract is `CYX_STO_CORRUPT`.
  The rollback point of STO-11.5 and STO-11.8 enters as a field of a later version of this
  contract, with the first version of Ceyx that writes a second layout.

## CON-47 `ceyx.resources`

- **CON-47.1.** The body of a step of the resources sequence (STO-2.3, ADM-7.13): `contract`
  (`ceyx.resources`), `contract_version` and `brand`, an object with `logo_light`, `logo_dark`
  and `typefaces`. `logo_light` and `logo_dark` are each a content name or absent when the configuration writes
  no such file; `typefaces` is a list of 0 to 4 content names, in the order of `brand.typeface`.
  A content name is an object of `sha256` (the 64 lowercase hexadecimal digits) and
  `generation` (integer 0..999999), the two parts of the object name of STO-3.1.
  `brand` and its `typefaces` are required; with no table `brand`, `typefaces` is empty and the
  logos are absent. Every step holds the whole list (STO-3.10). A body that fails this contract is `CYX_STO_CORRUPT`.

## Errors

None of its own: a damaged step is `CYX_STO_CORRUPT` (STO-3.7).

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | The examples of `contracts/examples/ceyx.step` | Read; the checksum agrees; written again to the same bytes | CON-37.2, CON-37.3, CON-1.18 |
| 2 | An example with one byte of `at` changed | `CYX_STO_CORRUPT` (checksum) | CON-37.3 |
| 3 | A step whose `number` is 7, read from the object `…/000000000/000000000008` | `CYX_STO_CORRUPT` | CON-37.3 |
| 4 | `kind` `void` with a `body`; `kind` `state` without one; `kind` `state` with `settles` | `CYX_STO_CORRUPT`, each | CON-37.3 |
| 5 | A field the table does not name, at the root | `CYX_STO_CORRUPT` | CON-37.3 |
| 6 | A step of 5 000 001 bytes | `CYX_STO_CORRUPT`, read no further | CON-37.6 |
| 7 | A body with an unknown field of its own | Read by the step reader; refused by the reader of the body's contract | CON-37.2 |
| 8 | A step written, then written again after an unclear create | The same bytes both times | CON-37.4 |
| 9 | A feed body of 1 001 records; a record `done` without `outcome`; a record `leaving` with `sequence` | `CYX_STO_CORRUPT`, each | CON-39.2, CON-39.3 |
| 10 | A record `notice` of topic `presence` without `session`; of an unknown topic | `CYX_STO_CORRUPT`, each | CON-39.2 |
| 11 | A registry step whose body names another `server` | `CYX_STO_CORRUPT` | CON-40.1 |
| 12 | A chain body with no record; with a record of an unknown `act` | `CYX_STO_CORRUPT`, each | CON-41.1 |
| 13 | A layout body with `layout` 0; with `layout` 1 and an unknown field | `CYX_STO_CORRUPT`, each | CON-42.1 |
| 14 | A record `notice` of topic `session_step` without `number`; with `session` | `CYX_STO_CORRUPT`, each | CON-39.2 |
